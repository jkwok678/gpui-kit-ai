use std::time::Duration;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, v_flex},
    div,
};
use gpui_kit_ai::Reasoning;

struct ReasoningDemo {
    live_streaming: bool,
    live_open: bool,
    thought_open: bool,
}

impl ReasoningDemo {
    fn new() -> Self {
        Self {
            live_streaming: true,
            live_open: false,
            thought_open: true,
        }
    }
}

impl Render for ReasoningDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let live_streaming = self.live_streaming;
        let live_open = self.live_open;
        let thought_open = self.thought_open;
        let toggle_label = if live_streaming {
            "Finish thinking"
        } else {
            "Stream again"
        };

        let controls = h_flex()
            .justify_between()
            .items_center()
            .pb_1()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("Streaming & collapsible reasoning"),
            )
            .child(
                Button::new("toggle-stream")
                    .outline()
                    .small()
                    .label(toggle_label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.live_streaming = !this.live_streaming;
                        if this.live_streaming {
                            this.live_open = false;
                        }
                        cx.notify();
                    })),
            );

        // snippet:start
        let live = Reasoning::new("thinking")
            .streaming(live_streaming)
            .duration(Duration::from_secs(2))
            .open(live_open)
            .on_toggle(cx.listener(|this, open, _, cx| {
                this.live_open = *open;
                cx.notify();
            }))
            .child("Checking imports and verifying whether existing tests cover this path.");

        let completed = Reasoning::new("thought")
            .duration(Duration::from_secs(4))
            .open(thought_open)
            .on_toggle(cx.listener(|this, open, _, cx| {
                this.thought_open = *open;
                cx.notify();
            }))
            .child("The file is empty, so I only need to add a `main` function and print the greeting.");
        // snippet:end

        div()
            .id("reasoning-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(controls)
                    .child(live)
                    .child(completed),
            )
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ReasoningDemo::new()).into()
}
