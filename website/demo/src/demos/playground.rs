use std::{collections::HashSet, time::Duration};

use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Task, Window,
    component::{ActiveTheme as _, Disableable as _, Sizable as _, button::Button, h_flex, text::TextView, v_flex},
    div,
    prelude::FluentBuilder as _,
};
use gpui_kit_ai::{
    Approval, ApprovalKind, ApprovalOption, Plan, PlanStep, PromptInput, PromptInputEvent,
    PromptInputState, Reasoning, Status, ToolCall,
};

const SAMPLE_PROMPT: &str = "Add a greeting to main.rs and clean target/tmp";

struct PlaygroundDemo {
    open: HashSet<&'static str>,
    thinking: bool,
    read_status: Status,
    edit_status: Status,
    clean_status: Status,
    test_status: Status,
    approval_visible: bool,
    approved: Option<SharedString>,
    last_prompt: Option<SharedString>,
    prompt: Entity<PromptInputState>,
    turn_task: Option<Task<()>>,
    _subscription: Subscription,
}

impl PlaygroundDemo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        let _subscription = cx.subscribe(&prompt, |this, _, event, cx| match event {
            PromptInputEvent::Submit(text) => this.start_turn(text.clone(), cx),
            PromptInputEvent::Stop => this.stop_turn(cx),
            _ => {}
        });

        Self {
            open: HashSet::from(["edit"]),
            thinking: false,
            read_status: Status::Completed,
            edit_status: Status::Completed,
            clean_status: Status::Running,
            test_status: Status::Pending,
            approval_visible: true,
            approved: None,
            last_prompt: None,
            prompt,
            turn_task: None,
            _subscription,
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

    fn start_turn(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.turn_task = None;
        self.last_prompt = Some(text);
        self.thinking = true;
        self.read_status = Status::Running;
        self.edit_status = Status::Pending;
        self.clean_status = Status::Pending;
        self.test_status = Status::Pending;
        self.approval_visible = false;
        self.approved = None;
        self.open.remove("thought");
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(true, cx));

        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(850))
                .await;
            let keep_going = this
                .update(cx, |this, cx| {
                    this.thinking = false;
                    this.read_status = Status::Completed;
                    this.edit_status = Status::Running;
                    this.open.insert("edit");
                    cx.notify();
                })
                .is_ok();
            if !keep_going {
                return;
            }

            cx.background_executor()
                .timer(Duration::from_millis(950))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.edit_status = Status::Completed;
                this.clean_status = Status::Running;
                this.approval_visible = true;
                this.turn_task = None;
                this.prompt
                    .update(cx, |prompt, cx| prompt.set_running(false, cx));
                cx.notify();
            });
        });
        self.turn_task = Some(task);
        cx.notify();
    }

    fn stop_turn(&mut self, cx: &mut Context<Self>) {
        self.turn_task = None;
        self.thinking = false;
        if self.read_status == Status::Running {
            self.read_status = Status::Cancelled;
        }
        if self.edit_status == Status::Running {
            self.edit_status = Status::Cancelled;
        }
        if self.clean_status == Status::Running {
            self.clean_status = Status::Cancelled;
        }
        if self.test_status == Status::Running {
            self.test_status = Status::Cancelled;
        }
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(false, cx));
        cx.notify();
    }

    fn handle_approval(&mut self, choice: SharedString, cx: &mut Context<Self>) {
        self.approved = Some(choice.clone());
        self.turn_task = None;

        if choice.as_ref() == "Rejected" {
            self.clean_status = Status::Cancelled;
            self.test_status = Status::Cancelled;
            self.prompt
                .update(cx, |prompt, cx| prompt.set_running(false, cx));
            cx.notify();
            return;
        }

        self.clean_status = Status::Completed;
        self.test_status = Status::Running;
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(true, cx));

        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(700))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.test_status = Status::Completed;
                this.turn_task = None;
                this.prompt
                    .update(cx, |prompt, cx| prompt.set_running(false, cx));
                cx.notify();
            });
        });
        self.turn_task = Some(task);
        cx.notify();
    }

    fn tool_call(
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

impl Render for PlaygroundDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.prompt.read(cx).is_running();
        let muted = cx.theme().muted_foreground;

        let header = h_flex()
            .justify_between()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(
                        self.last_prompt
                            .clone()
                            .unwrap_or_else(|| "Agent session".into()),
                    ),
            )
            .child(
                Button::new("replay-turn")
                    .outline()
                    .small()
                    .label("Replay turn")
                    .disabled(running)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.start_turn(SAMPLE_PROMPT.into(), cx);
                    })),
            );

        // snippet:start
        let turn = v_flex()
            .w_full()
            .gap_2()
            .child(
                Reasoning::new("thought")
                    .streaming(self.thinking)
                    .duration(Duration::from_secs(3))
                    .open(self.open.contains("thought"))
                    .on_toggle(cx.listener(|this, open, _, cx| {
                        this.set_open("thought", *open, cx);
                    }))
                    .child("`src/main.rs` has an empty `main`. I will add a greeting and remove `target/tmp` after your approval."),
            )
            .child(
                self.tool_call("read", "Read src/main.rs", self.read_status, cx)
                    .child("fn main() {}"),
            )
            .child(
                self.tool_call("edit", "Edit src/main.rs", self.edit_status, cx)
                    .child(TextView::markdown(
                        "playground-diff",
                        "```diff\n-fn main() {}\n+fn main() {\n+    println!(\"Hello!\");\n+}\n```",
                    )),
            )
            .when(self.approval_visible, |this| {
                this.child(
                    Approval::new("approval", "Run this command?")
                        .child(TextView::markdown(
                            "playground-cmd",
                            "```sh\nrm -rf target/tmp\n```",
                        ))
                        .options([
                            ApprovalOption::new("Allowed once", "Allow", ApprovalKind::AllowOnce),
                            ApprovalOption::new(
                                "Always allowed",
                                "Always allow",
                                ApprovalKind::AllowAlways,
                            ),
                            ApprovalOption::new("Rejected", "Reject", ApprovalKind::Reject),
                        ])
                        .when_some(self.approved.clone(), |this, outcome| this.chosen(outcome))
                        .on_choose(cx.listener(|this, id: &SharedString, _, cx| {
                            this.handle_approval(id.clone(), cx);
                        })),
                )
            })
            .child(Plan::new("plan", "Add a greeting").steps([
                PlanStep::new("Read src/main.rs").status(self.read_status),
                PlanStep::new("Edit src/main.rs").status(self.edit_status),
                PlanStep::new("Clean target/tmp").status(self.clean_status),
                PlanStep::new("Run cargo test").status(self.test_status),
            ]))
            .child(PromptInput::new(&self.prompt).child("Demo model"));
        // snippet:end

        div()
            .id("playground-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_4()
            .child(v_flex().w_full().gap_2().child(header).child(turn))
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| PlaygroundDemo::new(window, cx)).into()
}
