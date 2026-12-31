use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, IconName, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        diff::{DiffFile, DiffFileStatus},
        h_flex, v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

use crate::disclosure::{Disclosure, ToggleHandler};

type FileHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type AllHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The files the agent changed, for the user to look through, keep or undo.
///
/// It only shows the files you pass. Take a file out once the user has decided
/// about it. Each button appears when you handle it, so you can leave them out
/// while the agent is still working. Without files, it takes up no room.
///
/// ```no_run
/// # use gpui_kit_ai::{ChangedFile, ChangedFiles, FileChange};
/// ChangedFiles::new("changes")
///     .file(ChangedFile::new("src/main.rs").added(12).removed(3))
///     .file(ChangedFile::new("src/old.rs").change(FileChange::Deleted).removed(40))
///     .on_keep(|path, _, _| println!("keep {path}"))
///     .on_undo(|path, _, _| println!("undo {path}"));
/// ```
#[derive(IntoElement)]
pub struct ChangedFiles {
    id: ElementId,
    files: Vec<ChangedFile>,
    on_toggle: Option<FileHandler>,
    on_keep: Option<FileHandler>,
    on_undo: Option<FileHandler>,
    on_keep_all: Option<AllHandler>,
    on_undo_all: Option<AllHandler>,
}

/// One of the files in [`ChangedFiles`].
///
/// Add its changes as children, for example as a `Diff` with a fixed height.
/// Without children there is nothing to open.
///
/// It can be made from a `DiffFile`, which GPUI Kit reads from a Git diff. That
/// fills in everything but the children.
pub struct ChangedFile {
    path: SharedString,
    change: FileChange,
    added: usize,
    removed: usize,
    open: bool,
    children: Vec<AnyElement>,
}

/// What happened to a [`ChangedFile`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileChange {
    /// Its content changed.
    #[default]
    Modified,
    /// It is new.
    Added,
    /// It is gone.
    Deleted,
    /// It has a new path, and maybe new content.
    Renamed,
}

impl FileChange {
    fn label(self) -> &'static str {
        match self {
            Self::Modified => "Modified",
            Self::Added => "Added",
            Self::Deleted => "Deleted",
            Self::Renamed => "Renamed",
        }
    }
}

impl ChangedFile {
    /// Creates a closed, modified file. `path` is what the handlers of
    /// [`ChangedFiles`] receive, so it has to be unique among the files.
    pub fn new(path: impl Into<SharedString>) -> Self {
        Self {
            path: path.into(),
            change: FileChange::default(),
            added: 0,
            removed: 0,
            open: false,
            children: Vec::new(),
        }
    }

    /// Sets what happened to it.
    pub fn change(mut self, change: FileChange) -> Self {
        self.change = change;
        self
    }

    /// Sets how many lines are new.
    pub fn added(mut self, lines: usize) -> Self {
        self.added = lines;
        self
    }

    /// Sets how many lines are gone.
    pub fn removed(mut self, lines: usize) -> Self {
        self.removed = lines;
        self
    }

    /// Sets whether its changes are visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl From<&DiffFile> for ChangedFile {
    fn from(file: &DiffFile) -> Self {
        Self::new(file.path().clone())
            .change(match file.status() {
                DiffFileStatus::Added | DiffFileStatus::Copied => FileChange::Added,
                DiffFileStatus::Deleted => FileChange::Deleted,
                DiffFileStatus::Renamed => FileChange::Renamed,
                _ => FileChange::Modified,
            })
            .added(file.additions())
            .removed(file.deletions())
    }
}

