use gpui_kit::{
    Anchor, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        popover::Popover,
        progress::ProgressCircle,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    rems,
};

/// How much of the model's context window the conversation takes up.
///
/// It is small enough to be a child of a [`PromptInput`](crate::PromptInput).
/// The ring changes color at 65% and again at 85%. Without a limit, it only
/// shows the number of tokens.
///
/// Details, such as the cost, open above it on a click. They are text, so that
/// you decide which ones to show and in which units.
///
/// ```no_run
/// # use gpui_kit_ai::ContextUsage;
/// ContextUsage::new("context", 84_200, 200_000)
///     .detail("Input", "80.1k")
///     .detail("Output", "4.1k")
///     .detail("Cost", "$0.18");
/// ```
#[derive(IntoElement)]
pub struct ContextUsage {
    id: ElementId,
    used: u64,
    limit: u64,
    details: Vec<(SharedString, SharedString)>,
}

impl ContextUsage {
    /// Creates it from numbers of tokens. Use a `limit` of 0 if you do not know
    /// how large the context window is.
    pub fn new(id: impl Into<ElementId>, used: u64, limit: u64) -> Self {
        Self {
            id: id.into(),
            used,
            limit,
            details: Vec::new(),
        }
    }

    /// Adds a line to the details.
    pub fn detail(
        mut self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        self.details.push((label.into(), value.into()));
        self
    }

    /// Rounded down, so that 100% means that the window is full.
    fn percent(&self) -> Option<u128> {
        (u128::from(self.used) * 100).checked_div(self.limit.into())
    }

    fn tokens(&self) -> String {
        match (self.used, self.limit) {
            (1, 0) => "1 token".into(),
            (used, 0) => format!("{} tokens", short(used)),
            (used, limit) => format!("{} of {} tokens", short(used), short(limit)),
        }
    }

    fn color(&self, cx: &App) -> Hsla {
        match self.percent().unwrap_or(0) {
            0..65 => cx.theme().muted_foreground,
            65..85 => cx.theme().warning,
            _ => cx.theme().danger,
        }
    }
}

/// Shortens 84,210 to 84.2k.
fn short(tokens: u64) -> String {
    let (unit, suffix) = match tokens {
        0..1_000 => return tokens.to_string(),
        // From here on, thousands would round up to 1000k.
        1_000..999_950 => (1_000, "k"),
        _ => (1_000_000, "M"),
    };
    let tenths = (u128::from(tokens) * 10 + unit / 2) / unit;
    match (tenths / 10, tenths % 10) {
        (whole, 0) => format!("{whole}{suffix}"),
        (whole, tenth) => format!("{whole}.{tenth}{suffix}"),
    }
}

impl RenderOnce for ContextUsage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let tokens = self.tokens();
        let percent = self.percent().map(|percent| format!("{percent}%"));
        let label = SharedString::from(match &percent {
            Some(percent) => format!("Context: {percent}, {tokens}"),
            None => format!("Context: {tokens}"),
        });
        let usage = h_flex()
            .gap_1p5()
            // Buttons set their own text color, so it is needed here.
            .text_color(muted)
            .when_some(self.percent(), |this, percent| {
                this.child(
                    ProgressCircle::new("ring")
                        .accessibility_label("Context")
                        .value(percent.min(100) as f32)
                        .color(self.color(cx)),
                )
            })
            .child(percent.unwrap_or_else(|| tokens.clone()));

        let Self { id, details, .. } = self;
        if details.is_empty() {
            // Laid out like the button below.
            return h_flex()
                .id(id)
                .test_support()
                .role(Role::Label)
                .aria_value(label)
                .h_6()
                .px_1p5()
                .text_sm()
                .child(usage)
                .into_any_element();
        }
        Popover::new((id.clone(), "details"))
            // Prompts are usually written at the bottom of the window.
            .anchor(Anchor::BottomLeft)
            .trigger(
                Button::new(id)
                    .ghost()
                    .small()
                    .compact()
                    .accessibility_label(label)
                    .child(usage),
            )
            .content(move |_, _, _| {
                v_flex()
                    .min_w(rems(12.))
                    .max_w(rems(20.))
                    .gap_1()
                    .text_sm()
                    .child(
                        div()
                            .id("tokens")
                            .test_support()
                            .role(Role::Label)
                            .aria_value(tokens.clone())
                            .pb_1()
                            .font_medium()
                            .child(tokens.clone()),
                    )
                    .children(details.iter().enumerate().map(|(index, (label, value))| {
                        h_flex()
                            .id(("detail", index))
                            .test_support()
                            .role(Role::Label)
                            .aria_value(format!("{label}: {value}"))
                            .items_start()
                            .justify_between()
                            .gap_4()
                            .child(div().min_w_0().text_color(muted).child(label.clone()))
                            .child(div().min_w_0().child(value.clone()))
                    }))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_counts_are_short() {
        for (tokens, text) in [
            (0, "0"),
            (999, "999"),
            (1_000, "1k"),
            (84_210, "84.2k"),
            (84_250, "84.3k"),
            (200_000, "200k"),
            (999_949, "999.9k"),
            (999_950, "1M"),
            (1_048_576, "1M"),
            (1_250_000, "1.3M"),
        ] {
            assert_eq!(short(tokens), text);
        }
    }

    #[test]
    fn usage_reads_naturally() {
        let read = |used, limit| {
            let usage = ContextUsage::new("context", used, limit);
            (usage.percent(), usage.tokens())
        };
        assert_eq!(read(0, 200_000), (Some(0), "0 of 200k tokens".into()));
        assert_eq!(read(199_999, 200_000).0, Some(99), "it is not full yet");
        assert_eq!(
            read(250_000, 200_000),
            (Some(125), "250k of 200k tokens".into())
        );
        assert_eq!(read(84_200, 0), (None, "84.2k tokens".into()));
        assert_eq!(read(1, 0), (None, "1 token".into()));
        assert_eq!(read(u64::MAX, u64::MAX).0, Some(100));
    }
}
