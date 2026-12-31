//! Unofficial AI interface components for [GPUI](https://gpui.rs), built on
//! [GPUI Kit](https://gpui-kit.com). This is an independent project, not
//! affiliated with GPUI Kit.
//!
//! GPUI Kit already has the parts of a chat: `Message`, `Bubble`,
//! `MessageScroller`, `Attachment` and streaming Markdown in `TextView`. This
//! crate adds what an agent needs around them:
//!
//! Activity, which is what the agent is doing or asking:
//!
//! - [`Reasoning`]: the model's thinking, collapsed once it is done
//! - [`ToolCall`]: one tool call, its status and its details
//! - [`ToolCallGroup`]: several tool calls under one header
//! - [`Plan`]: the steps the agent intends to take
//! - [`Approval`]: asks before the agent does something
//! - [`RunError`]: why the agent had to stop, and a way to try again
//! - [`Checkpoint`]: a point in the conversation to go back to
//!
//! Coding, which is what the agent did to the user's code:
//!
//! - [`TerminalOutput`]: a command, what it printed and how it ended
//! - [`ChangedFiles`]: the files that changed, to keep or undo
//!
//! Answers, which is what belongs to the text the agent answers with:
//!
//! - [`Sources`]: what an answer is based on
//!
//! Prompt, which is where the user writes:
//!
//! - [`PromptInput`]: the text area, with send and stop
//! - [`PromptPicker`]: picks the model, effort or another setting for the prompt
//! - [`Suggestions`]: prompts to pick instead of writing one
//! - [`MessageQueue`]: messages that wait until the agent is done
//! - [`ContextUsage`]: how full the model's context window is
//!
//! All but the prompt input are controlled: they draw the values you pass and
//! report what the user did through callbacks. None of them talk to a model.
//!
//! Call `gpui_kit::init` first, and see `examples/gallery.rs` for all of them
//! in one window.

// The groups are private, so that a component can change group without breaking
// anyone's imports.
mod activity;
mod announcement;
mod answers;
mod coding;
mod disclosure;
mod prompt;
mod status;

pub use activity::{
    Approval, ApprovalKind, ApprovalOption, Checkpoint, Plan, PlanStep, Reasoning, RunError,
    ToolCall, ToolCallGroup,
};
pub use answers::{Source, Sources};
pub use coding::{ChangedFile, ChangedFiles, FileChange, TerminalOutput};
pub use prompt::{
    ContextUsage, MessageQueue, PromptInput, PromptInputEvent, PromptInputState, PromptPicker,
    PromptPickerOption, QueuedMessage, Suggestions,
};
pub use status::Status;
