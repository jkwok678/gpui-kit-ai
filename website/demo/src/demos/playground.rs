use std::{collections::HashSet, time::Duration};

use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Task, Window,
    component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, text::TextView, v_flex},
    div, point,
    prelude::FluentBuilder as _,
    px,
};
use gpui_kit_ai::{
    Approval, ApprovalKind, ApprovalOption, ChangedFile, ChangedFiles, Checkpoint, ContextUsage,
    FileChange, MessageQueue, Plan, PlanStep, PromptInput, PromptInputEvent, PromptInputState,
    PromptPicker, PromptPickerOption, QueuedMessage, Reasoning, RunError, Source, Sources, Status,
    Suggestions, TerminalOutput, ToolCall, ToolCallGroup,
};

const SAMPLE_PROMPT: &str = "Add a greeting to main.rs and clean target/tmp";
const SUGGESTIONS: [&str; 3] = [
    SAMPLE_PROMPT,
    "Explain how this project is organized",
    "Write a test for the greeting",
];

/// The ID, title and result of each read and search.
const READS: [(&str, &str, &str); 3] = [
    ("read-main", "Read src/main.rs", "fn main() {}"),
    ("search", "Search for \"println!\"", "No matches in src/"),
    (
        "read-cargo",
        "Read Cargo.toml",
        "name = \"greeter\", edition = \"2024\"",
    ),
];

/// The path of each changed file, what happened to it, its new and removed
/// lines, and its changes.
const CHANGES: [(&str, FileChange, usize, usize, &str); 2] = [
    (
        "src/main.rs",
        FileChange::Modified,
        3,
        1,
        "```diff\n-fn main() {}\n+fn main() {\n+    println!(\"Hello!\");\n+}\n```",
    ),
    (
        "tests/greeting.rs",
        FileChange::Added,
        4,
        0,
        "```diff\n+#[test]\n+fn prints_a_greeting() {\n+    assert_eq!(greeting(), \"Hello!\\n\");\n+}\n```",
    ),
];

/// What `cargo test` prints, with its ANSI colors.
const TEST_LINES: [&str; 5] = [
    "\x1b[1;32m   Compiling\x1b[0m greeter v0.1.0\n",
    "\x1b[1;32m    Finished\x1b[0m `test` profile in 0.84s\n\n",
    "running 1 test\n",
    "test prints_a_greeting ... \x1b[32mok\x1b[0m\n\n",
    "test result: \x1b[1;32mok\x1b[0m. 1 passed; 0 failed\n",
];

/// How the agent's turn ends.
#[derive(Clone, Copy, PartialEq)]
enum Reply {
    /// It is not there yet.
    None,
    Writing,
    Overloaded,
    Retrying,
    Answered,
    Rejected,
    Stopped,
}

struct PlaygroundDemo {
    open: HashSet<SharedString>,
    /// `None` once the user has gone back to the checkpoint.
    last_prompt: Option<SharedString>,
    thinking: bool,
    /// How many of the reads and searches have finished.
    reads: usize,
    read_status: Status,
    edit_status: Status,
    clean_status: Status,
    test_status: Status,
    approval_visible: bool,
    approved: Option<SharedString>,
    /// How many lines the tests have printed.
    test_lines: usize,
    reply: Reply,
    /// The model is only overloaded the first time, so that trying again works.
    was_overloaded: bool,
    /// The changed files the user has not decided about, and what they decided
    /// about the others.
    changes: Vec<&'static str>,
    decisions: Vec<String>,
    /// The ID and text of each message.
    queue: Vec<(SharedString, SharedString)>,
    next_id: usize,
    /// Queued messages that were sent, and how the agent answered them.
    follow_ups: Vec<(SharedString, Option<&'static str>)>,
    model: SharedString,
    effort: SharedString,
    prompt: Entity<PromptInputState>,
    scroll: ScrollHandle,
    /// The next thing the pretend agent does. Dropping it stops the agent.
    turn_task: Option<Task<()>>,
    _subscription: Subscription,
}

impl PlaygroundDemo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        prompt.update(cx, |prompt, cx| {
            prompt.set_can_queue(true, cx);
            // The agent is waiting for an approval.
            prompt.set_running(true, cx);
        });
        let _subscription = cx.subscribe(&prompt, |this, _, event, cx| match event {
            PromptInputEvent::Submit(text) => this.start_turn(text.clone(), cx),
            PromptInputEvent::Queue(text) => this.push(text.clone(), cx),
            PromptInputEvent::Stop => this.stop_turn(cx),
            _ => {}
        });

