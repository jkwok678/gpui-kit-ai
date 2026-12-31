//! Clicks and types into real components in headless windows.

use std::{cell::RefCell, rc::Rc};

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, ElementId, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, TestAppContext, Window, component::Root,
    div, px, size, test::TestWindowExt as _,
};
use gpui_kit_ai::*;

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

#[gpui_kit::test]
fn a_tool_call_reports_the_state_the_user_wants(cx: &mut TestAppContext) {
    for open in [false, true] {
        let toggles = log();
        let sink = toggles.clone();
        let window = show(cx, move |_, _| {
            let sink = sink.clone();
            ToolCall::new("call", "Read file")
                .status(Status::Failed)
                .open(open)
                .on_toggle(move |open, _, _| sink.borrow_mut().push(*open))
                .child("details")
                .into_any_element()
        });

        cx.update_window(window, |_, window, _| {
            let header = window.find("call");
            assert_eq!(header.expanded(), Some(open));
            assert_eq!(header.label(), Some("Read file, Failed"));
        })
        .unwrap();
        click(cx, window, "call");
        assert_eq!(*toggles.borrow(), [!open]);
    }
}

#[gpui_kit::test]
fn a_tool_call_without_details_cannot_be_opened(cx: &mut TestAppContext) {
    let toggles = log();
    let sink = toggles.clone();
    let window = show(cx, move |_, _| {
        let sink = sink.clone();
        ToolCall::new("call", "Read file")
            .on_toggle(move |open, _, _| sink.borrow_mut().push(*open))
            .into_any_element()
    });
    click(cx, window, "call");
    assert!(toggles.borrow().is_empty());
}

#[gpui_kit::test]
fn an_approval_reports_the_chosen_option(cx: &mut TestAppContext) {
    let choices = log::<SharedString>();
    let sink = choices.clone();
    let window = show(cx, move |_, _| {
        let sink = sink.clone();
        approval()
            .on_choose(move |id, _, _| sink.borrow_mut().push(id.clone()))
            .into_any_element()
    });
    click(cx, window, option_id("no"));
    assert_eq!(*choices.borrow(), ["no"]);
}

#[gpui_kit::test]
fn an_answered_approval_has_no_buttons(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| approval().chosen("Allowed").into_any_element());
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find(option_id("yes")).is_none());
        assert!(window.try_find(option_id("no")).is_none());
    })
    .unwrap();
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
fn the_prompt_input_sends_and_stops(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let events = log();
    let sink = events.clone();
    let mut state = None;
    let window = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        cx.subscribe(&prompt, move |_, _, event, _| {
            sink.borrow_mut().push(event.clone());
        })
        .detach();
        state = Some(prompt.clone());
        let view = cx.new(|_| {
            Harness(move |_: &mut Window, _: &mut App| PromptInput::new(&prompt).into_any_element())
        });
        Root::new(view, window, cx)
    });
    let window = window.into();
    let state = state.unwrap();
    let submit = |text: &str| PromptInputEvent::Submit(SharedString::from(text.to_owned()));
    let write = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, window, cx| {
            let textarea = state.read(cx).textarea().clone();
            textarea.update(cx, |t, cx| {
                t.set_value(text, window, cx);
                t.focus(window, cx);
            });
        })
        .unwrap();
        draw(cx, window);
    };
    let press = |cx: &mut TestAppContext, key: &str| {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .unwrap();
        draw(cx, window);
    };
    let value = |cx: &mut TestAppContext| {
        cx.read(|cx| state.read(cx).textarea().read(cx).value().to_string())
    };

    write(cx, "  ");
    press(cx, "enter");
    assert!(events.borrow().is_empty(), "blank prompts are not sent");

    write(cx, " hello ");
    press(cx, "enter");
    assert_eq!(*events.borrow(), [submit("hello")]);
    assert_eq!(value(cx), "");

    write(cx, "clicked");
    click(cx, window, "prompt-send");
    assert_eq!(events.borrow().last(), Some(&submit("clicked")));

    write(cx, "line");
    press(cx, "shift-enter");
    assert_eq!(events.borrow().len(), 2, "shift-enter does not send");
    assert!(value(cx).contains('\n'));

    state.update(cx, |state, cx| state.set_running(true, cx));
    write(cx, "next");
    press(cx, "enter");
    assert_eq!(events.borrow().len(), 2, "nothing is sent while running");
    assert_eq!(value(cx), "next", "the draft is kept");
    click(cx, window, "prompt-stop");
    assert_eq!(events.borrow().last(), Some(&PromptInputEvent::Stop));
}
