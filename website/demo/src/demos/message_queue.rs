use std::time::Duration;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Task, Window,
    component::{ActiveTheme as _, v_flex},
    div,
};
use gpui_kit_ai::{MessageQueue, PromptInput, PromptInputEvent, PromptInputState, QueuedMessage};

struct MessageQueueDemo {
    prompt: Entity<PromptInputState>,
    /// The ID and text of each message.
    queue: Vec<(SharedString, SharedString)>,
    next_id: usize,
    current: Option<SharedString>,
    run: Option<Task<()>>,
    _subscription: Subscription,
}

impl MessageQueueDemo {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| PromptInputState::new(window, cx));
        prompt.update(cx, |prompt, cx| {
            prompt.set_can_queue(true, cx);
            prompt.set_running(true, cx);
        });
        let _subscription = cx.subscribe(&prompt, |this, _, event, cx| match event {
            PromptInputEvent::Submit(text) => this.start(text.clone(), cx),
            PromptInputEvent::Queue(text) => this.push(text.clone(), cx),
            PromptInputEvent::Stop => this.stop(cx),
            _ => {}
        });
        let mut this = Self {
            prompt,
            queue: Vec::new(),
            next_id: 0,
            // Works until it is stopped, so that there is time to look around.
            current: Some("Add a greeting".into()),
            run: None,
            _subscription,
        };
        this.push("Then run the tests and fix whatever fails".into(), cx);
        this.push("Update the README".into(), cx);
        this
    }

    fn push(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.queue.push((self.next_id.to_string().into(), text));
        self.next_id += 1;
        cx.notify();
    }

    fn take(&mut self, id: &SharedString) -> Option<SharedString> {
        let index = self.queue.iter().position(|(other, _)| other == id)?;
        Some(self.queue.remove(index).1)
    }

    /// Pretends to work on `text`, and then on the messages in the queue.
    fn start(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.current = Some(text);
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(true, cx));
        self.run = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            let _ = this.update(cx, |this, cx| {
                if this.queue.is_empty() {
                    this.stop(cx);
                } else {
                    let (_, next) = this.queue.remove(0);
                    this.start(next, cx);
                }
            });
        }));
        cx.notify();
    }

    /// Leaves the queue alone, because the user may want to change it first.
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.current = None;
        self.run = None;
        self.prompt
            .update(cx, |prompt, cx| prompt.set_running(false, cx));
        cx.notify();
    }
}

impl Render for MessageQueueDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let messages = self.queue.iter();
        let queue = MessageQueue::new("queue")
            .messages(messages.map(|(id, text)| QueuedMessage::new(id.clone(), text.clone())))
            .on_send_now(cx.listener(|this, id: &SharedString, _, cx| {
                if let Some(text) = this.take(id) {
                    this.start(text, cx);
                }
            }))
            .on_edit(cx.listener(|this, id: &SharedString, window, cx| {
                if let Some(text) = this.take(id) {
                    this.prompt
                        .update(cx, |prompt, cx| prompt.edit(&text, window, cx));
                    cx.notify();
                }
            }))
            .on_remove(cx.listener(|this, id: &SharedString, _, cx| {
                this.take(id);
                cx.notify();
            }));
        // snippet:end

        let status = match &self.current {
            Some(current) => format!("Working on: {current}"),
            None => "Idle".into(),
        };
        div()
            .id("message-queue-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        div()
                            .pb_1()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(status),
                    )
                    .child(queue)
                    .child(PromptInput::new(&self.prompt)),
            )
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| MessageQueueDemo::new(window, cx)).into()
}
