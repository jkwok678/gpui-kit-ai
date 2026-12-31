use std::{rc::Rc, time::Duration};

use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window,
    component::{ActiveTheme as _, shimmer::ShimmerText},
    div,
};

use crate::disclosure::{Disclosure, ToggleHandler};

/// The model's thinking, under a header that says how long it took.
///
/// ```no_run
/// # use std::time::Duration;
/// # use gpui_kit_ai::Reasoning;
/// # use gpui_kit::ParentElement as _;
/// Reasoning::new("reasoning")
///     .duration(Duration::from_secs(4))
///     .open(false)
///     .child("The file is empty, so…");
/// ```
#[derive(IntoElement)]
pub struct Reasoning {
    id: ElementId,
    streaming: bool,
    duration: Option<Duration>,
    open: bool,
    on_toggle: Option<ToggleHandler>,
    children: Vec<AnyElement>,
}

impl Reasoning {
    /// Creates a closed, finished block.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            streaming: false,
            duration: None,
            open: false,
            on_toggle: None,
            children: Vec::new(),
        }
    }

    /// Sets whether the model is still thinking.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Sets how long the model thought, shown once it is done.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Sets whether the thinking is visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs when the user asks to open (`true`) or close it.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    fn label(&self) -> SharedString {
        if self.streaming {
            return "Thinking…".into();
        }
        match self.duration.map(|d| d.as_secs()) {
            None => "Thought".into(),
            Some(0) => "Thought for less than a second".into(),
            Some(1) => "Thought for 1 second".into(),
            Some(seconds) if seconds < 60 => format!("Thought for {seconds} seconds").into(),
            Some(seconds) => format!("Thought for {}m {}s", seconds / 60, seconds % 60).into(),
        }
    }
}

impl ParentElement for Reasoning {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Reasoning {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = self.label();
        let header = if self.streaming {
            ShimmerText::new(label.clone()).into_any_element()
        } else {
            label.clone().into_any_element()
        };
        // The start is not worth interrupting for, only the end.
        let announcement = if self.streaming {
            "".into()
        } else {
            label.clone()
        };
        let muted = cx.theme().muted_foreground;
        // Buttons set their own text color, so the header needs it as well.
        let header = div()
            .min_w_0()
            .truncate()
            .text_color(muted)
            .child(header)
            .into_any_element();
        div().w_full().text_color(muted).child(Disclosure {
            id: self.id,
            label,
            announcement,
            header,
            actions: None,
            open: self.open,
            on_toggle: self.on_toggle,
            content: self.children,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_reads_naturally() {
        let label = |seconds| {
            Reasoning::new("r")
                .duration(Duration::from_secs(seconds))
                .label()
        };
        assert_eq!(label(0), "Thought for less than a second");
        assert_eq!(label(1), "Thought for 1 second");
        assert_eq!(label(59), "Thought for 59 seconds");
        assert_eq!(label(125), "Thought for 2m 5s");
        assert_eq!(Reasoning::new("r").label(), "Thought");
        assert_eq!(Reasoning::new("r").streaming(true).label(), "Thinking…");
    }
}
