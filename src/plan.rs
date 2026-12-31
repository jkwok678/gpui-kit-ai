use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex},
    div,
    prelude::FluentBuilder as _,
};

use crate::Status;

/// The steps the agent intends to take, and how far it has got.
#[derive(IntoElement)]
pub struct Plan {
    title: SharedString,
    steps: Vec<PlanStep>,
}

/// One step of a [`Plan`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    text: SharedString,
    status: Status,
}

impl PlanStep {
    /// Creates a pending step.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            status: Status::default(),
        }
    }

    /// Sets how far it has got.
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}

impl Plan {
    /// Creates a plan without steps.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            steps: Vec::new(),
        }
    }

    /// Adds a step.
    pub fn step(mut self, step: PlanStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Adds several steps.
    pub fn steps(mut self, steps: impl IntoIterator<Item = PlanStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    fn progress(&self) -> String {
        let done = self
            .steps
            .iter()
            .filter(|step| step.status == Status::Completed)
            .count();
        format!("{done} of {} done", self.steps.len())
    }
}

impl RenderOnce for Plan {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = self.progress();
        let muted = cx.theme().muted_foreground;
        v_flex()
            .w_full()
            .p_3()
            .gap_2()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius_lg)
            .text_sm()
            .child(
                h_flex()
                    .justify_between()
                    .child(div().font_medium().child(self.title))
                    .child(div().text_color(muted).child(progress)),
            )
            .children(self.steps.into_iter().map(|step| {
                let finished = matches!(step.status, Status::Completed | Status::Cancelled);
                h_flex()
                    .items_start()
                    .gap_2()
                    .child(h_flex().h_5().flex_shrink_0().child(step.status.icon(cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(finished, |this| this.text_color(muted))
                            .when(step.status == Status::Cancelled, |this| this.line_through())
                            .child(step.text),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_completed_steps_count_as_done() {
        let plan = Plan::new("Plan").steps([
            PlanStep::new("a").status(Status::Completed),
            PlanStep::new("b").status(Status::Failed),
            PlanStep::new("c").status(Status::Cancelled),
            PlanStep::new("d"),
        ]);
        assert_eq!(plan.progress(), "1 of 4 done");
    }
}
