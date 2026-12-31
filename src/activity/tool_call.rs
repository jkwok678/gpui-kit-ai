use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window,
    component::{ActiveTheme as _, h_flex},
    div,
};

use crate::{
    Status,
    disclosure::{Disclosure, ToggleHandler},
};

/// One tool call: what it does, how far it has got, and its details.
///
/// Add the arguments and results as children, for example as a `TextView`,
/// a `Diff` or plain text. Without children there is nothing to open. A title
/// that does not fit is cut off, but the status always shows.
#[derive(IntoElement)]
pub struct ToolCall {
    id: ElementId,
    pub(crate) title: SharedString,
    pub(crate) status: Status,
    open: bool,
    on_toggle: Option<ToggleHandler>,
    children: Vec<AnyElement>,
}

impl ToolCall {
    /// Creates a closed, pending tool call.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            status: Status::default(),
            open: false,
            on_toggle: None,
            children: Vec::new(),
        }
    }

    /// Sets how far it has got.
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// Sets whether the details are visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs when the user asks to open (`true`) or close it.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for ToolCall {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToolCall {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = self.status.label();
        Disclosure {
            id: self.id,
            label: format!("{}, {status}", self.title).into(),
            announcement: self.status.outcome(&self.title),
            header: header(self.title, self.status, status.into(), cx),
            actions: None,
            open: self.open,
            on_toggle: self.on_toggle,
            content: self.children,
        }
    }
}

/// A title that is cut off when it does not fit, and a status that never is.
pub(crate) fn header(
    title: SharedString,
    status: Status,
    status_text: SharedString,
    cx: &App,
) -> AnyElement {
    h_flex()
        .min_w_0()
        .gap_2()
        .child(div().min_w_0().truncate().child(title))
        .child(div().flex_shrink_0().child(status.icon(cx)))
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(status_text),
        )
        .into_any_element()
}
