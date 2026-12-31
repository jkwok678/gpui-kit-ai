use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    component::{
        Icon, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        collapsible::Collapsible,
        h_flex, v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

use crate::announcement::Announcement;

pub(crate) type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A header that shows and hides what is below it.
///
/// The header is only a button when there is something to show or hide and
/// someone listening, so that nobody tabs to a button that does nothing.
#[derive(IntoElement)]
pub(crate) struct Disclosure {
    pub id: ElementId,
    /// What assistive technology reads for the header.
    pub label: SharedString,
    /// What assistive technology reads out when this changes.
    pub announcement: SharedString,
    /// Has to shrink when there is not enough room.
    pub header: AnyElement,
    /// Buttons at the end of the header's row.
    pub actions: Option<AnyElement>,
    pub open: bool,
    pub on_toggle: Option<ToggleHandler>,
    pub content: Vec<AnyElement>,
}

impl RenderOnce for Disclosure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            announcement,
            header,
            actions,
            open,
            on_toggle,
            content,
        } = self;
        let has_content = !content.is_empty();
        let on_toggle = on_toggle.filter(|_| has_content);
        let chevron = if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let header = h_flex()
            .min_w_0()
            .gap_1()
            // The slot stays when there is no chevron, so that titles line up.
            .child(
                h_flex()
                    .size_4()
                    .flex_shrink_0()
                    .justify_center()
                    .when(on_toggle.is_some(), |this| {
                        this.child(Icon::new(chevron).small())
                    }),
            )
            .child(header);
        let header = match on_toggle {
            Some(on_toggle) => Button::new(id.clone())
                .ghost()
                .small()
                .max_w_full()
                .accessibility_label(label)
                .aria_expanded(open)
                .child(header)
                .on_click(move |_, window, cx| on_toggle(&!open, window, cx))
                .into_any_element(),
            // Laid out like the button above.
            None => h_flex()
                .id(id.clone())
                .test_support()
                .role(Role::Label)
                .aria_value(label)
                .h_6()
                .max_w_full()
                .px_2()
                .text_sm()
                .child(header)
                .into_any_element(),
        };

        Collapsible::new()
            .w_full()
            .motion_id((id.clone(), "content"))
            .open(open && has_content)
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .child(div().flex().flex_1().min_w_0().child(header))
                    .children(actions.map(|actions| div().flex_shrink_0().child(actions))),
            )
            .child(Announcement {
                id: (id, "announcement").into(),
                text: announcement,
            })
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
