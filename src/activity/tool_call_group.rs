use std::rc::Rc;

use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::v_flex,
};

use super::tool_call::{ToolCall, header};
use crate::{
    Status,
    disclosure::{Disclosure, ToggleHandler},
};

/// Several tool calls under one header that sums them up.
///
/// While the agent works, the header shows the current call and how many are
/// done. After that it shows how many calls there were and whether any failed,
/// so that a closed group does not hide a problem.
///
/// Put an [`Approval`](crate::Approval) next to the group, not in one of its
/// calls, or closing the group hides the question.
///
/// ```no_run
/// # use gpui_kit_ai::{Status, ToolCall, ToolCallGroup};
/// ToolCallGroup::new("turn-1")
///     .running(true)
///     .calls([
///         ToolCall::new("read", "Read main.rs").status(Status::Completed),
///         ToolCall::new("test", "Run cargo test").status(Status::Running),
///     ])
///     .open(false);
/// ```
#[derive(IntoElement)]
pub struct ToolCallGroup {
    id: ElementId,
    calls: Vec<ToolCall>,
    running: bool,
    open: bool,
    on_toggle: Option<ToggleHandler>,
}

impl ToolCallGroup {
    /// Creates a closed group without calls.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            calls: Vec::new(),
            running: false,
            open: false,
            on_toggle: None,
        }
    }

    /// Adds a call.
    pub fn call(mut self, call: ToolCall) -> Self {
        self.calls.push(call);
        self
    }

    /// Adds several calls.
    pub fn calls(mut self, calls: impl IntoIterator<Item = ToolCall>) -> Self {
        self.calls.extend(calls);
        self
    }

    /// Sets whether more calls may follow. Without it, the group looks finished
    /// each time the agent pauses between two calls.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// Sets whether the calls are visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs when the user asks to open (`true`) or close it.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    fn count(&self, status: Status) -> usize {
        let calls = self.calls.iter();
        calls.filter(|call| call.status == status).count()
    }

    fn status(&self) -> Status {
        if self.running {
            return Status::Running;
        }
        // The first of these that any call has. Failures come before
        // cancellations, as they are more likely to need attention.
        [
            Status::Running,
            Status::Pending,
            Status::Failed,
            Status::Cancelled,
            Status::Completed,
        ]
        .into_iter()
        .find(|status| self.count(*status) > 0)
        .unwrap_or_default()
    }

    fn title(&self) -> SharedString {
        if self.status() == Status::Running {
            let mut running = self.calls.iter().filter(|c| c.status == Status::Running);
            return match (running.next(), running.count()) {
                (None, _) => "Working…".into(),
                (Some(call), 0) => call.title.clone(),
                (Some(_), others) => format!("Running {} tool calls", others + 1).into(),
            };
        }
        match self.calls.len() {
            1 => "1 tool call".into(),
            calls => format!("{calls} tool calls").into(),
        }
    }

    /// How the calls went, in words.
    fn summary(&self) -> SharedString {
        let status = self.status();
        let mut parts = Vec::new();
        if matches!(status, Status::Running | Status::Pending) && !self.calls.is_empty() {
            let open = self.count(Status::Running) + self.count(Status::Pending);
            let total = self.calls.len();
            parts.push(format!("{} of {total} done", total - open));
        }
        for (status, word) in [(Status::Failed, "failed"), (Status::Cancelled, "cancelled")] {
            match self.count(status) {
                0 => {}
                count => parts.push(format!("{count} {word}")),
            }
        }
        if parts.is_empty() {
            return status.label().into();
        }
        parts.join(", ").into()
    }
}

impl RenderOnce for ToolCallGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = self.status();
        let title = self.title();
        let summary = self.summary();
        let label = SharedString::from(format!("{title}, {summary}"));
        // Only the end is read out. Calls in an open group announce themselves.
        let announcement = match status {
            Status::Running | Status::Pending => "".into(),
            _ => label.clone(),
        };
        let content = if self.calls.is_empty() {
            Vec::new()
        } else {
            vec![
                v_flex()
                    .w_full()
                    .gap_2()
                    .children(self.calls)
                    .into_any_element(),
            ]
        };
        Disclosure {
            id: self.id,
            label,
            announcement,
            header: header(title, status, summary, cx),
            actions: None,
            open: self.open,
            on_toggle: self.on_toggle,
            content,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Status::*;

    fn group(calls: impl IntoIterator<Item = Status>) -> ToolCallGroup {
        let calls = calls.into_iter().enumerate();
        ToolCallGroup::new("group")
            .calls(calls.map(|(n, status)| ToolCall::new(n, format!("Call {n}")).status(status)))
    }

    fn header(group: ToolCallGroup) -> (Status, String) {
        let header = format!("{}, {}", group.title(), group.summary());
        (group.status(), header)
    }

    #[test]
    fn a_running_group_shows_what_is_going_on() {
        for (calls, text) in [
            (vec![Completed, Running, Pending], "Call 1, 1 of 3 done"),
            (vec![Running, Running], "Running 2 tool calls, 0 of 2 done"),
            (vec![Failed, Running], "Call 1, 1 of 2 done, 1 failed"),
            (vec![Completed, Completed], "Working…, 2 of 2 done"),
            (vec![], "Working…, Running"),
        ] {
            assert_eq!(header(group(calls).running(true)), (Running, text.into()));
        }
        let forgotten = header(group([Completed, Running]));
        assert_eq!(forgotten, (Running, "Call 1, 1 of 2 done".into()));
    }

    #[test]
    fn a_finished_group_shows_how_it_went() {
        for (calls, status, text) in [
            (vec![Completed], Completed, "1 tool call, Completed"),
            (vec![Completed; 8], Completed, "8 tool calls, Completed"),
            (vec![Failed, Completed], Failed, "2 tool calls, 1 failed"),
            (
                vec![Completed, Cancelled],
                Cancelled,
                "2 tool calls, 1 cancelled",
            ),
            (
                vec![Cancelled, Failed, Failed],
                Failed,
                "3 tool calls, 2 failed, 1 cancelled",
            ),
            (
                vec![Completed, Pending],
                Pending,
                "2 tool calls, 1 of 2 done",
            ),
        ] {
            assert_eq!(header(group(calls)), (status, text.into()));
        }
    }
}
