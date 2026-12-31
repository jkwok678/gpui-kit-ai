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
