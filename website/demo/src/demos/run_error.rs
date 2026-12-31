use std::time::Duration;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Task, Window,
    component::{
        ActiveTheme as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};
use gpui_kit_ai::RunError;

#[derive(Default)]
struct RunErrorDemo {
    /// The ID of the error whose run is tried again, and the pretended run.
    retry: Option<(&'static str, Task<()>)>,
    asked_for_settings: bool,
}

impl RunErrorDemo {
    /// Pretends to try again, and always fails.
    fn retry(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let run = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |this, cx| {
                this.retry = None;
                cx.notify();
            });
        });
        self.retry = Some((id, run));
        cx.notify();
    }

    fn is_retrying(&self, id: &str) -> bool {
        self.retry.as_ref().is_some_and(|(other, _)| *other == id)
    }
}

impl Render for RunErrorDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let overloaded = RunError::new("overloaded", "The model is overloaded")
            .detail("529 overloaded_error: Overloaded (request req_demo)")
            .when(self.is_retrying("overloaded"), |this| {
                this.retrying("Retrying…")
            })
            .on_retry(cx.listener(|this, _, _, cx| this.retry("overloaded", cx)));

        let settings = Button::new("settings")
            .ghost()
            .small()
            .label("Open settings")
            .on_click(cx.listener(|this, _, _, cx| {
                this.asked_for_settings = true;
                cx.notify();
            }));
        let signed_out = RunError::new("signed-out", "Your API key was not accepted")
            .when(self.is_retrying("signed-out"), |this| {
                this.retrying("Retrying…")
            })
            .on_retry(cx.listener(|this, _, _, cx| this.retry("signed-out", cx)))
            .child(settings);

        let automatic = RunError::new("automatic", "The connection was lost")
            .retrying("Retrying, attempt 2 of 5");
        // snippet:end

        div()
            .id("run-error-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(overloaded)
                    .child(signed_out)
                    .child(automatic)
                    .when(self.asked_for_settings, |this| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Your app would open its settings now."),
                        )
                    }),
            )
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| RunErrorDemo::default()).into()
}
