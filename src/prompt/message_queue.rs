use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex, v_flex,
    },
    div,
};

use crate::announcement::Announcement;

type MessageHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The messages the user wrote while the agent was busy, in the order they will
/// be sent.
///
/// Put it above a [`PromptInput`](crate::PromptInput) that
/// [can queue](crate::PromptInputState::set_can_queue). Keep it there when the
/// queue is empty: it then takes up no room, and assistive technology can tell
/// the user about the first message.
///
/// It only shows the queue. Your app keeps the messages and sends the next one
/// once the agent is done. Each button appears when you handle it.
///
/// ```no_run
/// # use gpui_kit_ai::{MessageQueue, QueuedMessage};
/// MessageQueue::new("queue")
///     .message(QueuedMessage::new("1", "Then run the tests"))
///     .on_remove(|id, _, _| println!("remove {id}"));
/// ```
#[derive(IntoElement)]
pub struct MessageQueue {
    id: ElementId,
    messages: Vec<QueuedMessage>,
    on_send_now: Option<MessageHandler>,
    on_edit: Option<MessageHandler>,
    on_remove: Option<MessageHandler>,
}

/// One of the messages in a [`MessageQueue`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedMessage {
    id: SharedString,
    text: SharedString,
}

impl QueuedMessage {
    /// Creates a message. `id` is what the handlers of the [`MessageQueue`]
    /// receive, so it has to be unique in the queue.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

impl MessageQueue {
    /// Creates an empty queue.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            messages: Vec::new(),
            on_send_now: None,
            on_edit: None,
            on_remove: None,
        }
    }

    /// Adds a message at the end.
    pub fn message(mut self, message: QueuedMessage) -> Self {
        self.messages.push(message);
        self
    }

    /// Adds several messages at the end.
    pub fn messages(mut self, messages: impl IntoIterator<Item = QueuedMessage>) -> Self {
        self.messages.extend(messages);
        self
    }

    /// Runs with the id of a message the user does not want to wait for.
    /// Whether that interrupts the agent is up to you.
    pub fn on_send_now(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_send_now = Some(Rc::new(handler));
        self
    }

    /// Runs with the id of a message the user wants to change. Take it out of
    /// the queue and pass its text to
    /// [`PromptInputState::edit`](crate::PromptInputState::edit).
    pub fn on_edit(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    /// Runs with the id of a message the user no longer wants to send.
    pub fn on_remove(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MessageQueue {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            messages,
            on_send_now,
            on_edit,
            on_remove,
        } = self;
        let count = messages.len();
        let title = SharedString::from(format!("{count} queued"));
        let queue = v_flex().id(id).test_support().child(Announcement {
            id: "announcement".into(),
            text: if count == 0 { "".into() } else { title.clone() },
        });
        if count == 0 {
            // Out of the layout, so that a column with a gap has no extra gap.
            return queue.absolute().size_0();
        }

        let theme = cx.theme();
        let actions = [
            ("send-now", "Send now", IconName::ArrowUp, on_send_now),
            ("edit", "Edit", IconName::Undo2, on_edit),
            ("remove", "Remove", IconName::Close, on_remove),
        ];
        queue
            .role(Role::List)
            .aria_label(title.clone())
            .w_full()
            .p_2()
            .gap_1()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .text_sm()
            .child(div().px_1().text_color(theme.muted_foreground).child(title))
            .children(messages.into_iter().enumerate().map(|(index, message)| {
                let QueuedMessage { id, text } = message;
                h_flex()
                    .id((ElementId::from("message"), id.clone()))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(text.clone())
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(count)
                    .items_start()
                    .gap_2()
                    .pl_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            // Lines the text up with the buttons.
                            .py_0p5()
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(text),
                    )
                    .child(h_flex().flex_shrink_0().children(actions.iter().filter_map(
                        |(name, label, icon, handler)| {
                            let handler = handler.clone()?;
                            let id = id.clone();
                            Some(
                                Button::new(*name)
                                    .ghost()
                                    .small()
                                    .icon(icon.clone())
                                    .accessibility_label(*label)
                                    .tooltip(*label)
                                    .on_click(move |_, window, cx| handler(&id, window, cx)),
                            )
                        },
                    )))
            }))
    }
}
