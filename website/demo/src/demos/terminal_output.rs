use std::time::Duration;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Task, Window,
    component::{ActiveTheme as _, Disableable as _, Sizable as _, button::Button, v_flex},
    div,
    prelude::FluentBuilder as _,
};
use gpui_kit_ai::TerminalOutput;

const LINES: [&str; 8] = [
    "\x1b[1;32m   Compiling\x1b[0m greeter v0.1.0\n",
    "\x1b[1;36m    Building\x1b[0m [=====>       ] 1/2\r",
    "\x1b[K\x1b[1;32m    Finished\x1b[0m `test` profile in 0.84s\n\n",
    "running 2 tests\n",
    "test parses_arguments ... \x1b[32mok\x1b[0m\n",
    "test prints_a_greeting ... \x1b[31mFAILED\x1b[0m\n\n",
    "\x1b[2mexpected \"Hello!\", got \"\"\x1b[0m\n\n",
    "test result: \x1b[1;31mFAILED\x1b[0m. 1 passed; 1 failed\n",
];

struct TerminalOutputDemo {
    output: String,
    exit_code: Option<i32>,
    run: Option<Task<()>>,
}

impl TerminalOutputDemo {
    fn new() -> Self {
        Self {
            output: LINES.concat(),
            exit_code: Some(101),
            run: None,
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.output.clear();
        self.exit_code = None;
        self.run = Some(cx.spawn(async move |this, cx| {
            for line in LINES {
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                let shown = this.update(cx, |this, cx| {
                    this.output.push_str(line);
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.exit_code = Some(101);
                this.run = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl Render for TerminalOutputDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let terminal = TerminalOutput::new("tests", self.output.clone())
            .command("cargo test")
            .when_some(self.exit_code, |this, code| this.exit_code(code));
        // snippet:end

        div()
            .id("terminal-output-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex().w_full().gap_3().child(terminal).child(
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
    cx.new(|_| TerminalOutputDemo::new()).into()
}
