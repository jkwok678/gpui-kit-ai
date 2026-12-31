use super::*;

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

/// The ID and text of each message.
type Messages = Rc<RefCell<Vec<(SharedString, SharedString)>>>;

/// Opens a prompt input that can queue, below its queue. Returns the window, the
/// input, the messages, and the IDs the user sent now.
fn show_queue(
    cx: &mut TestAppContext,
) -> (
    AnyWindowHandle,
    gpui_kit::Entity<PromptInputState>,
    Messages,
    Rc<RefCell<Vec<SharedString>>>,
) {
    cx.update(gpui_kit::init);
    let (messages, sent) = (log::<(SharedString, SharedString)>(), log());
    let mut state = None;
    let window = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        prompt.update(cx, |prompt, cx| {
            prompt.set_running(true, cx);
            prompt.set_can_queue(true, cx);
        });
        let queue = messages.clone();
        cx.subscribe(&prompt, move |_, _, event, _| {
            if let PromptInputEvent::Queue(text) = event {
                let id = format!("{}", queue.borrow().len()).into();
                queue.borrow_mut().push((id, text.clone()));
            }
        })
        .detach();
        state = Some(prompt.clone());
        let (messages, sent) = (messages.clone(), sent.clone());
        let view = cx.new(|_| {
            Harness(move |_: &mut Window, _: &mut App| {
                let take = |messages: &Messages, id: &SharedString| {
                    let mut messages = messages.borrow_mut();
                    let index = messages.iter().position(|(other, _)| other == id).unwrap();
                    messages.remove(index).1
                };
                let (edit, remove) = (messages.clone(), messages.clone());
                let (sent, prompt_to_edit) = (sent.clone(), prompt.clone());
                let shown = messages.borrow();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        MessageQueue::new("queue")
                            .messages(
                                shown
                                    .iter()
                                    .map(|(id, text)| QueuedMessage::new(id.clone(), text.clone())),
                            )
                            .on_send_now(move |id, _, _| sent.borrow_mut().push(id.clone()))
                            .on_edit(move |id, window, cx| {
                                let text = take(&edit, id);
                                prompt_to_edit.update(cx, |p, cx| p.edit(&text, window, cx));
                            })
                            .on_remove(move |id, window, _| {
                                take(&remove, id);
                                window.refresh();
                            }),
                    )
                    .child(PromptInput::new(&prompt))
                    .into_any_element()
            })
        });
        Root::new(view, window, cx)
    });
    let window = window.into();
    draw(cx, window);
    (window, state.unwrap(), messages, sent)
}

fn write_and_queue(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    state: &gpui_kit::Entity<PromptInputState>,
    text: &str,
) {
    cx.update_window(window, |_, window, cx| {
        state.update(cx, |state, cx| state.edit(text, window, cx));
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, window, cx| window.press("enter", cx))
        .unwrap();
    draw(cx, window);
}

/// Clicks a button of one message.
fn click_in(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str, button: &str) {
    let button = ElementId::from(SharedString::from(button.to_owned()));
    cx.update_window(window, |_, window, cx| {
        let message = ElementId::from((ElementId::from("message"), SharedString::from(id)));
        window.within(message).click(button, cx);
    })
    .unwrap();
    draw(cx, window);
}

#[gpui_kit::test]
fn prompts_can_be_queued_while_the_agent_works(cx: &mut TestAppContext) {
    let (window, state, messages, sent) = show_queue(cx);
    let texts = || -> Vec<_> { messages.borrow().iter().map(|m| m.1.clone()).collect() };
    let draft = |cx: &mut TestAppContext| {
        cx.read(|cx| state.read(cx).textarea().read(cx).value().to_string())
    };
    let shows = |cx: &mut TestAppContext, id: &'static str| {
        cx.update_window(window, |_, window, _| window.try_find(id).is_some())
            .unwrap()
    };
    assert!(!shows(cx, "prompt-queue"), "there is nothing to queue");
    assert!(shows(cx, "prompt-stop"));

    write_and_queue(cx, window, &state, " first ");
    write_and_queue(cx, window, &state, "second");
    assert_eq!(texts(), ["first", "second"]);
    assert_eq!(draft(cx), "");

    cx.update_window(window, |_, window, cx| {
        state.update(cx, |state, cx| state.edit("third", window, cx));
    })
    .unwrap();
    draw(cx, window);
    assert!(shows(cx, "prompt-stop"), "the agent can still be stopped");
    click(cx, window, "prompt-queue");
    assert_eq!(texts(), ["first", "second", "third"]);

    click_in(cx, window, "1", "send-now");
    assert_eq!(*sent.borrow(), ["1"]);
    click_in(cx, window, "0", "remove");
    assert_eq!(texts(), ["second", "third"]);
}

