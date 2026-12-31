use gpui_kit::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
    component::{ActiveTheme as _, h_flex, v_flex},
    div,
};
use gpui_kit_ai::ContextUsage;

struct ContextUsageDemo;

impl Render for ContextUsageDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let usages = h_flex()
            .flex_wrap()
            .gap_4()
            .child(
                ContextUsage::new("some", 84_200, 200_000)
                    .detail("Input", "80.1k")
                    .detail("Output", "4.1k")
                    .detail("Cost", "$0.18"),
            )
            .child(ContextUsage::new("much", 146_000, 200_000).detail("Cost", "$0.41"))
            .child(ContextUsage::new("almost-full", 188_000, 200_000).detail("Cost", "$0.63"))
            .child(ContextUsage::new("no-limit", 12_400, 0));
        // snippet:end

        // The details open upwards, so this leaves room above.
        v_flex()
            .size_full()
            .justify_between()
            .bg(cx.theme().background)
            .p_5()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Click a percentage to see its details."),
            )
            .child(usages)
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ContextUsageDemo).into()
}
