//! Clicks and types into real components in headless windows.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, ElementId, IntoElement,
    ParentElement as _, Render, Role, ScrollDelta, SharedString, Styled as _, TestAppContext,
    Window,
    component::Root,
    div, point, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_kit_ai::*;

mod activity;
mod answers;
mod coding;
mod prompt;

struct Harness<F>(F);

impl<F: Fn(&mut Window, &mut App) -> AnyElement + 'static> Render for Harness<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

/// Opens a window that shows what `render` returns.
fn show(
    cx: &mut TestAppContext,
    render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> AnyWindowHandle {
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let view = cx.new(|_| Harness(render));
        Root::new(view, window, cx)
    });
    draw(cx, window.into());
    window.into()
}

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update_window(window, |_, window, cx| window.click(id, cx))
        .unwrap();
    draw(cx, window);
}

fn log<T>() -> Rc<RefCell<Vec<T>>> {
    Rc::default()
}

const LONG: &str = "cargo test --workspace --all-features --no-fail-fast -- \
    --include-ignored --test-threads=1 --nocapture a_very_long_test_name another_long_test_name";

/// What assistive technology gets, as (role, label or value).
fn accessible(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<(String, String)> {
    draw(cx, window);
    let tree = cx
        .update_window(window, |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("accessibility is active");
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| {
            let aria = &node["aria"];
            let text = aria["label"].as_str().or(aria["value"].as_str());
            (
                aria["role"].as_str().unwrap_or_default().to_owned(),
                text.unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

/// What assistive technology has been told to read out.
fn announced(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<String> {
    let mut texts: Vec<_> = accessible(cx, window)
        .into_iter()
        .filter(|(role, text)| role == "Status" && !text.is_empty())
        .map(|(_, text)| text)
        .collect();
    texts.sort();
    texts
}

fn activate_accessibility(cx: &mut TestAppContext, window: AnyWindowHandle) {
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_accessibility_activation();
}

fn approval() -> Approval {
    Approval::new("approval", "Delete build/?").options([
        ApprovalOption::new("yes", "Allow", ApprovalKind::AllowOnce),
        ApprovalOption::new("no", "Reject", ApprovalKind::Reject),
    ])
}

fn option_id(id: &'static str) -> ElementId {
    (ElementId::from("approval"), SharedString::from(id)).into()
}

#[gpui_kit::test]
fn long_text_stays_inside_the_window(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .child(
                ToolCall::new("button", LONG)
                    .on_toggle(|_, _, _| {})
                    .child("details"),
            )
            .child(ToolCall::new("text", LONG))
            .child(
                ToolCallGroup::new("group")
                    .call(ToolCall::new("grouped", LONG).status(Status::Running))
                    .open(true)
                    .on_toggle(|_, _, _| {}),
            )
            .child(Approval::new("approval", LONG).options([
                ApprovalOption::new("long", LONG, ApprovalKind::AllowAlways),
                ApprovalOption::new("short", "Reject", ApprovalKind::Reject),
            ]))
            .child(Plan::new("plan", LONG).step(PlanStep::new(LONG)))
            .child(
                TerminalOutput::new("terminal", format!("{LONG}\n{}", "x".repeat(500)))
                    .command(LONG)
                    .exit_code(-1_073_741_819),
            )
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(640.), "{:?}", element.path());
        }
        let long = window.find(option_id("long")).bounds().size.height;
        let short = window.find(option_id("short")).bounds().size.height;
        assert!(long > short, "a long answer wraps");
    })
    .unwrap();
}

#[gpui_kit::test]
fn only_changes_are_announced(cx: &mut TestAppContext) {
    let status = Rc::new(Cell::new(Status::Running));
    let shown = status.clone();
    let window = show(cx, move |_, _| {
        let status = shown.get();
        div()
            .child(ToolCall::new("old", "Old").status(Status::Completed))
            .child(ToolCall::new("call", "Call").status(status))
            .child(Plan::new("plan", "Plan").steps([
                PlanStep::new("Old").status(Status::Completed),
                PlanStep::new("Step").status(status),
            ]))
            .child(
                Reasoning::new("reasoning")
                    .streaming(status == Status::Running)
                    .duration(Duration::from_secs(4)),
            )
            .child(approval().chosen("Allowed"))
            .into_any_element()
    });
    activate_accessibility(cx, window);
    assert!(announced(cx, window).is_empty(), "nothing changed yet");

    status.set(Status::Failed);
    let expected = ["Call, Failed", "Step, Failed", "Thought for 4 seconds"];
    assert_eq!(announced(cx, window), expected);
    assert_eq!(announced(cx, window), expected, "it stays until it changes");

    // A retry that ends the same way is announced again.
    status.set(Status::Running);
    assert!(announced(cx, window).is_empty());
    status.set(Status::Failed);
    assert_eq!(announced(cx, window), expected);
}
