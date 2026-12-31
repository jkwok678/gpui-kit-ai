use gpui_kit::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex, v_flex,
    },
    div,
};
use gpui_kit_ai::{Plan, PlanStep, Status};

struct PlanDemo {
    stage: usize,
}

impl PlanDemo {
    fn new() -> Self {
        Self { stage: 0 }
    }

    fn statuses(&self) -> [Status; 4] {
        match self.stage {
            0 => [
                Status::Completed,
                Status::Running,
                Status::Pending,
                Status::Cancelled,
            ],
            1 => [
                Status::Completed,
                Status::Completed,
                Status::Running,
                Status::Cancelled,
            ],
            _ => [
                Status::Completed,
                Status::Completed,
                Status::Completed,
                Status::Cancelled,
            ],
        }
    }
}

impl Render for PlanDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [read, edit, test, publish] = self.statuses();
        let can_advance = self.stage < 2;

        // snippet:start
        let plan = Plan::new("plan", "Add a greeting").steps([
            PlanStep::new("Read src/main.rs").status(read),
            PlanStep::new("Print a greeting").status(edit),
            PlanStep::new("Run the tests").status(test),
            PlanStep::new("Publish the crate").status(publish),
        ]);
        // snippet:end

        let controls = h_flex()
            .gap_2()
            .justify_end()
            .child(
                Button::new("reset-plan")
                    .outline()
                    .small()
                    .label("Reset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.stage = 0;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("next-step")
                    .primary()
                    .small()
                    .label("Next step")
                    .disabled(!can_advance)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.stage < 2 {
                            this.stage += 1;
                            cx.notify();
                        }
                    })),
            );

        div()
            .id("plan-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(v_flex().w_full().gap_3().child(plan).child(controls))
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PlanDemo::new()).into()
}
