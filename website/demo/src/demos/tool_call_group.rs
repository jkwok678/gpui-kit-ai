use std::{collections::HashSet, time::Duration};

use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Task, Window,
    component::{ActiveTheme as _, Disableable as _, Sizable as _, button::Button, v_flex},
    div,
};
use gpui_kit_ai::{Status, ToolCall, ToolCallGroup};

/// The ID, title, result and details of each call.
const CALLS: [(&str, &str, Status, &str); 5] = [
    ("read-main", "Read src/main.rs", Status::Completed, "fn main() {}"),
    ("read-tests", "Read tests/greeting.rs", Status::Completed, "1 test"),
    ("test", "Run cargo test", Status::Failed, "expected \"Hello!\", got \"\""),
    ("edit", "Edit src/main.rs", Status::Completed, "+    println!(\"Hello!\");"),
    ("retest", "Run cargo test again", Status::Completed, "1 test passed"),
];

struct ToolCallGroupDemo {
    open: HashSet<&'static str>,
    /// How many calls have finished.
    finished: usize,
    run: Option<Task<()>>,
}

impl ToolCallGroupDemo {
    fn new() -> Self {
        Self {
            open: HashSet::from(["group"]),
            finished: CALLS.len(),
            run: None,
        }
    }

    fn set_open(&mut self, id: &'static str, open: bool, cx: &mut Context<Self>) {
        if open {
            self.open.insert(id);
        } else {
            self.open.remove(id);
        }
        cx.notify();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.finished = 0;
        self.run = Some(cx.spawn(async move |this, cx| {
            for finished in 1..=CALLS.len() {
                cx.background_executor()
                    .timer(Duration::from_millis(900))
                    .await;
                let shown = this.update(cx, |this, cx| {
                    this.finished = finished;
                    if finished == CALLS.len() {
                        this.run = None;
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }

    fn calls(&self, cx: &mut Context<Self>) -> Vec<ToolCall> {
        // The agent adds calls as it goes, so later ones are not there yet.
        let calls = CALLS.iter().take(self.finished + 1).enumerate();
        calls
            .map(|(index, &(id, title, result, details))| {
                let finished = index < self.finished;
                ToolCall::new(id, title)
                    .status(if finished { result } else { Status::Running })
                    .open(self.open.contains(id))
                    .on_toggle(cx.listener(move |this, open, _, cx| this.set_open(id, *open, cx)))
                    .child(if finished { details } else { "Running…" })
            })
            .collect()
    }
}

impl Render for ToolCallGroupDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let group = ToolCallGroup::new("group")
            .running(self.run.is_some())
            .calls(self.calls(cx))
            .open(self.open.contains("group"))
            .on_toggle(cx.listener(|this, open, _, cx| this.set_open("group", *open, cx)));
        // snippet:end

        div()
            .id("tool-call-group-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex().w_full().gap_3().child(group).child(
                    div().flex().child(
                        Button::new("run-again")
                            .outline()
                            .small()
                            .label("Run again")
                            .disabled(self.run.is_some())
                            .on_click(cx.listener(|this, _, _, cx| this.start(cx))),
                    ),
                ),
            )
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToolCallGroupDemo::new()).into()
}
