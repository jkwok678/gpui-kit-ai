use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        live_region::LiveRegion,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

use crate::announcement::Announcement;

type ChooseHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Asks the user before the agent does something.
///
/// Show exactly what will happen as children, such as the command or the diff,
/// so that nobody approves something they cannot see. Once
/// [`chosen`](Self::chosen) is set, the answer replaces the buttons.
///
/// Assistive technology reads out the question when it appears, but plain text
/// children are not part of the accessibility tree. Name what will happen in
/// the title as well if it matters to the answer.
#[derive(IntoElement)]
pub struct Approval {
    id: ElementId,
    title: SharedString,
    options: Vec<ApprovalOption>,
    chosen: Option<SharedString>,
    on_choose: Option<ChooseHandler>,
    children: Vec<AnyElement>,
}

/// One of the answers an [`Approval`] offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalOption {
    id: SharedString,
    label: SharedString,
    kind: ApprovalKind,
}

/// What an [`ApprovalOption`] means, which decides how prominent it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApprovalKind {
    /// Allows this one action.
    AllowOnce,
    /// Allows this and similar actions from now on. It is never the most
    /// prominent choice, because it is the hardest to take back.
    AllowAlways,
    /// Rejects the action.
    Reject,
}

impl ApprovalOption {
    /// Creates an answer. `id` is what [`Approval::on_choose`] receives.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        kind: ApprovalKind,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
        }
    }
}

impl Approval {
    /// Creates a question without any answers.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            options: Vec::new(),
            chosen: None,
            on_choose: None,
            children: Vec::new(),
        }
    }

    /// Adds an answer.
    pub fn option(mut self, option: ApprovalOption) -> Self {
        self.options.push(option);
        self
    }

    /// Adds several answers.
    pub fn options(mut self, options: impl IntoIterator<Item = ApprovalOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Shows this text as the outcome instead of the buttons, for example
    /// `Allowed` or `Cancelled`.
    pub fn chosen(mut self, outcome: impl Into<SharedString>) -> Self {
        self.chosen = Some(outcome.into());
        self
    }

    /// Runs with the id of the option the user chose.
    pub fn on_choose(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_choose = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Approval {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Approval {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            options,
            chosen,
            on_choose,
            children,
        } = self;
        let theme = cx.theme();
        let question = match chosen {
            // The agent is waiting for an answer, so this is read out.
            None => LiveRegion::new("question", title.clone())
                .font_medium()
                .into_any_element(),
            Some(_) => div()
                .id("question")
                .role(Role::Label)
                .aria_value(title.clone())
                .font_medium()
                .child(title.clone())
                .into_any_element(),
        };
        let announcement = Announcement {
            id: "announcement".into(),
            text: chosen.clone().unwrap_or_default(),
        };
        let answer = match chosen {
            Some(outcome) => div()
                .id("outcome")
                .role(Role::Label)
                .aria_value(outcome.clone())
                .text_color(theme.muted_foreground)
                .child(outcome)
                .into_any_element(),
            None => h_flex()
                .gap_2()
                .flex_wrap()
                .children(options.into_iter().map(|option| {
                    let on_choose = on_choose.clone();
                    let button = Button::new((id.clone(), option.id.clone()))
                        .small()
                        // A long answer wraps rather than being cut off, so
                        // that nobody agrees to something they cannot read.
                        .h_auto()
                        .min_h_6()
                        .py_0p5()
                        .max_w_full()
                        .accessibility_label(option.label.clone())
                        .child(div().min_w_0().whitespace_normal().child(option.label));
                    match option.kind {
                        ApprovalKind::AllowOnce => button.primary(),
                        _ => button.outline(),
                    }
                    .when_some(on_choose, |this, on_choose| {
                        this.on_click(move |_, window, cx| on_choose(&option.id, window, cx))
                    })
                }))
                .into_any_element(),
        };
        v_flex()
            .id(id)
            .test_support()
            .role(Role::Group)
            .aria_label(title)
            .w_full()
            .p_3()
            .gap_3()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .text_sm()
            .child(question)
            .children(children)
            .child(answer)
            .child(announcement)
    }
}