impl ParentElement for ChangedFile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl ChangedFiles {
    /// Creates a list without files.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            files: Vec::new(),
            on_toggle: None,
            on_keep: None,
            on_undo: None,
            on_keep_all: None,
            on_undo_all: None,
        }
    }

    /// Adds a file.
    pub fn file(mut self, file: ChangedFile) -> Self {
        self.files.push(file);
        self
    }

    /// Adds several files.
    pub fn files(mut self, files: impl IntoIterator<Item = ChangedFile>) -> Self {
        self.files.extend(files);
        self
    }

    /// Runs with the path of a file the user wants to open, or to close if it
    /// is open.
    pub fn on_toggle(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Runs with the path of a file whose changes the user wants to keep.
    pub fn on_keep(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_keep = Some(Rc::new(handler));
        self
    }

    /// Runs with the path of a file whose changes the user wants to undo. There
    /// is no question first, so make sure that the user can get them back.
    pub fn on_undo(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    /// Runs when the user wants to keep every change.
    pub fn on_keep_all(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_keep_all = Some(Rc::new(handler));
        self
    }

    /// Runs when the user wants to undo every change. Like with
    /// [`on_undo`](Self::on_undo), there is no question first.
    pub fn on_undo_all(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_undo_all = Some(Rc::new(handler));
        self
    }
}

/// Shows `+12 −3`. A side without lines is left out.
fn line_counts(added: usize, removed: usize, cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .flex_shrink_0()
        .gap_1()
        .text_xs()
        .when(added > 0, |this| {
            this.child(
                div()
                    .text_color(cx.theme().success)
                    .child(format!("+{added}")),
            )
        })
        .when(removed > 0, |this| {
            this.child(
                div()
                    .text_color(cx.theme().danger)
                    .child(format!("−{removed}")),
            )
        })
}

/// Puts [`line_counts`] in words, for people who only hear them.
fn describe(subject: &str, added: usize, removed: usize) -> SharedString {
    let mut text = subject.to_owned();
    for (count, what) in [(added, "added"), (removed, "removed")] {
        match count {
            0 => {}
            1 => text.push_str(&format!(", 1 line {what}")),
            _ => text.push_str(&format!(", {count} lines {what}")),
        }
    }
    text.into()
}

impl RenderOnce for ChangedFiles {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            files,
            on_toggle,
            on_keep,
            on_undo,
            on_keep_all,
            on_undo_all,
        } = self;
        let list = v_flex().id(id).test_support();
        let count = files.len();
        if count == 0 {
            // Out of the layout, so that a column with a gap has no extra gap.
            return list.absolute().size_0();
        }

        let theme = cx.theme();
        let title = match count {
            1 => "1 file changed".to_owned(),
            _ => format!("{count} files changed"),
        };
        let added = files.iter().map(|file| file.added).sum();
        let removed = files.iter().map(|file| file.removed).sum();
        let all = |id, label, handler: Option<AllHandler>| {
            handler.map(|handler| {
                Button::new(id)
                    .small()
                    .label(label)
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
        };
        let header = h_flex()
            .flex_wrap()
            .justify_between()
            .gap_x_2()
            .gap_y_1()
            .min_h_6()
            .pl_1()
            .child(
                h_flex()
                    .gap_2()
                    .child(div().font_medium().child(title.clone()))
                    .child(line_counts(added, removed, cx)),
            )
            .child(
                h_flex()
                    .gap_1()
                    .children(all("undo-all", "Undo all", on_undo_all).map(Button::ghost))
                    .children(all("keep-all", "Keep all", on_keep_all).map(Button::outline)),
            );

        list.role(Role::List)
            .aria_label(describe(&title, added, removed))
            .w_full()
            .p_2()
            .gap_1()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .text_sm()
            .child(header)
            .children(files.into_iter().enumerate().map(|(index, file)| {
                let ChangedFile {
                    path,
                    change,
                    added,
                    removed,
                    open,
                    children,
                } = file;
                let action = |id: &'static str, icon, handler: &Option<FileHandler>| {
                    let handler = handler.clone()?;
                    let path = path.clone();
                    let label = if id == "keep" { "Keep" } else { "Undo" };
                    Some(
                        Button::new(id)
                            .ghost()
                            .small()
                            .icon(icon)
                            .accessibility_label(format!("{label} {path}"))
                            .tooltip(label)
                            .on_click(move |_, window, cx| handler(&path, window, cx)),
                    )
                };
                let actions = h_flex()
                    .children(action("undo", IconName::Undo2, &on_undo))
                    .children(action("keep", IconName::Check, &on_keep));
                let header = h_flex()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            // The end of a path says the most.
                            .text_ellipsis_start()
                            .when(change == FileChange::Deleted, |this| this.line_through())
                            .child(path.clone()),
                    )
                    // Most files are modified, so that goes without saying.
                    .when(change != FileChange::Modified, |this| {
                        this.child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(change.label()),
                        )
                    })
                    .child(line_counts(added, removed, cx));
                let on_toggle = on_toggle.clone().map(|on_toggle| -> ToggleHandler {
                    let path = path.clone();
                    Rc::new(move |_, window, cx| on_toggle(&path, window, cx))
                });
                div()
                    .id((ElementId::from("file"), path.clone()))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(path.clone())
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(count)
                    .w_full()
                    .child(Disclosure {
                        label: describe(&format!("{path}, {}", change.label()), added, removed),
                        id: path.into(),
                        // An agent can change many files in a short time.
                        announcement: "".into(),
                        header: header.into_any_element(),
                        actions: Some(actions.into_any_element()),
                        open,
                        on_toggle,
                        content: children,
                    })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_git_diff_fills_in_the_files() {
        let patch = "\
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1 +1,3 @@
-fn main() {}
+fn main() {
+    greet();
+}
diff --git a/new.txt b/new.txt
new file mode 100644
--- /dev/null
+++ b/new.txt
@@ -0,0 +1 @@
+hello
diff --git a/old.txt b/old.txt
deleted file mode 100644
--- a/old.txt
+++ /dev/null
@@ -1 +0,0 @@
-bye
diff --git a/a.txt b/b.txt
similarity index 100%
rename from a.txt
rename to b.txt
";
        let files = DiffFile::parse(patch).unwrap();
        let files: Vec<_> = files
            .iter()
            .map(ChangedFile::from)
            .map(|file| (file.path, file.change, file.added, file.removed))
            .collect();
        assert_eq!(
            files,
            [
                ("src/main.rs".into(), FileChange::Modified, 3, 1),
                ("new.txt".into(), FileChange::Added, 1, 0),
                ("old.txt".into(), FileChange::Deleted, 0, 1),
                ("b.txt".into(), FileChange::Renamed, 0, 0),
            ]
        );
    }

    #[test]
    fn line_counts_read_naturally() {
        assert_eq!(describe("a", 0, 0), "a");
        assert_eq!(describe("a", 1, 0), "a, 1 line added");
        assert_eq!(describe("a", 2, 1), "a, 2 lines added, 1 line removed");
    }
}
