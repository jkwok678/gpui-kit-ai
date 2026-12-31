# gpui-kit-ai

Unofficial AI interface components for [GPUI](https://gpui.rs), built on
[GPUI Kit](https://gpui-kit.com).

> This is an independent project. It is not affiliated with or endorsed by
> GPUI Kit, Longbridge or Zed Industries.

See the [documentation and live playground](https://jkwok678.github.io/gpui-kit-ai/)
or the [API docs on docs.rs](https://docs.rs/gpui-kit-ai).

<img src="docs/gallery.png" width="680" alt="The gallery example: reasoning, tool calls with terminal output, a tool call group, changed files, an approval, a plan, a run error, a checkpoint, sources, suggestions, a message queue and a prompt input with context usage in the light theme">

GPUI Kit already has `Message`, `Bubble`, `MessageScroller`, `Attachment` and
streaming Markdown. This crate adds what an agent needs around them:

| Group | Component | Shows |
| --- | --- | --- |
| **Activity** | `Reasoning` | The model's thinking, collapsed once it is done |
| | `ToolCall` | One tool call, its status and its details |
| | `ToolCallGroup` | Several tool calls under one header that sums them up |
| | `Plan` | The agent's steps and how far it has got |
| | `Approval` | A question before the agent does something |
| | `RunError` | Why the agent had to stop, and a way to try again |
| | `Checkpoint` | A point in the conversation to go back to |
| **Coding** | `TerminalOutput` | A command, what it printed and how it ended |
| | `ChangedFiles` | The files that changed, to look through, keep or undo |
| **Answers** | `Sources` | What an answer is based on, such as web pages or files |
| **Prompt** | `PromptInput` | Where the user writes, with send and stop |
| | `PromptPicker` | A menu in the prompt input for the model, effort or another setting |
| | `Suggestions` | Prompts to pick instead of writing one |
| | `MessageQueue` | Messages that wait until the agent is done |
| | `ContextUsage` | How full the model's context window is, with details such as the cost |

The components only draw and report what the user did. They never talk to a model.

```sh
cargo add gpui-kit-ai
```

To try it from a checkout:

```sh
cargo run --example gallery   # every component in one window
cargo test
```

Every component follows the active GPUI Kit theme. Call `gpui_kit::init` before
using them, and register `gpui_kit::assets::Assets` or the icons stay blank.

The API will change between 0.x versions.

## Licence

Licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT licence](LICENSE-MIT), at your option.