        Self {
            // Closed, so that the approval fits below it in the first frame.
            open: HashSet::new(),
            last_prompt: Some(SAMPLE_PROMPT.into()),
            thinking: false,
            reads: READS.len(),
            read_status: Status::Completed,
            edit_status: Status::Completed,
            clean_status: Status::Running,
            test_status: Status::Pending,
            approval_visible: true,
            approved: None,
            test_lines: 0,
            reply: Reply::None,
            was_overloaded: false,
            changes: CHANGES.map(|change| change.0).to_vec(),
            decisions: Vec::new(),
            queue: Vec::new(),
            next_id: 0,
            follow_ups: Vec::new(),
            model: "large".into(),
            effort: "medium".into(),
            prompt,
            scroll: ScrollHandle::new(),
            turn_task: None,
            _subscription,
        }
    }

    fn set_open(&mut self, id: impl Into<SharedString>, open: bool, cx: &mut Context<Self>) {
        if open {
            self.open.insert(id.into());
        } else {
            self.open.remove(&id.into());
        }
        cx.notify();
    }

    fn set_running(&mut self, running: bool, cx: &mut Context<Self>) {
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(running, cx));
        cx.notify();
    }

    /// Does `step` after a pause, and scrolls to what it added.
    fn after(
        &mut self,
        millis: u64,
        cx: &mut Context<Self>,
        step: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        self.turn_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(millis))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.turn_task = None;
                step(this, cx);
                this.scroll.scroll_to_bottom();
                cx.notify();
            });
        }));
    }

    /// Forgets the turn and everything that was waiting for it.
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.turn_task = None;
        self.last_prompt = None;
        self.thinking = false;
        self.reads = 0;
        self.read_status = Status::Pending;
        self.edit_status = Status::Pending;
        self.clean_status = Status::Pending;
        self.test_status = Status::Pending;
        self.approval_visible = false;
        self.approved = None;
        self.test_lines = 0;
        self.reply = Reply::None;
        self.changes = CHANGES.map(|change| change.0).to_vec();
        self.decisions.clear();
        self.queue.clear();
        self.follow_ups.clear();
        self.open.clear();
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.set_running(false, cx);
    }

    fn start_turn(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.reset(cx);
        self.last_prompt = Some(text);
        self.thinking = true;
        self.set_running(true, cx);
        self.after(900, cx, |this, cx| {
            this.thinking = false;
            this.read_status = Status::Running;
            this.read_next(cx);
        });
    }

    fn read_next(&mut self, cx: &mut Context<Self>) {
        self.after(500, cx, |this, cx| {
            this.reads += 1;
            if this.reads < READS.len() {
                this.read_next(cx);
                return;
            }
            this.read_status = Status::Completed;
            this.edit_status = Status::Running;
            this.open.insert("edit".into());
            this.after(1100, cx, |this, _| {
                this.edit_status = Status::Completed;
                this.clean_status = Status::Running;
                this.approval_visible = true;
            });
        });
    }

    fn handle_approval(&mut self, choice: SharedString, cx: &mut Context<Self>) {
        self.approved = Some(choice.clone());

        if choice.as_ref() == "Rejected" {
            self.clean_status = Status::Cancelled;
            self.test_status = Status::Cancelled;
            self.reply = Reply::Rejected;
            self.scroll.scroll_to_bottom();
            self.finish(cx);
            return;
        }

        self.clean_status = Status::Completed;
        self.test_status = Status::Running;
        self.scroll.scroll_to_bottom();
        self.run_tests(cx);
        cx.notify();
    }

    fn run_tests(&mut self, cx: &mut Context<Self>) {
        self.after(450, cx, |this, cx| {
            if this.test_lines < TEST_LINES.len() {
                this.test_lines += 1;
                this.run_tests(cx);
                return;
            }
            this.test_status = Status::Completed;
            this.reply = Reply::Writing;
            this.after(900, cx, |this, cx| {
                this.reply = if this.was_overloaded {
                    Reply::Answered
                } else {
                    Reply::Overloaded
                };
                this.was_overloaded = true;
                if this.reply == Reply::Answered {
                    this.answer(cx);
                } else {
                    // The run failed, so queued messages keep waiting.
                    this.set_running(false, cx);
                }
            });
        });
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        self.stop_follow_up();
        self.reply = Reply::Retrying;
        self.set_running(true, cx);
        self.after(1500, cx, |this, cx| {
            this.answer(cx);
        });
    }

    fn answer(&mut self, cx: &mut Context<Self>) {
        self.reply = Reply::Answered;
        self.finish(cx);
    }

    /// Ends the run, or goes on with the next queued message.
    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.queue.is_empty() {
            self.set_running(false, cx);
        } else {
            let (_, next) = self.queue.remove(0);
            self.follow_up(next, cx);
        }
    }

    fn follow_up(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.follow_ups.push((text, None));
        self.scroll.scroll_to_bottom();
        self.set_running(true, cx);
        self.after(1500, cx, |this, cx| {
            if let Some((_, answer)) = this.follow_ups.last_mut() {
                *answer = Some(
                    "Got it. There is no model behind this demo, so it only acts out the first turn.",
                );
            }
            this.finish(cx);
        });
    }

    /// Leaves the queue alone, because the user may want to change it first.
    fn stop_turn(&mut self, cx: &mut Context<Self>) {
        self.turn_task = None;
        self.thinking = false;
        for status in [
            &mut self.read_status,
            &mut self.edit_status,
            &mut self.clean_status,
            &mut self.test_status,
        ] {
            if *status == Status::Running {
                *status = Status::Cancelled;
            }
        }
        if self.approval_visible && self.approved.is_none() {
            self.approved = Some("Cancelled".into());
        }
        self.stop_follow_up();
        // A turn that has already ended keeps its answer or its error.
        if matches!(self.reply, Reply::None | Reply::Writing | Reply::Retrying) {
            self.reply = Reply::Stopped;
        }
        self.set_running(false, cx);
    }

    fn stop_follow_up(&mut self) {
        if let Some((_, answer @ None)) = self.follow_ups.last_mut() {
            *answer = Some("Stopped.");
        }
    }

    fn push(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.queue.push((self.next_id.to_string().into(), text));
        self.next_id += 1;
        cx.notify();
    }

    fn take(&mut self, id: &SharedString, cx: &mut Context<Self>) -> Option<SharedString> {
        cx.notify();
        let index = self.queue.iter().position(|(other, _)| other == id)?;
        Some(self.queue.remove(index).1)
    }

    /// Interrupts what the agent is doing with a queued message.
    fn send_now(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        let Some(text) = self.take(id, cx) else {
            return;
        };
        if self.prompt.read(cx).is_running() {
            self.stop_turn(cx);
        }
        self.follow_up(text, cx);
    }

    /// There is no repository here, so keeping and undoing only differ in what
    /// is said about them.
    fn decide(&mut self, path: Option<&SharedString>, verb: &str, cx: &mut Context<Self>) {
        let decisions = &mut self.decisions;
        self.changes.retain(|change| {
            let decided = path.is_none_or(|path| path == change);
            if decided {
                decisions.push(format!("{verb} {change}"));
            }
            !decided
        });
        cx.notify();
    }

    /// The model and effort decide how much the pretend model uses and costs.
    fn tokens_used(&self) -> u64 {
        let mut used = 9_400;
        if self.last_prompt.is_some() {
            used += 3_100 * self.reads as u64;
            if self.edit_status == Status::Completed {
                used += 14_800;
            }
            used += 5_200 * self.test_lines as u64;
            if self.reply == Reply::Answered {
                used += 8_600;
            }
        }
        used + 2_300 * self.follow_ups.len() as u64
    }
}

