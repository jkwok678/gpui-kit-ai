use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex},
    div,
    prelude::FluentBuilder as _,
};

use crate::{Status, announcement::Announcement};

/// The steps the agent intends to take, and how far it has got.
#[derive(IntoElement)]
pub struct Plan {
    id: ElementId,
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
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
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
        let count = self.steps.len();
        v_flex()
            .id(self.id)
            .test_support()
            .role(Role::List)
            .aria_label(format!("{}, {progress}", self.title))
            .w_full()
            .p_3()
            .gap_2()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius_lg)
            .text_sm()
            .child(
                h_flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(div().min_w_0().font_medium().child(self.title))
                    .child(div().flex_shrink_0().text_color(muted).child(progress)),
            )
            .children(self.steps.into_iter().enumerate().map(|(index, step)| {
                let finished = matches!(step.status, Status::Completed | Status::Cancelled);
                h_flex()
                    .id(("step", index))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(format!("{}, {}", step.text, step.status.label()))
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(count)
                    .items_start()
                    .gap_2()
                    .child(Announcement {
                        // The text is part of the ID, so that a revised plan
                        // does not announce steps that only moved.
                        id: step.text.clone().into(),
                        text: step.status.outcome(&step.text),
                    })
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
        let plan = Plan::new("plan", "Plan").steps([
            PlanStep::new("a").status(Status::Completed),
            PlanStep::new("b").status(Status::Failed),
            PlanStep::new("c").status(Status::Cancelled),
            PlanStep::new("d"),
        ]);
        assert_eq!(plan.progress(), "1 of 4 done");
    }
}
