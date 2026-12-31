use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{ActiveTheme as _, v_flex},
    div,
};
use gpui_kit_ai::{Source, Sources};

struct SourcesDemo {
    open: bool,
}

impl Render for SourcesDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let sources = Sources::new("sources")
            .sources([
                Source::new("https://gpui.rs", "GPUI").detail("gpui.rs"),
                Source::new("https://gpui-kit.com", "GPUI Kit").detail("gpui-kit.com"),
                Source::new("https://docs.rs/gpui-kit", "gpui_kit - Rust").detail("docs.rs"),
            ])
            .open(self.open)
            .on_toggle(cx.listener(|this, open, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .on_select(|url: &SharedString, _, cx| {
                // Other schemes could open any app.
                if url.starts_with("https://") {
                    cx.open_url(url);
                }
            });
        // snippet:end

        div()
            .id("sources-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(div().text_sm().child(
                        "GPUI is a UI framework for Rust [1]. GPUI Kit adds components such as \
                         buttons and text areas [2], and its features decide which are built [3].",
                    ))
                    .child(sources),
            )
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| SourcesDemo { open: true }).into()
}