// snippet:start
impl PlaygroundDemo {
    fn checkpoint(&self, cx: &mut Context<Self>) -> Checkpoint {
        Checkpoint::new("checkpoint", "Before this turn")
            .detail("2 files")
            .restored(self.last_prompt.is_none())
            // No button while the agent is busy.
            .when(self.turn_task.is_none(), |this| {
                this.on_restore(cx.listener(|this, _, _, cx| this.reset(cx)))
            })
    }

    fn reasoning(&self, cx: &mut Context<Self>) -> Reasoning {
        let seconds = match self.effort.as_ref() {
            "low" => 1,
            "high" => 8,
            _ => 3,
        };
        Reasoning::new("thought")
            .streaming(self.thinking)
            .duration(Duration::from_secs(seconds))
            .open(self.open.contains("thought"))
            .on_toggle(cx.listener(|this, open, _, cx| this.set_open("thought", *open, cx)))
            .child("src/main.rs has an empty main function. I will add a greeting and a test, then remove target/tmp after your approval.")
    }

    fn plan(&self) -> Plan {
        Plan::new("plan", "Add a greeting").steps([
            PlanStep::new("Read the project").status(self.read_status),
            PlanStep::new("Add the greeting and a test").status(self.edit_status),
            PlanStep::new("Clean target/tmp").status(self.clean_status),
            PlanStep::new("Run cargo test").status(self.test_status),
        ])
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

    fn reads(&self, cx: &mut Context<Self>) -> ToolCallGroup {
        let running = self.read_status == Status::Running;
        // The agent adds calls as it goes, so later ones are not there yet.
        let started = running || self.read_status == Status::Cancelled;
        let shown = self.reads + usize::from(started);
        let calls = READS.iter().take(shown).enumerate();
        let calls = calls.map(|(index, &(id, title, result))| {
            let status = if index < self.reads {
                Status::Completed
            } else {
                self.read_status
            };
            self.tool_call(id, title, status, cx).child(result)
        });
        ToolCallGroup::new("reads")
            .running(running)
            .calls(calls.collect::<Vec<_>>())
            .open(self.open.contains("reads"))
            .on_toggle(cx.listener(|this, open, _, cx| this.set_open("reads", *open, cx)))
    }

    fn approval(&self, cx: &mut Context<Self>) -> Approval {
        Approval::new("approval", "Run this command?")
            .child(TextView::markdown(
                "command",
                "```sh\nrm -rf target/tmp\n```",
            ))
            .options([
                ApprovalOption::new("Allowed once", "Allow", ApprovalKind::AllowOnce),
                ApprovalOption::new("Always allowed", "Always allow", ApprovalKind::AllowAlways),
                ApprovalOption::new("Rejected", "Reject", ApprovalKind::Reject),
            ])
            .when_some(self.approved.clone(), |this, outcome| this.chosen(outcome))
            .on_choose(cx.listener(|this, id: &SharedString, _, cx| {
                this.handle_approval(id.clone(), cx);
            }))
    }

    fn terminal(&self) -> TerminalOutput {
        TerminalOutput::new("tests", TEST_LINES[..self.test_lines].concat())
            .command("cargo test")
            .when(self.test_status == Status::Completed, |this| {
                this.exit_code(0)
            })
    }

    fn run_error(&self, cx: &mut Context<Self>) -> RunError {
        RunError::new("overloaded", "The model is overloaded")
            .detail("529 overloaded_error: Overloaded (request req_demo)")
            .when(self.reply == Reply::Retrying, |this| {
                this.retrying("Retrying…")
            })
            .on_retry(cx.listener(|this, _, _, cx| this.retry(cx)))
    }

    fn sources(&self, cx: &mut Context<Self>) -> Sources {
        Sources::new("sources")
            .sources([
                Source::new(
                    "https://doc.rust-lang.org/std/macro.println.html",
                    "println! in std",
                )
                .detail("doc.rust-lang.org"),
                Source::new(
                    "https://doc.rust-lang.org/book/ch11-01-writing-tests.html",
                    "How to Write Tests",
                )
                .detail("doc.rust-lang.org"),
            ])
            .open(self.open.contains("sources"))
            .on_toggle(cx.listener(|this, open, _, cx| this.set_open("sources", *open, cx)))
            .on_select(|url: &SharedString, _, cx| {
                // Other schemes could open any app.
                if url.starts_with("https://") {
                    cx.open_url(url);
                }
            })
    }

    fn changed_files(&self, cx: &mut Context<Self>) -> ChangedFiles {
        let files = CHANGES
            .iter()
            .filter(|(path, ..)| self.changes.contains(path))
            .map(|&(path, change, added, removed, diff)| {
                ChangedFile::new(path)
                    .change(change)
                    .added(added)
                    .removed(removed)
                    .open(self.open.contains(path))
                    .child(TextView::markdown(path, diff))
            });
        let changes = ChangedFiles::new("changes")
            .files(files)
            .on_toggle(cx.listener(|this, path: &SharedString, _, cx| {
                this.set_open(path.clone(), !this.open.contains(path), cx);
            }));
        // Keep and undo wait until the agent is done with the files.
        if self.turn_task.is_some() {
            return changes;
        }
        changes
            .on_keep(cx.listener(|this, path, _, cx| this.decide(Some(path), "Kept", cx)))
            .on_undo(cx.listener(|this, path, _, cx| this.decide(Some(path), "Undid", cx)))
            .on_keep_all(cx.listener(|this, _, _, cx| this.decide(None, "Kept", cx)))
            .on_undo_all(cx.listener(|this, _, _, cx| this.decide(None, "Undid", cx)))
    }

    fn suggestions(&self, cx: &mut Context<Self>) -> Suggestions {
        Suggestions::new("suggestions")
            .suggestions(SUGGESTIONS)
            .on_select(cx.listener(|this, text: &SharedString, window, cx| {
                // The user can still change it before they send it.
                this.prompt
                    .update(cx, |prompt, cx| prompt.edit(text, window, cx));
            }))
    }

    fn message_queue(&self, cx: &mut Context<Self>) -> MessageQueue {
        let messages = self.queue.iter();
        MessageQueue::new("queue")
            .messages(messages.map(|(id, text)| QueuedMessage::new(id.clone(), text.clone())))
            .on_send_now(cx.listener(|this, id, _, cx| this.send_now(id, cx)))
            .on_edit(cx.listener(|this, id, window, cx| {
                if let Some(text) = this.take(id, cx) {
                    this.prompt
                        .update(cx, |prompt, cx| prompt.edit(&text, window, cx));
                }
            }))
            .on_remove(cx.listener(|this, id, _, cx| {
                this.take(id, cx);
            }))
    }

    fn prompt_input(&self, cx: &mut Context<Self>) -> PromptInput {
        let model = PromptPicker::new("model", "Model")
            .options([
                PromptPickerOption::new("large", "Demo Large"),
                PromptPickerOption::new("small", "Demo Small"),
            ])
            .selected(self.model.clone())
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.model = id.clone();
                cx.notify();
            }));
        let effort = PromptPicker::new("effort", "Effort")
            .options([
                PromptPickerOption::new("low", "Low"),
                PromptPickerOption::new("medium", "Medium"),
                PromptPickerOption::new("high", "High"),
            ])
            .selected(self.effort.clone())
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.effort = id.clone();
                cx.notify();
            }));
        let used = self.tokens_used();
        let (limit, price) = match self.model.as_ref() {
            "small" => (128_000, 0.8),
            _ => (200_000, 3.0),
        };
        let context = ContextUsage::new("context", used, limit)
            .detail(
                "Model",
                if limit == 128_000 {
                    "Demo Small"
                } else {
                    "Demo Large"
                },
            )
            .detail("Cost", format!("${:.2}", used as f64 * price / 1_000_000.));

        PromptInput::new(&self.prompt)
            .child(model)
            // Not every model lets the user choose the effort.
            .when(self.model == "large", |this| this.child(effort))
            .child(context)
    }
}
// snippet:end

