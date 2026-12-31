use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex, v_flex,
    },
    div, rems,
};

use crate::disclosure::{Disclosure, ToggleHandler};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// What an answer is based on, such as web pages or files, under a header that
/// says how many there are.
///
/// Put it below the answer. The sources are numbered in the order you add them,
/// so that the answer can refer to them as `[1]`. Without sources, it takes up
/// no room.
///
/// ```no_run
/// # use gpui_kit_ai::{Source, Sources};
/// Sources::new("sources")
///     .source(Source::new("https://gpui.rs", "GPUI").detail("gpui.rs"))
///     .source(Source::new("src/main.rs", "main.rs").detail("src"))
///     .open(true)
///     .on_select(|id, _, _| println!("show {id}"));
/// ```
#[derive(IntoElement)]
pub struct Sources {
    id: ElementId,
    sources: Vec<Source>,
    open: bool,
    on_toggle: Option<ToggleHandler>,
    on_select: Option<SelectHandler>,
}

/// One of the [`Sources`] of an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    id: SharedString,
    title: SharedString,
    detail: Option<SharedString>,
}

impl Source {
    /// Creates a source. `id` is what [`Sources::on_select`] receives, for
    /// example a URL or a path. It is not shown.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
        }
    }

    /// Adds where it is from, for example the domain of a web page, so that the
    /// user knows what they are about to open.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

impl Sources {
    /// Creates a closed list without sources.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            sources: Vec::new(),
            open: false,
            on_toggle: None,
            on_select: None,
        }
    }

    /// Adds a source.
    pub fn source(mut self, source: Source) -> Self {
        self.sources.push(source);
        self
    }

    /// Adds several sources.
    pub fn sources(mut self, sources: impl IntoIterator<Item = Source>) -> Self {
        self.sources.extend(sources);
        self
    }

    /// Sets whether the sources are visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs when the user asks to open (`true`) or close the list.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Runs with the id of a source the user wants to see. Check it before you
    /// open it, as it may come from the model or a web page. Without a handler,
    /// the sources are plain text.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Sources {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            sources,
            open,
            on_toggle,
            on_select,
        } = self;
        let count = sources.len();
        if count == 0 {
            // Out of the layout, so that a column with a gap has no extra gap.
            return div().absolute().size_0();
        }

        let muted = cx.theme().muted_foreground;
        let title = SharedString::from(match count {
            1 => "1 source".to_owned(),
            _ => format!("{count} sources"),
        });
        // Digits differ in width, and this way the titles still line up.
        let number_width = rems(0.625 * count.to_string().len() as f32);
        let rows = sources.into_iter().enumerate().map(|(index, source)| {
            let Source { id, title, detail } = source;
            let label = match &detail {
                Some(detail) => format!("{title}, {detail}").into(),
                None => title.clone(),
            };
            let text = h_flex()
                .min_w_0()
                .gap_2()
                .child(
                    div()
                        .flex_shrink_0()
                        .min_w(number_width)
                        .text_color(muted)
                        .child(format!("{}", index + 1)),
                )
                .child(div().min_w_0().truncate().child(title))
                .children(detail.map(|detail| {
                    div()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(muted)
                        .child(detail)
                }));
            let row = match on_select.clone() {
                Some(on_select) => Button::new("select")
                    .ghost()
                    .small()
                    .max_w_full()
                    .accessibility_label(label.clone())
                    .child(text)
                    .on_click(move |_, window, cx| on_select(&id, window, cx))
                    .into_any_element(),
                // Laid out like the button above.
                None => h_flex()
                    .h_6()
                    .max_w_full()
                    .px_2()
                    .child(text)
                    .into_any_element(),
            };
            div()
                // An answer can have the same source twice.
                .id(("source", index))
                .test_support()
                .role(Role::ListItem)
                .aria_label(label)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(count)
                .flex()
                .w_full()
                .min_w_0()
                .child(row)
        });
        let list = v_flex()
            .id((id.clone(), "list"))
            .test_support()
            .role(Role::List)
            .aria_label(title.clone())
            .w_full()
            // Lines the numbers up with the header, despite the padding.
            .ml_neg_3()
            .children(rows);
        div().w_full().child(Disclosure {
            id,
            label: title.clone(),
            // They arrive with the answer, which matters more.
            announcement: "".into(),
            // Buttons set their own text color, so the header needs its own.
            header: div()
                .min_w_0()
                .truncate()
                .text_color(muted)
                .child(title)
                .into_any_element(),
            actions: None,
            open,
            on_toggle,
            content: vec![list.into_any_element()],
        })
    }
}
