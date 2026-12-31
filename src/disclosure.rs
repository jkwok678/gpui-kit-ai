use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window,
    component::{
        Icon, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        collapsible::Collapsible,
        h_flex, v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

pub(crate) type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A header that shows and hides what is below it.
#[derive(IntoElement)]
pub(crate) struct Disclosure {
    pub id: ElementId,
    /// What assistive technology announces for the header.
    pub label: SharedString,
    pub header: AnyElement,
    pub open: bool,
    pub on_toggle: Option<ToggleHandler>,
    pub content: Vec<AnyElement>,
}

impl RenderOnce for Disclosure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            header,
            open,
            on_toggle,
            content,
        } = self;
        let has_content = !content.is_empty();
        let chevron = if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let header = h_flex()
            .gap_1()
            // The slot stays when there is no chevron, so that titles line up.
            .child(
                h_flex()
                    .size_4()
                    .justify_center()
                    .when(has_content, |this| this.child(Icon::new(chevron).small())),
            )
            .child(header);
        let header = Button::new(id.clone())
            .ghost()
            .small()
            .accessibility_label(label)
            .when(has_content, |this| this.aria_expanded(open))
            .child(header)
            .when_some(on_toggle.filter(|_| has_content), |this, on_toggle| {
                this.on_click(move |_, window, cx| on_toggle(&!open, window, cx))
            });

        Collapsible::new()
            .w_full()
            .motion_id((id, "content"))
            .open(open && has_content)
            .child(div().flex().child(header))
            .content(
                v_flex()
                    .w_full()
                    .text_sm()
                    .pl_8()
                    .pt_1()
                    .gap_2()
                    .children(content),
            )
    }
}
