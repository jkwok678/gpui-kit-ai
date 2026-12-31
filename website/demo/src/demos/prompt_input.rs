use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window,
    component::{ActiveTheme as _, h_flex, v_flex},
    div,
};
use gpui_kit_ai::{PromptInput, PromptInputEvent, PromptInputState};

struct PromptInputDemo {
    prompt: Entity<PromptInputState>,
    last_prompt: Option<SharedString>,
    status: SharedString,
    _subscription: Subscription,
}

impl PromptInputDemo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // snippet:start
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        let _subscription = cx.subscribe(&prompt, |this, prompt, event, cx| {
            let running = match event {
                PromptInputEvent::Submit(text) => {
                    this.last_prompt = Some(text.clone());
                    this.status = "Working — click Stop to cancel".into();
                    true
                }
                PromptInputEvent::Stop => {
                    this.status = "Stopped".into();
                    false
                }
                _ => return,
            };
            prompt.update(cx, |prompt, cx| prompt.set_running(running, cx));
            cx.notify();
        });
        // snippet:end

        Self {
            prompt,
            last_prompt: None,
            status: "Enter sends · Shift+Enter adds a newline".into(),
            _subscription,
        }
    }
}

impl Render for PromptInputDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let last = self.last_prompt.clone();

        div()
            .id("prompt-input-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(PromptInput::new(&self.prompt).child("Demo model"))
                    .child(
                        h_flex()
                            .justify_between()
                            .gap_2()
                            .text_xs()
                            .text_color(muted)
                            .child(self.status.clone()),
                    )
                    .children(last.map(|text| {
                        v_flex()
                            .gap_1()
                            .p_3()
                            .rounded(cx.theme().radius_lg)
                            .border_1()
                            .border_color(cx.theme().border)
                            .child(div().text_xs().text_color(muted).child("Last submitted"))
                            .child(div().text_sm().child(text))
                    })),
            )
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| PromptInputDemo::new(window, cx)).into()
}
