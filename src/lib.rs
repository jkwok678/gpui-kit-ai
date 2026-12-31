//! Unofficial AI interface components for [GPUI](https://gpui.rs), built on
//! [GPUI Kit](https://gpui-kit.com). This is an independent project, not
//! affiliated with GPUI Kit.
//!
//! GPUI Kit already has the parts of a chat: `Message`, `Bubble`,
//! `MessageScroller`, `Attachment` and streaming Markdown in `TextView`. This
//! crate adds what an agent needs around them:
//!
//! - [`Reasoning`]: the model's thinking, collapsed once it is done
//! - [`ToolCall`]: one tool call, its status and its details
//! - [`ToolCallGroup`]: several tool calls under one header
//! - [`TerminalOutput`]: a command, what it printed and how it ended
//! - [`Approval`]: asks before the agent does something
//! - [`Plan`]: the steps the agent intends to take
//! - [`PromptInput`]: where the user writes, with send and stop
//! - [`PromptPicker`]: picks the model, effort or another setting for the prompt
//! - [`ContextUsage`]: how full the model's context window is
//!
//! All but the prompt input are controlled: they draw the values you pass and
//! report what the user did through callbacks. None of them talk to a model.
//!
//! Call `gpui_kit::init` first, and see `examples/gallery.rs` for all of them
//! in one window.

mod announcement;
mod ansi;
mod approval;
mod context_usage;
mod disclosure;
mod plan;
mod prompt_input;
mod prompt_picker;
mod reasoning;
mod status;
mod terminal_output;
mod tool_call;
mod tool_call_group;

pub use approval::{Approval, ApprovalKind, ApprovalOption};
pub use context_usage::ContextUsage;
pub use plan::{Plan, PlanStep};
pub use prompt_input::{PromptInput, PromptInputEvent, PromptInputState};
pub use prompt_picker::{PromptPicker, PromptPickerOption};
pub use reasoning::Reasoning;
pub use status::Status;
pub use terminal_output::TerminalOutput;
pub use tool_call::ToolCall;
pub use tool_call_group::ToolCallGroup;
