use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, SharedString, Styled as _, Subscription, Window,
    component::{
        ActiveTheme as _, Disableable as _, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{InputEvent, Position, Textarea, TextareaState},
        v_flex,
    },
    prelude::FluentBuilder as _,
};

/// What the user is writing, and whether the agent is busy.
pub struct PromptInputState {
    textarea: Entity<TextareaState>,
    running: bool,
    can_queue: bool,
    _subscription: Subscription,
}

/// What the user asked for in a [`PromptInput`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PromptInputEvent {
    /// Send this prompt. It is trimmed and never empty, and the input has
    /// already been cleared.
    Submit(SharedString),
    /// Send this prompt once the agent is done, for example from a
    /// [`MessageQueue`](crate::MessageQueue). Like with `Submit`, it is never
    /// empty and the input has been cleared. It only happens after
    /// [`PromptInputState::set_can_queue`].
    Queue(SharedString),
    /// Stop the agent.
    Stop,
}

impl EventEmitter<PromptInputEvent> for PromptInputState {}

impl PromptInputState {
    /// Creates an empty input that grows with its text.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .submit_on_enter(true)
                .placeholder("Ask anything")
        });
        let _subscription =
            cx.subscribe_in(
                &textarea,
                window,
                |this, _, event, window, cx| match event {
                    InputEvent::PressEnter { shift: false, .. } => this.submit(window, cx),
                    // The send button depends on whether there is text.
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            );
        Self {
            textarea,
            running: false,
            can_queue: false,
            _subscription,
        }
    }

    /// The text area, for example to focus it or change its placeholder.
    pub fn textarea(&self) -> &Entity<TextareaState> {
        &self.textarea
    }

    /// Whether the agent is working.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Sets whether the agent is working. While it is, the button stops the
    /// agent, and Enter keeps the text instead of sending it, unless the input
    /// [can queue](Self::set_can_queue).
    pub fn set_running(&mut self, running: bool, cx: &mut Context<Self>) {
        self.running = running;
        cx.notify();
    }

    /// Whether the user can queue prompts while the agent is working.
    pub fn can_queue(&self) -> bool {
        self.can_queue
    }

    /// Sets whether the user can queue prompts while the agent is working. It is
    /// off at first, because the text is lost unless you handle
    /// [`PromptInputEvent::Queue`].
    pub fn set_can_queue(&mut self, can_queue: bool, cx: &mut Context<Self>) {
        self.can_queue = can_queue;
        cx.notify();
    }

    /// Lets the user change `text`, such as a message from the queue or one of
    /// the [`Suggestions`](crate::Suggestions). It goes in front of what they are
    /// already writing, so that nothing is lost.
    pub fn edit(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let separator = if self.prompt(cx).is_empty() {
            ""
        } else {
            "\n\n"
        };
        self.textarea.update(cx, |textarea, cx| {
            // This also focuses it.
            textarea.set_cursor_position(Position::new(0, 0), window, cx);
            textarea.insert(format!("{text}{separator}"), window, cx);
        });
        cx.notify();
    }

    fn prompt(&self, cx: &App) -> SharedString {
        self.textarea.read(cx).value().trim().to_owned().into()
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.prompt(cx);
        if prompt.is_empty() || (self.running && !self.can_queue) {
            return;
        }
        self.textarea
            .update(cx, |textarea, cx| textarea.set_value("", window, cx));
        cx.emit(if self.running {
            PromptInputEvent::Queue(prompt)
        } else {
            PromptInputEvent::Submit(prompt)
        });
        cx.notify();
    }
}

/// Where the user writes. Enter sends and Shift+Enter adds a line. While the
/// agent works, Enter can [queue](PromptInputState::set_can_queue) instead.
///
/// Children appear beside the send button, which suits an attach button or a
/// [`PromptPicker`](crate::PromptPicker) for the model.
#[derive(IntoElement)]
pub struct PromptInput {
    state: Entity<PromptInputState>,
    children: Vec<AnyElement>,
}

impl PromptInput {
    /// Creates the element for `state`.
    pub fn new(state: &Entity<PromptInputState>) -> Self {
        Self {
            state: state.clone(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for PromptInput {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let entity = self.state.clone();
        let has_prompt = !state.prompt(cx).is_empty();
        let queue = (state.running && state.can_queue && has_prompt).then(|| {
            let entity = entity.clone();
            Button::new("prompt-queue")
                .icon(IconName::ArrowUp)
                .accessibility_label("Queue")
                .tooltip("Queue")
                .on_click(move |_, window, cx| {
                    entity.update(cx, |state, cx| state.submit(window, cx));
                })
        });
        let button = if state.running {
            Button::new("prompt-stop")
                .icon(IconName::Square)
                .accessibility_label("Stop")
                .on_click(move |_, _, cx| {
                    entity.update(cx, |_, cx| cx.emit(PromptInputEvent::Stop));
                })
        } else {
            Button::new("prompt-send")
                .icon(IconName::ArrowUp)
                .accessibility_label("Send")
                .disabled(!has_prompt)
                .on_click(move |_, window, cx| {
                    entity.update(cx, |state, cx| state.submit(window, cx));
                })
        };
        v_flex()
            // Keeps the buttons of two inputs in one window apart.
            .id(("prompt-input", self.state.entity_id()))
            .w_full()
            .p_2()
            .gap_2()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius_lg)
            .child(
                Textarea::new(&state.textarea)
                    .appearance(false)
                    .aria_label("Prompt"),
            )
            .child(
                h_flex()
                    .items_end()
                    .gap_2()
                    .pl_3()
                    .text_sm()
                    .child(
                        // Wraps, so that the send button always has room.
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_6()
                            .flex_wrap()
                            .gap_x_2()
                            .gap_y_1()
                            .children(self.children),
                    )
                    .when_some(queue, |this, queue| this.child(queue.small()))
                    .child(button.primary().small()),
            )
    }
}
