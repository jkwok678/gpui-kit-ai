use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, text::TextView, v_flex},
    div,
    prelude::FluentBuilder as _,
};
use gpui_kit_ai::{Approval, ApprovalKind, ApprovalOption};

struct ApprovalDemo {
    chosen: Option<SharedString>,
}

impl ApprovalDemo {
    fn new() -> Self {
        Self { chosen: None }
    }
}

impl Render for ApprovalDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_chosen = self.chosen.is_some();

        // snippet:start
        let approval = Approval::new("approval", "Run this command?")
            .child(TextView::markdown("command", "```sh\nrm -rf target/tmp\n```"))
            .options([
                ApprovalOption::new("Allowed once", "Allow", ApprovalKind::AllowOnce),
                ApprovalOption::new(
                    "Always allowed",
                    "Always allow",
                    ApprovalKind::AllowAlways,
                ),
                ApprovalOption::new("Rejected", "Reject", ApprovalKind::Reject),
            ])
            .when_some(self.chosen.clone(), |this, outcome| this.chosen(outcome))
            .on_choose(cx.listener(|this, id: &SharedString, _, cx| {
                this.chosen = Some(id.clone());
                cx.notify();
            }));
        // snippet:end

        div()
            .id("approval-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(approval)
                    .when(is_chosen, |this| {
                        this.child(
                            h_flex().justify_end().child(
                                Button::new("reset-approval")
                                    .outline()
                                    .small()
                                    .label("Reset")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chosen = None;
                                        cx.notify();
                                    })),
                            ),
                        )
                    }),
            )
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ApprovalDemo::new()).into()
}
