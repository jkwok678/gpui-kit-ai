use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, button::Button,
        clipboard::Clipboard, h_flex, live_region::LiveRegion, spinner::Spinner, v_flex,
    },
    div,
};

use crate::announcement::Announcement;

type RetryHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Why the agent had to stop, and a way to try again.
///
/// Show it where the answer would have been. Use it when the whole run fails,
/// for example because the model is overloaded. If the agent can go on without
/// it, a failed [`ToolCall`](crate::ToolCall) says enough.
///
/// Children appear next to the retry button, which suits another way out, such
/// as a button that opens the settings.
///
/// ```no_run
/// # use gpui_kit_ai::RunError;
/// RunError::new("error", "The model is overloaded")
///     .detail("529 overloaded_error: Overloaded")
///     .on_retry(|_, _, _| println!("try again"));
/// ```
#[derive(IntoElement)]
pub struct RunError {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    retrying: Option<SharedString>,
    on_retry: Option<RetryHandler>,
    children: Vec<AnyElement>,
}

impl RunError {
    /// Creates an error. `title` says what went wrong in words that the user
    /// understands.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            retrying: None,
            on_retry: None,
            children: Vec::new(),
        }
    }

    /// Adds the original error, which the user can copy. It is cut off after a
    /// few lines, but the copy is complete.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Shows this text instead of the retry button while the agent tries again,
    /// for example `Retrying…` or `Retrying, attempt 2 of 5`. Every change is
    /// read out, so do not count down the seconds in it.
    pub fn retrying(mut self, text: impl Into<SharedString>) -> Self {
        self.retrying = Some(text.into());
        self
    }

    /// Runs when the user wants to try again. Without it, there is no button,
    /// and the error is not read out when it appears. That suits errors from
    /// earlier in the conversation.
    pub fn on_retry(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for RunError {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Text that assistive technology can find, but that is not read out by itself.
fn label(id: &'static str, text: SharedString) -> impl IntoElement + ParentElement {
    div()
        .id(id)
        .test_support()
        .role(Role::Label)
        .aria_value(text)
}

impl RenderOnce for RunError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            detail,
            retrying,
            on_retry,
            children,
        } = self;
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let announcement = Announcement {
            id: "announcement".into(),
            text: retrying.clone().unwrap_or_default(),
        };
        let heading = match (&on_retry, &retrying) {
            // The user has to do something, so this is read out.
            (Some(_), None) => LiveRegion::new("title", title.clone()).into_any_element(),
            _ => label("title", title.clone())
                .child(title.clone())
                .into_any_element(),
        };
        let action = match (retrying, on_retry) {
            (Some(text), _) => Some(
                h_flex()
                    .min_w_0()
                    .gap_2()
                    .text_color(muted)
                    .child(Spinner::new().small().color(muted))
                    .child(
                        div()
                            .min_w_0()
                            .child(label("retrying", text.clone()).child(text)),
                    )
                    .into_any_element(),
            ),
            (None, Some(on_retry)) => Some(
                Button::new("retry")
                    .outline()
                    .small()
                    .label("Try again")
                    .on_click(move |event, window, cx| on_retry(event, window, cx))
                    .into_any_element(),
            ),
            (None, None) => None,
        };
        let has_footer = action.is_some() || !children.is_empty();

        h_flex()
            .id(id)
            .test_support()
            .role(Role::Group)
            .aria_label(title)
            .w_full()
            .items_start()
            .p_3()
            .gap_2()
            .border_1()
            .border_color(theme.danger.opacity(0.5))
            .rounded(theme.radius_lg)
            .text_sm()
            .child(
                h_flex().h_5().flex_shrink_0().child(
                    Icon::new(IconName::CircleX)
                        .small()
                        .text_color(theme.danger),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(div().font_medium().child(heading))
                    .children(detail.map(|detail| {
                        h_flex()
                            .items_start()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(muted)
                                    .line_clamp(4)
                                    .text_ellipsis()
                                    .child(label("detail", detail.clone()).child(detail.clone())),
                            )
                            .child(
                                div().flex_shrink_0().child(
                                    Clipboard::new("copy")
                                        .accessibility_label("Copy error")
                                        .value(detail),
                                ),
                            )
                    }))
                    .children(has_footer.then(|| {
                        h_flex()
                            .flex_wrap()
                            .gap_2()
                            .children(action)
                            .children(children)
                    })),
            )
            .child(announcement)
    }
}
