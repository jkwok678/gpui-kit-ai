//! Every component in one window. `cargo run --example gallery`

use std::{collections::HashSet, time::Duration};

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TaskExt as _,
    Window, WindowOptions,
    component::{ActiveTheme as _, text::TextView, v_flex},
    div,
    prelude::FluentBuilder as _,
    px,
};
use gpui_kit_ai::{
    Approval, ApprovalKind, ApprovalOption, ChangedFile, ChangedFiles, Checkpoint, ContextUsage,
    FileChange, MessageQueue, Plan, PlanStep, PromptInput, PromptInputEvent, PromptInputState,
    PromptPicker, PromptPickerOption, QueuedMessage, Reasoning, RunError, Source, Sources, Status,
    Suggestions, TerminalOutput, ToolCall, ToolCallGroup,
};

const TEST_OUTPUT: &str = "\
running 2 tests
test parses_arguments ... \x1b[32mok\x1b[0m
test prints_a_greeting ... \x1b[1;31mFAILED\x1b[0m

test result: \x1b[31mFAILED\x1b[0m. 1 passed; 1 failed
";

struct Gallery {
    open: HashSet<&'static str>,
    approved: Option<SharedString>,
    retrying: bool,
    restored: bool,
    /// The changed files the user has not decided about.
    changes: Vec<&'static str>,
    last_prompt: Option<SharedString>,
    prompt: Entity<PromptInputState>,
    /// The ID and text of each message.
    queue: Vec<(SharedString, SharedString)>,
    model: SharedString,
    effort: SharedString,
    _subscription: Subscription,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        prompt.update(cx, |prompt, cx| {
            prompt.set_can_queue(true, cx);
            prompt.set_running(true, cx);
        });
        let _subscription = cx.subscribe(&prompt, |this, prompt, event, cx| {
            match event {
                PromptInputEvent::Submit(text) => this.last_prompt = Some(text.clone()),
                PromptInputEvent::Queue(text) => {
                    // Messages are never reordered, so this is unique.
                    let id = this
                        .queue
                        .last()
                        .map_or(0, |(id, _)| id.parse().unwrap_or(0))
                        + 1;
                    this.queue.push((id.to_string().into(), text.clone()));
                }
                _ => {}
            }
            // There is no agent here, so sending only starts "working".
            let running = !matches!(event, PromptInputEvent::Stop);
            prompt.update(cx, |prompt, cx| prompt.set_running(running, cx));
            cx.notify();
        });
        Self {
            open: HashSet::from(["edit", "test", "sources"]),
            approved: None,
            retrying: false,
            restored: false,
            changes: vec!["src/main.rs", "src/old.rs"],
            last_prompt: None,
            prompt,
            queue: vec![("1".into(), "Then run the tests".into())],
            model: "large".into(),
            effort: "medium".into(),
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

    fn changed_files(&self, cx: &mut Context<Self>) -> ChangedFiles {
        let files = self.changes.iter().map(|&path| {
            let file = ChangedFile::new(path).open(self.open.contains(path));
            if path == "src/old.rs" {
                file.change(FileChange::Deleted).removed(40)
            } else {
                file.added(3).removed(1).child("3 lines instead of 1")
            }
        });
        ChangedFiles::new("changes")
            .files(files)
            .on_toggle(cx.listener(|this, path: &SharedString, _, cx| {
                if let Some(&path) = this.changes.iter().find(|other| **other == path.as_ref()) {
                    this.set_open(path, !this.open.contains(path), cx);
                }
            }))
            .on_keep(cx.listener(|this, path: &SharedString, _, cx| this.decide(path, cx)))
            .on_undo(cx.listener(|this, path: &SharedString, _, cx| this.decide(path, cx)))
            .on_keep_all(cx.listener(|this, _, _, cx| {
                this.changes.clear();
                cx.notify();
            }))
            .on_undo_all(cx.listener(|this, _, _, cx| {
                this.changes.clear();
                cx.notify();
            }))
    }

    /// There is no repository here, so keeping and undoing look the same.
    fn decide(&mut self, path: &SharedString, cx: &mut Context<Self>) {
        self.changes.retain(|other| *other != path.as_ref());
        cx.notify();
    }

    /// Takes a message out of the queue.
    fn take(&mut self, id: &SharedString, cx: &mut Context<Self>) -> Option<SharedString> {
        cx.notify();
        let index = self.queue.iter().position(|(other, _)| other == id)?;
        Some(self.queue.remove(index).1)
    }

    fn message_queue(&self, cx: &mut Context<Self>) -> MessageQueue {
        let messages = self.queue.iter();
        MessageQueue::new("queue")
            .messages(messages.map(|(id, text)| QueuedMessage::new(id.clone(), text.clone())))
            .on_send_now(cx.listener(|this, id: &SharedString, _, cx| {
                this.last_prompt = this.take(id, cx);
            }))
            .on_edit(cx.listener(|this, id: &SharedString, window, cx| {
                if let Some(text) = this.take(id, cx) {
                    this.prompt
                        .update(cx, |prompt, cx| prompt.edit(&text, window, cx));
                }
            }))
            .on_remove(cx.listener(|this, id: &SharedString, _, cx| {
                this.take(id, cx);
            }))
    }

    fn model_picker(&self, cx: &mut Context<Self>) -> PromptPicker {
        PromptPicker::new("model", "Model")
            .options([
                PromptPickerOption::new("large", "Demo Large"),
                PromptPickerOption::new("small", "Demo Small"),
            ])
            .selected(self.model.clone())
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.model = id.clone();
                cx.notify();
            }))
    }

    fn effort_picker(&self, cx: &mut Context<Self>) -> PromptPicker {
        PromptPicker::new("effort", "Effort")
            .options([
                PromptPickerOption::new("low", "Low"),
                PromptPickerOption::new("medium", "Medium"),
                PromptPickerOption::new("high", "High"),
            ])
            .selected(self.effort.clone())
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.effort = id.clone();
                cx.notify();
            }))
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

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let section = |title: &'static str| div().pt_4().text_sm().text_color(muted).child(title);
        let content = v_flex()
            .w_full()
            .max_w(px(680.))
            .gap_2()
            .child(section("Reasoning"))
            .child(Reasoning::new("thinking").streaming(true))
            .child(
                Reasoning::new("thought")
                    .duration(Duration::from_secs(4))
                    .open(self.open.contains("thought"))
                    .on_toggle(cx.listener(|this, open, _, cx| this.set_open("thought", *open, cx)))
                    .child("The file is empty, so I only need to add a function."),
            )
            .child(section("Tool calls"))
            .child(
                self.tool_call("read", "Read main.rs", Status::Completed, cx)
                    .child("fn main() {}"),
            )
            .child(
                self.tool_call("edit", "Edit main.rs", Status::Running, cx)
                    .child(TextView::markdown(
                        "edit-diff",
                        "```diff\n-fn main() {}\n+fn main() {\n+    println!(\"Hello!\");\n+}\n```",
                    )),
            )
            .child(
                self.tool_call("test", "Run cargo test", Status::Failed, cx)
                    .child(
                        TerminalOutput::new("test-output", TEST_OUTPUT)
                            .command("cargo test")
                            .exit_code(101),
                    ),
            )
            .child(self.tool_call("push", "Push to origin", Status::Cancelled, cx))
            .child(section("Tool call group"))
            .child(
                ToolCallGroup::new("group")
                    .running(true)
                    .calls([
                        self.tool_call("search", "Search for greetings", Status::Completed, cx),
                        self.tool_call("build", "Run cargo build", Status::Failed, cx)
                            .child("1 error"),
                        self.tool_call("docs", "Read the GPUI docs", Status::Running, cx),
                    ])
                    .open(self.open.contains("group"))
                    .on_toggle(cx.listener(|this, open, _, cx| this.set_open("group", *open, cx))),
            )
            .child(section("Changed files"))
            .child(self.changed_files(cx))
            .child(section("Approval"))
            .child(
                Approval::new("approval", "Run this command?")
                    .child(TextView::markdown("command", "```sh\nrm -rf build/\n```"))
                    .options([
                        ApprovalOption::new("Allowed once", "Allow", ApprovalKind::AllowOnce),
                        ApprovalOption::new(
                            "Always allowed",
                            "Always allow",
                            ApprovalKind::AllowAlways,
                        ),
                        ApprovalOption::new("Rejected", "Reject", ApprovalKind::Reject),
                    ])
                    .when_some(self.approved.clone(), |this, answer| this.chosen(answer))
                    .on_choose(cx.listener(|this, id: &SharedString, _, cx| {
                        this.approved = Some(id.clone());
                        cx.notify();
                    })),
            )
            .child(section("Plan"))
            .child(Plan::new("plan", "Add a greeting").steps([
                PlanStep::new("Read main.rs").status(Status::Completed),
                PlanStep::new("Print a greeting").status(Status::Running),
                PlanStep::new("Run the tests"),
                PlanStep::new("Publish the crate").status(Status::Cancelled),
            ]))
            .child(section("Run error"))
            .child(
                RunError::new("error", "The model is overloaded")
                    .detail("529 overloaded_error: Overloaded")
                    // There is no agent here, so this never ends.
                    .when(self.retrying, |this| this.retrying("Retrying…"))
                    .on_retry(cx.listener(|this, _, _, cx| {
                        this.retrying = true;
                        cx.notify();
                    })),
            )
            .child(section("Checkpoint"))
            .child(
                Checkpoint::new("checkpoint", "After the greeting")
                    .detail("3 files")
                    .restored(self.restored)
                    .on_restore(cx.listener(|this, _, _, cx| {
                        this.restored = true;
                        cx.notify();
                    })),
            )
            .child(section("Sources"))
            .child(
                Sources::new("sources")
                    .sources([
                        Source::new("https://gpui.rs", "GPUI").detail("gpui.rs"),
                        Source::new("https://gpui-kit.com", "GPUI Kit").detail("gpui-kit.com"),
                    ])
                    .open(self.open.contains("sources"))
                    .on_toggle(cx.listener(|this, open, _, cx| this.set_open("sources", *open, cx)))
                    .on_select(|url, _, cx| cx.open_url(url)),
            )
            .child(section("Suggestions"))
            .child(
                Suggestions::new("suggestions")
                    .suggestions(["Run the tests", "Explain the changes", "Commit this"])
                    .on_select(cx.listener(|this, text: &SharedString, window, cx| {
                        this.prompt
                            .update(cx, |prompt, cx| prompt.edit(text, window, cx));
                    })),
            )
            .child(section("Message queue and prompt input"))
            .child(self.message_queue(cx))
            .child(
                PromptInput::new(&self.prompt)
                    .child(self.model_picker(cx))
                    // Not every model lets the user choose the effort.
                    .when(self.model == "large", |this| {
                        this.child(self.effort_picker(cx))
                    })
                    .child(
                        ContextUsage::new("context", 84_200, 200_000)
                            .detail("Input", "80.1k")
                            .detail("Output", "4.1k")
                            .detail("Cost", "$0.18"),
                    ),
            )
            .children(
                self.last_prompt
                    .as_ref()
                    .map(|p| section("Last prompt").child(p.clone())),
            );

        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .child(content)
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
