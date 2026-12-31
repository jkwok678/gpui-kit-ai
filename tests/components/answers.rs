use super::*;

fn sources(id: &'static str) -> Sources {
    Sources::new(id).sources([
        Source::new("https://gpui.rs", "GPUI").detail("gpui.rs"),
        Source::new("src/main.rs", "main.rs"),
        // The same source twice is no reason to panic.
        Source::new("src/main.rs", "main.rs"),
    ])
}

#[gpui_kit::test]
fn sources_report_what_the_user_wants_to_see(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let selected = log();
    let (shown, sink) = (open.clone(), selected.clone());
    let window = show(cx, move |_, _| {
        let (toggle, sink) = (shown.clone(), sink.clone());
        div()
            .child(
                sources("sources")
                    .open(shown.get())
                    .on_toggle(move |open, window, _| {
                        toggle.set(*open);
                        window.refresh();
                    })
                    .on_select(move |id, _, _| sink.borrow_mut().push(id.clone())),
            )
            .child(Sources::new("closed").source(Source::new("hidden", "Hidden")))
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    for (role, text) in [
        ("Button", "3 sources"),
        ("List", "3 sources"),
        ("ListItem", "GPUI, gpui.rs"),
        ("Button", "GPUI, gpui.rs"),
        ("Button", "main.rs"),
        ("Label", "1 source"),
    ] {
        let node = (role.to_owned(), text.to_owned());
        assert!(nodes.contains(&node), "{node:?} is not in {nodes:?}");
    }
    assert!(!nodes.iter().any(|(_, text)| text == "Hidden"));

    for index in [0usize, 2] {
        cx.update_window(window, |_, window, cx| {
            window.within(("source", index)).click("select", cx);
        })
        .unwrap();
        draw(cx, window);
    }
    assert_eq!(*selected.borrow(), ["https://gpui.rs", "src/main.rs"]);

    click(cx, window, "sources");
    assert!(!open.get());
    click(cx, window, "sources");
    assert!(open.get());
    assert!(announced(cx, window).is_empty());
}

#[gpui_kit::test]
fn sources_fit_in_a_narrow_column(cx: &mut TestAppContext) {
    let window = show(cx, |_, _| {
        div()
            .w(px(240.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Sources::new("empty"))
            .child(
                Sources::new("long")
                    .source(Source::new("long", LONG).detail(LONG))
                    .open(true)
                    .on_toggle(|_, _, _| {})
                    .on_select(|_, _, _| {}),
            )
            // Without handlers it is plain text.
            .child(sources("plain").open(true))
            .into_any_element()
    });
    activate_accessibility(cx, window);
    let nodes = accessible(cx, window);
    let buttons = nodes.iter().filter(|(role, _)| role == "Button");
    assert_eq!(buttons.count(), 2, "{nodes:?}");
    assert!(nodes.contains(&("ListItem".to_owned(), "main.rs".to_owned())));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("long").bounds().top(), px(0.));
        for element in window.elements() {
            let bounds = element.bounds();
            assert!(bounds.right() <= px(240.), "{:?}", element.path());
        }
        let row = window.find("select").bounds();
        assert!(row.size.height < px(30.), "the row does not wrap");
    })
    .unwrap();
}
