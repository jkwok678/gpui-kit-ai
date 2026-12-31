use super::*;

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

#[gpui_kit::test]
fn a_run_error_can_be_retried(cx: &mut TestAppContext) {
    let retrying = Rc::new(Cell::new(false));
    let shown = retrying.clone();
    let window = show(cx, move |_, _| {
        let error = RunError::new("error", "The model is overloaded").detail("Error 529");
        let retry = shown.clone();
        let error = error.on_retry(move |_, window, _| {
            retry.set(true);
            window.refresh();
        });
        if shown.get() {
            error.retrying("Retrying…").into_any_element()
        } else {
            error.into_any_element()
        }
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("Group", "The model is overloaded"),
        ("Label", "Error 529"),
        ("Button", "Try again"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }
    assert_eq!(announced(cx, window), ["The model is overloaded"]);

    click(cx, window, "retry");
    assert!(retrying.get());
    assert_eq!(announced(cx, window), ["Retrying…"]);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("retry").is_none(), "one retry is enough");
    })
    .unwrap();

    retrying.set(false);
    let failed_again = announced(cx, window);
    assert_eq!(failed_again, ["The model is overloaded"]);
}

#[gpui_kit::test]
fn an_old_run_error_is_quiet(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        RunError::new("error", "The connection was lost").into_any_element()
    });
    activate_accessibility(cx, window);
    assert!(announced(cx, window).is_empty());
    let nodes = accessible(cx, window);
    assert!(!nodes.iter().any(|(role, _)| role == "Button"));
    let title = ("Label".to_owned(), "The connection was lost".to_owned());
    assert!(nodes.contains(&title));
}

#[gpui_kit::test]
fn a_long_run_error_is_cut_off_but_copied_whole(cx: &mut TestAppContext) {
    let detail = LONG.repeat(20);
    let shown = detail.clone();
    let window = show(cx, move |_, _| {
        div()
            .w(px(280.))
            .child(
                RunError::new("error", LONG)
                    .detail(shown.clone())
                    .on_retry(|_, _, _| {})
                    .child(div().child("Open settings")),
            )
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(280.), "{:?}", element.path());
        }
        let height = window.find("detail").bounds().size.height;
        assert!(height < px(100.), "{height:?}");
    })
    .unwrap();
    click(cx, window, "copy");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied, Some(detail));
}

#[gpui_kit::test]
fn a_checkpoint_can_be_restored(cx: &mut TestAppContext) {
    let restored = Rc::new(Cell::new(false));
    let shown = restored.clone();
    let window = show(cx, move |_, _| {
        let restore = shown.clone();
        Checkpoint::new("checkpoint", "Before the tests")
            .detail("3 files")
            .restored(shown.get())
            .on_restore(move |_, window, _| {
                restore.set(true);
                window.refresh();
            })
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("Label", "Before the tests, 3 files"),
        ("Button", "Restore Before the tests"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }
    let height = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            window.find("checkpoint").bounds().size.height
        })
        .unwrap()
    };
    let before = height(cx);

    click(cx, window, "restore");
    assert!(restored.get());
    let nodes = accessible(cx, window);
    let label = "Before the tests, 3 files, Restored".to_owned();
    assert!(nodes.contains(&("Label".to_owned(), label)));
    assert!(!nodes.iter().any(|(role, _)| role == "Button"));
    assert_eq!(announced(cx, window), ["Restored Before the tests"]);
    assert_eq!(height(cx), before, "nothing moves");
}

#[gpui_kit::test]
fn a_long_checkpoint_keeps_its_button(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .w(px(280.))
            .child(
                Checkpoint::new("checkpoint", LONG)
                    .detail("3 files")
                    .on_restore(|_, _, _| {}),
            )
            .child(Checkpoint::new("plain", "No way back"))
            .into_any_element()
    });
    cx.update_window(window, |_, window, _| {
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(280.), "{:?}", element.path());
        }
        assert!(window.find("restore").bounds().size.width > px(30.));
        let height = window.find("checkpoint").bounds().size.height;
        assert!(height < px(30.), "it stays on one line");
        assert!(window.within("plain").try_find("restore").is_none());
    })
    .unwrap();
}