impl Render for PlaygroundDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let bubble = cx.theme().muted;
        let radius = cx.theme().radius_lg;
        let note = |text: SharedString| div().text_sm().text_color(muted).child(text);
        let user = |text: SharedString| {
            h_flex().justify_end().child(
                div()
                    .max_w_3_4()
                    .px_3()
                    .py_1p5()
                    .rounded(radius)
                    .bg(bubble)
                    .text_sm()
                    .child(text),
            )
        };

        let header = h_flex()
            .px_4()
            .pt_4()
            .pb_2()
            .justify_between()
            .items_center()
            .gap_2()
            .child(div().text_xs().text_color(muted).child("Agent session"))
            .child(
                Button::new("replay-turn")
                    .outline()
                    .small()
                    .label("Replay turn")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.start_turn(SAMPLE_PROMPT.into(), cx);
                    })),
            );

        let mut transcript = v_flex().w_full().gap_2().child(self.checkpoint(cx));

        if let Some(prompt) = self.last_prompt.clone() {
            transcript = transcript
                .child(user(prompt))
                .child(self.reasoning(cx))
                .when(!self.thinking, |this| this.child(self.plan()))
                .when(self.read_status != Status::Pending, |this| {
                    this.child(self.reads(cx))
                })
                .when(self.edit_status != Status::Pending, |this| {
                    this.child(
                        self.tool_call(
                            "edit",
                            "Edit src/main.rs and add a test",
                            self.edit_status,
                            cx,
                        )
                        .child(TextView::markdown("edit-diff", CHANGES[0].4)),
                    )
                })
                .when(self.approval_visible, |this| this.child(self.approval(cx)))
                .when(
                    self.test_status == Status::Running || self.test_lines > 0,
                    |this| this.child(self.terminal()),
                );
            transcript = match self.reply {
                Reply::None => transcript,
                Reply::Writing => transcript.child(note("Writing the answer…".into())),
                Reply::Overloaded | Reply::Retrying => transcript.child(self.run_error(cx)),
                Reply::Answered => transcript
                    .child(div().text_sm().child(
                        "main now prints a greeting [1], a new test covers it [2], and it passes.",
                    ))
                    .child(self.sources(cx)),
                Reply::Rejected => {
                    transcript.child(div().text_sm().child(
                        "I left target/tmp alone and did not run the tests. The edit is done.",
                    ))
                }
                Reply::Stopped => transcript.child(note("Stopped.".into())),
            };
            if self.edit_status == Status::Completed {
                transcript = transcript.child(self.changed_files(cx));
                if !self.decisions.is_empty() {
                    transcript = transcript.child(note(self.decisions.join(" · ").into()));
                }
            }
        } else {
            transcript = transcript.child(note(
                "The turn is undone. Pick a prompt below, or write your own.".into(),
            ));
        }

        for (prompt, answer) in &self.follow_ups {
            transcript = transcript.child(user(prompt.clone())).child(match answer {
                Some(answer) => div().text_sm().child(*answer),
                None => note("Working…".into()),
            });
        }

        let footer = v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .px_4()
            .pb_4()
            .pt_2()
            .when(
                self.last_prompt.is_none() && self.follow_ups.is_empty(),
                |this| this.child(self.suggestions(cx)),
            )
            .child(self.message_queue(cx))
            .child(self.prompt_input(cx));

        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(header)
            .child(
                div()
                    .id("playground-demo")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px_4()
                    .pb_2()
                    .child(transcript),
            )
            .child(footer)
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| PlaygroundDemo::new(window, cx)).into()
}
