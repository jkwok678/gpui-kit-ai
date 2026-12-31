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
//! - [`Approval`]: asks before the agent does something
//! - [`Plan`]: the steps the agent intends to take
//! - [`PromptInput`]: where the user writes, with send and stop
//!
//! All but the prompt input are controlled: they draw the values you pass and
//! report what the user did through callbacks. None of them talk to a model.
//!
//! Call `gpui_kit::init` first, and see `examples/gallery.rs` for all of them
//! in one window.

mod announcement;
mod approval;
mod disclosure;
mod plan;
mod prompt_input;
mod reasoning;
mod status;
mod tool_call;

pub use approval::{Approval, ApprovalKind, ApprovalOption};
pub use plan::{Plan, PlanStep};
pub use prompt_input::{PromptInput, PromptInputEvent, PromptInputState};
pub use reasoning::Reasoning;
pub use status::Status;
pub use tool_call::ToolCall;
