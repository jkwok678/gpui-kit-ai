use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    component::{ActiveTheme as _, v_flex},
    div,
    prelude::FluentBuilder as _,
};
use gpui_kit_ai::Checkpoint;

/// The checkpoint before each prompt, what going back undoes, the prompt, and
/// the answer.
const TURNS: [(&str, &str, &str, &str); 3] = [
    (
        "Start",
        "5 files",
        "Add a greeting",
        "I added src/greeting.rs and call it from main.",
    ),
    (
        "After the greeting",
        "3 files",
        "Now test it",
        "I added two tests, and both pass.",
    ),
    (
        "After the tests",
        "1 file",
        "Rename greet to hello",
        "Done, and the tests still pass.",
    ),
];

#[derive(Default)]
struct CheckpointDemo {
    /// The turn the user went back to.
    restored: Option<usize>,
}

impl Render for CheckpointDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let turns = TURNS.iter().enumerate();
        let turns = turns.map(|(index, &(label, detail, prompt, answer))| {
            // snippet:start
            let checkpoint = Checkpoint::new(("checkpoint", index), label)
                .detail(detail)
                .restored(self.restored == Some(index))
                .on_restore(cx.listener(move |this, _, _, cx| {
                    this.restored = Some(index);
                    cx.notify();
                }));
            // What comes after it stays until the user writes the next prompt,
            // so that they can change their mind.
            let undone = self.restored.is_some_and(|restored| restored <= index);
            // snippet:end

            v_flex().gap_2().child(checkpoint).child(
                v_flex()
                    .gap_1()
                    .text_sm()
                    .when(undone, |this| this.opacity(0.4))
                    .child(prompt)
                    .child(div().text_color(muted).child(answer)),
            )
        });

        div()
            .id("checkpoint-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(v_flex().w_full().gap_3().children(turns))
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| CheckpointDemo::default()).into()
}
