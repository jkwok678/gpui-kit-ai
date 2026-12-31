use gpui_kit::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled as _, Window,
    component::live_region::LiveRegion,
};

/// Has assistive technology read out `text` when it changes. Draws nothing.
///
/// Text that is there from the start stays silent, so that opening an old
/// conversation does not read all of it out.
#[derive(IntoElement)]
pub(crate) struct Announcement {
    pub id: ElementId,
    pub text: SharedString,
}

impl RenderOnce for Announcement {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, text } = self;
        let first = window.use_keyed_state(id.clone(), cx, |_, _| Some(text.clone()));
        let unchanged = first.update(cx, |first, _| {
            if first.as_ref() != Some(&text) {
                *first = None;
            }
            first.is_some()
        });
        let text = if unchanged { "".into() } else { text };
        LiveRegion::new(id, text)
            .absolute()
            .size_0()
            .overflow_hidden()
    }
}
