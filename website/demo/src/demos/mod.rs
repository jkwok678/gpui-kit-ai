use gpui_kit::{AnyView, App, Window};

mod approval;
mod plan;
mod playground;
mod prompt_input;
mod reasoning;
mod tool_call;

pub fn build(demo: &str, window: &mut Window, cx: &mut App) -> AnyView {
    match demo {
        "reasoning" => reasoning::build(window, cx),
        "tool-call" => tool_call::build(window, cx),
        "approval" => approval::build(window, cx),
        "plan" => plan::build(window, cx),
        "prompt-input" => prompt_input::build(window, cx),
        _ => playground::build(window, cx),
    }
}
