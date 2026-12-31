use gpui_kit::{AnyView, App, Window};

mod approval;
mod changed_files;
mod checkpoint;
mod context_usage;
mod message_queue;
mod plan;
mod playground;
mod prompt_input;
mod reasoning;
mod run_error;
mod sources;
mod suggestions;
mod terminal_output;
mod tool_call;
mod tool_call_group;

pub fn build(demo: &str, window: &mut Window, cx: &mut App) -> AnyView {
    match demo {
        "reasoning" => reasoning::build(window, cx),
        "tool-call" => tool_call::build(window, cx),
        "tool-call-group" => tool_call_group::build(window, cx),
        "terminal-output" => terminal_output::build(window, cx),
        "changed-files" => changed_files::build(window, cx),
        "approval" => approval::build(window, cx),
        "run-error" => run_error::build(window, cx),
        "checkpoint" => checkpoint::build(window, cx),
        "sources" => sources::build(window, cx),
        "plan" => plan::build(window, cx),
        "prompt-input" => prompt_input::build(window, cx),
        "suggestions" => suggestions::build(window, cx),
        "message-queue" => message_queue::build(window, cx),
        "context-usage" => context_usage::build(window, cx),
        _ => playground::build(window, cx),
    }
}
