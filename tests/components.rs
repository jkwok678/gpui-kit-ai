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
fn a_header_that_cannot_be_opened_is_not_a_button(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .child(ToolCall::new("no-details", "Push").on_toggle(|_, _, _| {}))
            .child(ToolCall::new("no-handler", "Read").child("details"))
            .child(Reasoning::new("thinking").streaming(true))
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        assert!(window.find_all_by_role(Role::Button).is_empty());
        for (id, text) in [
            ("no-details", "Push, Pending"),
            ("no-handler", "Read, Pending"),
            ("thinking", "Thinking…"),
        ] {
            assert_eq!(window.find(id).value(), Some(text));
        }
    })
    .unwrap();
}

const LONG: &str = "cargo test --workspace --all-features --no-fail-fast -- \
    --include-ignored --test-threads=1 --nocapture a_very_long_test_name another_long_test_name";

#[gpui_kit::test]
fn a_tool_call_group_shows_its_calls_when_open(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(false));
    let shown = open.clone();
    let window = show(cx, move |_, _| {
        let shown = shown.clone();
        ToolCallGroup::new("group")
            .calls([
                ToolCall::new("read", "Read").status(Status::Completed),
                ToolCall::new("test", "Test").status(Status::Failed),
            ])
            .open(shown.get())
            .on_toggle(move |open, window, _| {
                shown.set(*open);
                window.refresh();
            })
            .into_any_element()
    });
    for expected in [false, true] {
        assert_eq!(open.get(), expected);
        cx.update_window(window, |_, window, _| {
            let header = window.find("group");
            assert_eq!(header.expanded(), Some(expected));
            assert_eq!(header.label(), Some("2 tool calls, 1 failed"));
            assert_eq!(window.try_find("test").is_some(), expected);
        })
        .unwrap();
        click(cx, window, "group");
    }
    assert!(!open.get());
}

