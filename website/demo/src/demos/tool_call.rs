use std::collections::HashSet;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    component::{ActiveTheme as _, text::TextView, v_flex},
    div,
};
use gpui_kit_ai::{Status, ToolCall};

struct ToolCallDemo {
    open: HashSet<&'static str>,
}

impl ToolCallDemo {
    fn new() -> Self {
        Self {
            open: HashSet::from(["edit"]),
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

    fn call(
        &self,
        id: &'static str,
        title: &'static str,
        status: Status,
        cx: &mut Context<Self>,
    ) -> ToolCall {
        ToolCall::new(id, title)
            .status(status)
            .open(self.open.contains(id))
            .on_toggle(cx.listener(move |this, open, _, cx| this.set_open(id, *open, cx)))
    }
}

impl Render for ToolCallDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let calls = v_flex()
            .w_full()
            .gap_2()
            .child(
                self.call("read", "Read src/main.rs", Status::Completed, cx)
                    .child("fn main() {}"),
            )
            .child(
                self.call("edit", "Edit src/main.rs", Status::Running, cx)
                    .child(TextView::markdown(
                        "edit-diff",
                        "```diff\n-fn main() {}\n+fn main() {\n+    println!(\"Hello!\");\n+}\n```",
                    )),
            )
            .child(
                self.call("test", "Run cargo test", Status::Failed, cx)
                    .child("test greeting_prints_hello ... FAILED (expected \"Hello!\")"),
            )
            .child(
                self.call("changelog", "Update CHANGELOG.md", Status::Pending, cx)
                    .child("Waiting for tests to pass."),
            )
            .child(self.call("push", "Push to origin", Status::Cancelled, cx));
        // snippet:end

        div()
            .id("tool-call-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(calls)
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ToolCallDemo::new()).into()
}
