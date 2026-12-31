use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    component::{
        Sizable as _,
        button::{Button, ButtonVariants as _},
        marker::{Marker, MarkerVariant},
    },
    div,
};

use crate::announcement::Announcement;

type RestoreHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A point in the conversation that the user can go back to.
///
/// Put it between two messages, usually before each prompt that leads to
/// changes. It only marks the point: your app saves what is needed to go back,
/// such as a Git commit, and restores it.
///
/// ```no_run
/// # use gpui_kit_ai::Checkpoint;
/// Checkpoint::new("checkpoint-2", "Before the tests changed")
///     .detail("3 files")
///     .on_restore(|_, _, _| println!("restore"));
/// ```
#[derive(IntoElement)]
pub struct Checkpoint {
    id: ElementId,
    label: SharedString,
    detail: Option<SharedString>,
    restored: bool,
    on_restore: Option<RestoreHandler>,
}

impl Checkpoint {
    /// Creates a checkpoint. `label` names the point, for example by the time or
    /// by what comes after it.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            restored: false,
            on_restore: None,
        }
    }

    /// Adds what going back would undo, for example `3 files`.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Sets whether the user has gone back to this point. It then says so
    /// instead of showing the button.
    pub fn restored(mut self, restored: bool) -> Self {
        self.restored = restored;
        self
    }

    /// Runs when the user wants to go back to this point. There is no question
    /// first, so make sure that the user can change their mind. Without it,
    /// there is no button, which suits the time while the agent is working.
    pub fn on_restore(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_restore = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkpoint {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            detail,
            restored,
            on_restore,
        } = self;
        let mut name = label.to_string();
        if let Some(detail) = &detail {
            name.push_str(&format!(", {detail}"));
        }
        if restored {
            name.push_str(", Restored");
        }
        let action = if restored {
            Some(div().child("Restored").into_any_element())
        } else {
            on_restore.map(|on_restore| {
                Button::new("restore")
                    .ghost()
                    .small()
                    .label("Restore")
                    .accessibility_label(format!("Restore {label}"))
                    .on_click(move |event, window, cx| on_restore(event, window, cx))
                    .into_any_element()
            })
        };
        let announcement = Announcement {
            id: "announcement".into(),
            text: if restored {
                format!("Restored {label}").into()
            } else {
                "".into()
            },
        };
        let marker = Marker::new()
            .with_variant(MarkerVariant::Separator)
            // As high as the button, so that nothing moves when it goes away.
            .min_h_6()
            .child(
                div()
                    .id("label")
                    .test_support()
                    .role(Role::Label)
                    .aria_value(name)
                    .min_w_0()
                    .truncate()
                    .child(label),
            )
            .children(detail.map(|detail| div().flex_shrink_0().text_xs().child(detail)))
            .children(action.map(|action| div().flex_shrink_0().child(action)));
        div()
            .id(id)
            .test_support()
            .w_full()
            .child(marker)
            .child(announcement)
    }
}