#[gpui_kit::test]
fn a_tool_call_group_is_read_out_once_it_is_finished(cx: &mut TestAppContext) {
    // Whether the group is running, and the status of its last call.
    let state = Rc::new(Cell::new((true, Status::Running)));
    let shown = state.clone();
    let window = show(cx, move |_, _| {
        let (running, status) = shown.get();
        ToolCallGroup::new("group")
            .running(running)
            .calls([
                ToolCall::new("read", "Read").status(Status::Completed),
                ToolCall::new("test", "Test").status(status),
            ])
            .into_any_element()
    });
    activate_accessibility(cx, window);
    assert!(announced(cx, window).is_empty());

    state.set((true, Status::Failed));
    assert!(announced(cx, window).is_empty(), "more calls may follow");
    state.set((false, Status::Failed));
    assert_eq!(announced(cx, window), ["2 tool calls, 1 failed"]);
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

#[gpui_kit::test]
fn a_plan_and_its_steps_are_accessible(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        Plan::new("plan", "Add a greeting")
            .steps([
                PlanStep::new("Read").status(Status::Completed),
                PlanStep::new("Write"),
            ])
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("List", "Add a greeting, 1 of 2 done"),
        ("ListItem", "Read, Completed"),
        ("ListItem", "Write, Pending"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }
}

#[gpui_kit::test]
fn an_approval_says_what_it_asks(cx: &mut TestAppContext) {
    let answered = Rc::new(Cell::new(false));
    let shown = answered.clone();
    let window = show(cx, move |_, _| {
        let approval = approval();
        if shown.get() {
            approval.chosen("Allowed").into_any_element()
        } else {
            approval.into_any_element()
        }
    });
    activate_accessibility(cx, window);
    let group = ("Group".to_owned(), "Delete build/?".to_owned());
    assert!(accessible(cx, window).contains(&group));
    assert_eq!(announced(cx, window), ["Delete build/?"]);

    answered.set(true);
    let nodes = accessible(cx, window);
    for text in ["Delete build/?", "Allowed"] {
        assert!(nodes.contains(&("Label".to_owned(), text.to_owned())));
    }
    assert_eq!(announced(cx, window), ["Allowed"]);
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

#[gpui_kit::test]
fn terminal_output_is_accessible_and_can_be_copied(cx: &mut TestAppContext) {
    let lines: String = (1..=600)
        .map(|n| format!("\x1b[32mline {n}\x1b[0m\n"))
        .collect();
    let window = show(cx, move |_, _| {
        div()
            .child(
                TerminalOutput::new("tests", lines.clone())
                    .command("cargo test")
                    .exit_code(101),
            )
            .child(TerminalOutput::new("silent", "").exit_code(0))
            .child(TerminalOutput::new("started", ""))
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    let shown: Vec<_> = (101..=600).map(|n| format!("line {n}")).collect();
    for (role, text) in [
        ("Group", "Output of cargo test"),
        ("Label", "cargo test"),
        ("Label", "Exit code 101"),
        ("Label", "100 earlier lines are hidden"),
        ("Label", &shown.join("\n")),
        ("Label", "Exit code 0"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is missing");
    }

    // Only the first one has something to copy.
    click(cx, window, "copy");
    let all: Vec<_> = (1..=600).map(|n| format!("line {n}")).collect();
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied, Some(all.join("\n")));
}

#[gpui_kit::test]
fn terminal_output_follows_new_lines_until_the_user_scrolls_up(cx: &mut TestAppContext) {
    let output = Rc::new(RefCell::new("line\n".repeat(100)));
    let shown = output.clone();
    let window = show(cx, move |_, _| {
        TerminalOutput::new("terminal", shown.borrow().clone()).into_any_element()
    });
    // How far the end of the text is below the visible area.
    let below = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update_window(window, |_, window, _| {
            let end = window.find("output").bounds().bottom();
            f32::from(end - window.find("scroll").bounds().bottom())
        })
        .unwrap()
    };
    let scroll = |cx: &mut TestAppContext, y: f32| {
        let delta = ScrollDelta::Pixels(point(px(0.), px(y)));
        cx.update_window(window, |_, window, cx| window.scroll("scroll", delta, cx))
            .unwrap();
    };

    assert!(below(cx) <= 0., "it starts at the end");
    output.borrow_mut().push_str(&"more\n".repeat(100));
    assert!(below(cx) <= 0., "it follows new output");

    scroll(cx, 200.);
    let scrolled = below(cx);
    assert!(scrolled > 100.);
    output.borrow_mut().push_str(&"more\n".repeat(100));
    assert!(below(cx) > scrolled, "it stays where the user is reading");

    scroll(cx, -100_000.);
    output.borrow_mut().push_str(&"more\n".repeat(100));
    assert!(below(cx) <= 0., "it follows again from the end");

    scroll(cx, 200.);
    *output.borrow_mut() = "another run\n".repeat(100);
    assert!(below(cx) <= 0., "other output starts at its end");
}

#[gpui_kit::test]
fn terminal_output_is_not_squashed_in_a_full_column(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        let terminal = |id| TerminalOutput::new(id, "line\n".repeat(600));
        div()
            .flex()
            .flex_col()
            .size_full()
            .children(["one", "two", "three"].map(terminal))
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        for id in ["one", "two", "three"] {
            let terminal = window.find(id).bounds();
            let visible = window.within(id).find("scroll").bounds();
            let output = window.within(id).find("output").bounds();
            assert!(visible.bottom() <= terminal.bottom(), "{id} is cut off");
            assert!(output.bottom() <= visible.bottom(), "{id} is at its end");
            assert!(output.size.height > px(500. * 12.), "{id} has all lines");
        }
    })
    .unwrap();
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

#[gpui_kit::test]
fn a_picker_changes_a_setting_without_losing_the_prompt(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let model = Rc::new(RefCell::new(SharedString::from("large")));
    let shown = model.clone();
    let mut state = None;
    let window = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        state = Some(prompt.clone());
        let view = cx.new(|_| {
            Harness(move |_: &mut Window, _: &mut App| {
                let sink = shown.clone();
                let picker = PromptPicker::new("model", "Model")
                    .options([
                        PromptPickerOption::new("large", "Demo Large"),
                        PromptPickerOption::new("small", "Demo Small"),
                    ])
                    .selected(shown.borrow().clone())
                    .on_select(move |id, window, _| {
                        *sink.borrow_mut() = id.clone();
                        window.refresh();
                    });
                div()
                    .pt(px(300.))
                    .child(PromptInput::new(&prompt).child(picker))
                    .into_any_element()
            })
        });
        Root::new(view, window, cx)
    });
    let window = window.into();
    let textarea = cx.read(|cx| state.unwrap().read(cx).textarea().clone());
    cx.update_window(window, |_, window, cx| {
        textarea.update(cx, |textarea, cx| {
            textarea.set_value("draft", window, cx);
            textarea.focus(window, cx);
        });
    })
    .unwrap();
    draw(cx, window);

    let name = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            window.find("model").label().map(str::to_owned)
        })
        .unwrap()
    };
    assert_eq!(name(cx).as_deref(), Some("Model: Demo Large"));

    click(cx, window, "model");
    let item = cx
        .update_window(window, |_, window, _| {
            let item = window.find_by_label("Demo Small");
            let picker = window.find("model").bounds();
            assert!(item.bounds().bottom() <= picker.top(), "it opens upwards");
            item.path().last().cloned().unwrap()
        })
        .unwrap();
    click(cx, window, item);

    assert_eq!(*model.borrow(), "small");
    assert_eq!(name(cx).as_deref(), Some("Model: Demo Small"));
    cx.update_window(window, |_, window, cx| {
        let textarea = textarea.read(cx);
        assert_eq!(textarea.value(), "draft");
        assert!(gpui_kit::Focusable::focus_handle(textarea, cx).is_focused(window));
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_picker_that_cannot_change_anything_is_disabled(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        let option = PromptPickerOption::new("low", "Low");
        div()
            .child(PromptPicker::new("empty", "Effort").on_select(|_, _, _| {}))
            .child(PromptPicker::new("no-handler", "Effort").option(option.clone()))
            .child(
                PromptPicker::new("unknown", "Effort")
                    .option(option)
                    .selected("gone")
                    .on_select(|_, _, _| {}),
            )
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("empty").disabled(), Some(true));
        assert_eq!(window.find("no-handler").disabled(), Some(true));
        assert_ne!(window.find("unknown").disabled(), Some(true));
        assert_eq!(window.find("unknown").label(), Some("Effort"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn context_usage_opens_its_details(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .pt(px(300.))
            .child(
                ContextUsage::new("context", 84_200, 200_000)
                    .detail("Input", "80.1k")
                    .detail("Cost", "$0.18"),
            )
            .child(ContextUsage::new("plain", 250_000, 200_000))
            .child(ContextUsage::new("no-limit", 1_500, 0))
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let button = "Context: 42%, 84.2k of 200k tokens";
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("Button", button),
        ("Label", "Context: 125%, 250k of 200k tokens"),
        ("Label", "Context: 1.5k tokens"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }
    let buttons = nodes.iter().filter(|(role, _)| role == "Button");
    assert_eq!(buttons.count(), 1, "nothing to open without details");

    let cost = ("Label".to_owned(), "Cost: $0.18".to_owned());
    assert!(!nodes.contains(&cost));
    click(cx, window, "context");
    assert!(accessible(cx, window).contains(&cost));
    cx.update_window(window, |_, window, cx| {
        let details = window.find("tokens").bounds();
        assert!(details.bottom() <= window.find("context").bounds().top());
        window.press("escape", cx);
    })
    .unwrap();
    assert!(!accessible(cx, window).contains(&cost));
}

#[gpui_kit::test]
fn two_prompt_inputs_fit_in_a_narrow_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(280.), px(480.)), |window, cx| {
        let inputs = [(); 2].map(|_| cx.new(|cx| PromptInputState::new(window, cx)));
        let view = cx.new(|_| {
            Harness(move |_: &mut Window, _: &mut App| {
                let picker = |id: &'static str| {
                    PromptPicker::new(id, "A setting with a rather long name")
                        .option(PromptPickerOption::new("a", "A"))
                        .on_select(|_, _, _| {})
                };
                div()
                    .children(inputs.iter().map(|input| {
                        PromptInput::new(input)
                            .child(picker("one"))
                            .child(picker("two"))
                            .child(ContextUsage::new("context", 1, 2).detail("Cost", "$1"))
                    }))
                    .into_any_element()
            })
        });
        Root::new(view, window, cx)
    });
    let window = window.into();
    // GPUI panics here if two accessible elements have the same ID.
    activate_accessibility(cx, window);
    let send = ("Button".to_owned(), "Send".to_owned());
    let nodes = accessible(cx, window);
    assert_eq!(nodes.iter().filter(|node| **node == send).count(), 2);
    cx.update_window(window, |_, window, _| {
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(280.), "{:?}", element.path());
        }
    })
    .unwrap();
}
