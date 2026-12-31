use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::{Disableable as _, Sizable as _, button::Button, h_flex},
    div,
    prelude::FluentBuilder as _,
};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Prompts the user can pick instead of writing one, for a new conversation or
/// after an answer.
///
/// Put it above a [`PromptInput`](crate::PromptInput). What happens to the
/// picked prompt is up to you: let the user change it first with
/// [`PromptInputState::edit`](crate::PromptInputState::edit), or send it right
/// away.
///
/// ```no_run
/// # use gpui_kit_ai::Suggestions;
/// Suggestions::new("suggestions")
///     .suggestions(["Explain this project", "Find a bug"])
///     .on_select(|text, _, _| println!("{text}"));
/// ```
#[derive(IntoElement)]
pub struct Suggestions {
    id: ElementId,
    suggestions: Vec<SharedString>,
    on_select: Option<SelectHandler>,
}

impl Suggestions {
    /// Creates an empty element, which takes up no room.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            suggestions: Vec::new(),
            on_select: None,
        }
    }

    /// Adds a prompt.
    pub fn suggestion(mut self, text: impl Into<SharedString>) -> Self {
        self.suggestions.push(text.into());
        self
    }

    /// Adds several prompts.
    pub fn suggestions(
        mut self,
        suggestions: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.suggestions
            .extend(suggestions.into_iter().map(Into::into));
        self
    }

    /// Runs with the text of the prompt the user picked. Without it, the
    /// prompts are disabled.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Suggestions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            suggestions,
            on_select,
        } = self;
        let row = h_flex().id(id).test_support();
        if suggestions.is_empty() {
            // Out of the layout, so that a column with a gap has no extra gap.
            return row.absolute().size_0();
        }
        row.role(Role::Group)
            .aria_label("Suggestions")
            .w_full()
            .flex_wrap()
            .gap_2()
            .children(suggestions.into_iter().enumerate().map(|(index, text)| {
                Button::new(("suggestion", index))
                    .outline()
                    .small()
                    // A long prompt wraps, so that the user can read all of
                    // what they are about to ask.
                    .h_auto()
                    .min_h_6()
                    .py_0p5()
                    .max_w_full()
                    .accessibility_label(text.clone())
                    .child(div().min_w_0().whitespace_normal().child(text.clone()))
                    .disabled(on_select.is_none())
                    .when_some(on_select.clone(), |this, on_select| {
                        this.on_click(move |_, window, cx| on_select(&text, window, cx))
                    })
            }))
    }
}
