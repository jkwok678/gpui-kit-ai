use std::collections::HashSet;

use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{
        ActiveTheme as _, Sizable as _,
        button::Button,
        diff::{Diff, DiffFile, DiffState},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use gpui_kit_ai::{ChangedFile, ChangedFiles};

const PATCH: &str = "\
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1 +1,5 @@
-fn main() {}
+mod greeting;
+
+fn main() {
+    greeting::greet();
+}
diff --git a/src/greeting.rs b/src/greeting.rs
new file mode 100644
--- /dev/null
+++ b/src/greeting.rs
@@ -0,0 +1,3 @@
+pub fn greet() {
+    println!(\"Hello!\");
+}
diff --git a/src/unused.rs b/src/unused.rs
deleted file mode 100644
--- a/src/unused.rs
+++ /dev/null
@@ -1,2 +0,0 @@
-#[allow(dead_code)]
-fn unused() {}
";

struct ChangedFilesDemo {
    files: Vec<(DiffFile, Entity<DiffState>)>,
    open: HashSet<SharedString>,
}

impl ChangedFilesDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let files = DiffFile::parse(PATCH).expect("the patch is valid");
        Self {
            files: files
                .into_iter()
                .map(|file| (file.clone(), cx.new(|cx| DiffState::new([file], cx))))
                .collect(),
            open: HashSet::from(["src/main.rs".into()]),
        }
    }

    /// There is no repository here, so keeping and undoing look the same.
    fn take(&mut self, path: &SharedString, cx: &mut Context<Self>) {
        self.files.retain(|(file, _)| file.path() != path);
        cx.notify();
    }

    fn take_all(&mut self, cx: &mut Context<Self>) {
        self.files.clear();
        cx.notify();
    }
}

impl Render for ChangedFilesDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // snippet:start
        let files = self.files.iter().map(|(file, diff)| {
            ChangedFile::from(file)
                .open(self.open.contains(file.path()))
                .child(
                    div()
                        .h(px(152.))
                        .child(Diff::new(diff).header_visible(false)),
                )
        });
        let changes = ChangedFiles::new("changes")
            .files(files)
            .on_toggle(cx.listener(|this, path: &SharedString, _, cx| {
                if !this.open.remove(path) {
                    this.open.insert(path.clone());
                }
                cx.notify();
            }))
            .on_keep(cx.listener(|this, path: &SharedString, _, cx| this.take(path, cx)))
            .on_undo(cx.listener(|this, path: &SharedString, _, cx| this.take(path, cx)))
            .on_keep_all(cx.listener(|this, _, _, cx| this.take_all(cx)))
            .on_undo_all(cx.listener(|this, _, _, cx| this.take_all(cx)));
        // snippet:end

        div()
            .id("changed-files-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .p_5()
            .child(v_flex().w_full().items_start().gap_3().child(changes).when(
                self.files.is_empty(),
                |this| {
                    this.child(
                        Button::new("start-again")
                            .outline()
                            .small()
                            .label("Start again")
                            .on_click(cx.listener(|this, _, _, cx| {
                                *this = Self::new(cx);
                                cx.notify();
                            })),
                    )
                },
            ))
    }
}

pub fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(ChangedFilesDemo::new).into()
}
