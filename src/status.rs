use gpui_kit::{
    App, Hsla, IntoElement, SharedString, Styled as _,
    component::{ActiveTheme as _, Icon, IconName, Sizable as _, spinner::Spinner},
    prelude::FluentBuilder as _,
};

/// How far a piece of agent work has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// Not started.
    #[default]
    Pending,
    /// In progress.
    Running,
    /// Finished successfully.
    Completed,
    /// Finished with an error.
    Failed,
    /// Stopped before it finished.
    Cancelled,
}

impl Status {
    /// The status in words, for people who cannot rely on the icon.
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    /// What to announce once `subject` has finished, or nothing before that.
    pub(crate) fn outcome(self, subject: &str) -> SharedString {
        match self {
            Self::Pending | Self::Running => "".into(),
            Self::Completed | Self::Failed | Self::Cancelled => {
                format!("{subject}, {}", self.label()).into()
            }
        }
    }

    pub(crate) fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Completed => cx.theme().success,
            Self::Failed => cx.theme().danger,
            _ => cx.theme().muted_foreground,
        }
    }

    pub(crate) fn icon(self, cx: &App) -> impl IntoElement + use<> {
        let color = self.color(cx);
        let icon = match self {
            Self::Running => return Spinner::new().small().color(color).into_any_element(),
            Self::Pending => IconName::Ellipsis,
            Self::Completed => IconName::CircleCheck,
            Self::Failed => IconName::CircleX,
            Self::Cancelled => IconName::Ban,
        };
        Icon::new(icon)
            .small()
            .map(|icon| icon.text_color(color))
            .into_any_element()
    }
}
