//! What the agent did to the user's code.

mod ansi;
mod changed_files;
mod terminal_output;

pub use changed_files::{ChangedFile, ChangedFiles, FileChange};
pub use terminal_output::TerminalOutput;
