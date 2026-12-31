use super::*;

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
