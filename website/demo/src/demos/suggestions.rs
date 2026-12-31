use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window,
    component::{ActiveTheme as _, v_flex},
    div,
};
use gpui_kit_ai::{PromptInput, PromptInputEvent, PromptInputState, Suggestions};

const FIRST: [&str; 4] = [
    "Explain how this project is organized",
    "Find and fix a bug",
    "Write tests for the code that has none",
    "Update the dependencies",
];
const NEXT: [&str; 3] = ["Run the tests", "Explain the changes", "Commit this"];

struct SuggestionsDemo {
    prompt: Entity<PromptInputState>,
    last_prompt: Option<SharedString>,
    _subscription: Subscription,
}

impl SuggestionsDemo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        let _subscription = cx.subscribe(&prompt, |this, _, event, cx| {
            if let PromptInputEvent::Submit(text) = event {
                this.last_prompt = Some(text.clone());
                cx.notify();
            }
        });
        Self {
            prompt,
            last_prompt: None,
            _subscription,
        }
    }
}

impl Render for SuggestionsDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let texts = match self.last_prompt {
            None => FIRST.as_slice(),
            Some(_) => NEXT.as_slice(),
        };
        let suggestions = Suggestions::new("suggestions")
            .suggestions(texts.iter().copied())
            .on_select(cx.listener(|this, text: &SharedString, window, cx| {
                // The user can still change it before they send it.
                this.prompt
                    .update(cx, |prompt, cx| prompt.edit(text, window, cx));
            }));
        // snippet:end

        let status = match &self.last_prompt {
            Some(text) => format!("Done: {text}"),
            None => "What should we work on?".into(),
        };
        div()
            .id("suggestions-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(div().text_sm().child(status))
                    .child(suggestions)
                    .child(PromptInput::new(&self.prompt)),
            )
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SuggestionsDemo::new(window, cx)).into()
}