#[gpui_kit::test]
fn editing_a_queued_message_keeps_the_draft(cx: &mut TestAppContext) {
    let (window, state, messages, _) = show_queue(cx);
    write_and_queue(cx, window, &state, "two\nlines");
    cx.update_window(window, |_, window, cx| {
        state.update(cx, |state, cx| state.edit("draft", window, cx));
    })
    .unwrap();
    draw(cx, window);

    click_in(cx, window, "0", "edit");
    assert!(messages.borrow().is_empty());
    cx.update_window(window, |_, window, cx| {
        let textarea = state.read(cx).textarea().read(cx);
        assert_eq!(textarea.value(), "two\nlines\n\ndraft");
        assert!(gpui_kit::Focusable::focus_handle(textarea, cx).is_focused(window));
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_queue_is_accessible_and_takes_no_room_when_empty(cx: &mut TestAppContext) {
    let (window, state, _, _) = show_queue(cx);
    activate_accessibility(cx, window);
    assert!(announced(cx, window).is_empty());
    let top = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            window.find("prompt-stop").bounds().top()
        })
        .unwrap()
    };
    let empty = top(cx);
    assert!(empty < px(60.), "{empty:?}");

    write_and_queue(cx, window, &state, "Run the tests");
    assert_eq!(announced(cx, window), ["1 queued"]);
    assert!(top(cx) > empty);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("List", "1 queued"),
        ("ListItem", "Run the tests"),
        ("Button", "Send now"),
        ("Button", "Edit"),
        ("Button", "Remove"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }

    click_in(cx, window, "0", "remove");
    assert!(announced(cx, window).is_empty());
    assert_eq!(top(cx), empty);
}

#[gpui_kit::test]
fn a_queued_message_only_has_the_buttons_that_do_something(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .w(px(280.))
            .child(
                MessageQueue::new("queue")
                    .message(QueuedMessage::new("0", LONG.repeat(20)))
                    .on_remove(|_, _, _| {}),
            )
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("remove").is_some());
        assert!(window.try_find("edit").is_none());
        assert!(window.try_find("send-now").is_none());
        let queue = window.find("queue").bounds();
        assert!(window.find("remove").bounds().right() <= queue.right());
        assert!(queue.size.height < px(100.), "long messages are cut off");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_suggestion_goes_into_the_prompt(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let mut state = None;
    let window = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        state = Some(prompt.clone());
        let view = cx.new(|_| {
            Harness(move |_: &mut Window, _: &mut App| {
                let edited = prompt.clone();
                div()
                    .child(
                        Suggestions::new("suggestions")
                            .suggestion("Explain this project")
                            // The same text twice is no reason to panic.
                            .suggestions(["Find a bug", "Find a bug"])
                            .on_select(move |text, window, cx| {
                                edited.update(cx, |prompt, cx| prompt.edit(text, window, cx));
                            }),
                    )
                    .child(PromptInput::new(&prompt))
                    .into_any_element()
            })
        });
        Root::new(view, window, cx)
    });
    let (window, state) = (window.into(), state.unwrap());
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("Group", "Suggestions"),
        ("Button", "Explain this project"),
        ("Button", "Find a bug"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }

    click(cx, window, ("suggestion", 1usize));
    cx.update_window(window, |_, window, cx| {
        let textarea = state.read(cx).textarea().read(cx);
        assert_eq!(textarea.value(), "Find a bug");
        assert!(gpui_kit::Focusable::focus_handle(textarea, cx).is_focused(window));
    })
    .unwrap();
}

#[gpui_kit::test]
fn suggestions_wrap_and_take_no_room_when_empty(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .w(px(280.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Suggestions::new("empty"))
            .child(
                Suggestions::new("full")
                    .suggestions(["Short", LONG])
                    .on_select(|_, _, _| {}),
            )
            .child(Suggestions::new("no-handler").suggestion("Nothing happens"))
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(280.), "{:?}", element.path());
        }
        assert_eq!(window.find("full").bounds().top(), px(0.));
        let full = window.within("full");
        let [short, long] = [0usize, 1].map(|index| full.find(("suggestion", index)).bounds());
        assert!(long.top() >= short.bottom(), "it goes on the next line");
        assert!(long.size.height > short.size.height, "a long prompt wraps");
        assert_ne!(full.find(("suggestion", 0usize)).disabled(), Some(true));
        let disabled = window.within("no-handler").find(("suggestion", 0usize));
        assert_eq!(disabled.disabled(), Some(true));
    })
    .unwrap();
}
