use std::rc::Rc;

use gpui_kit::{
    Anchor, App, ElementId, IntoElement, RenderOnce, SharedString, Styled as _, Window,
    component::{
        Disableable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    rems,
};

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A small menu for a setting of the next prompt, such as the model or how much
/// effort it should make. Add it to a [`PromptInput`](crate::PromptInput) as a
/// child.
///
/// It shows the options you pass, so when only some models support a setting,
/// pass the options of the selected model or leave the picker out.
///
/// ```no_run
/// # use gpui_kit_ai::{PromptPicker, PromptPickerOption};
/// PromptPicker::new("effort", "Effort")
///     .options([
///         PromptPickerOption::new("low", "Low"),
///         PromptPickerOption::new("high", "High"),
///     ])
///     .selected("high")
///     .on_select(|id, _, _| println!("{id}"));
/// ```
#[derive(IntoElement)]
pub struct PromptPicker {
    id: ElementId,
    label: SharedString,
    options: Vec<PromptPickerOption>,
    selected: Option<SharedString>,
    on_select: Option<SelectHandler>,
}

/// One of the options a [`PromptPicker`] offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptPickerOption {
    id: SharedString,
    label: SharedString,
}

impl PromptPickerOption {
    /// Creates an option. `id` is what [`PromptPicker::on_select`] receives.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

impl PromptPicker {
    /// Creates a picker without options. `label` names the setting.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: Vec::new(),
            selected: None,
            on_select: None,
        }
    }

    /// Adds an option.
    pub fn option(mut self, option: PromptPickerOption) -> Self {
        self.options.push(option);
        self
    }

    /// Adds several options.
    pub fn options(mut self, options: impl IntoIterator<Item = PromptPickerOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Sets the id of the option in use. Without one, or if there is no such
    /// option, the picker shows its label.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Runs with the id of the option the user picked.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PromptPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            options,
            selected,
            on_select,
        } = self;
        let current = options
            .iter()
            .find(|option| Some(&option.id) == selected.as_ref())
            .map(|option| option.label.clone());
        let name = match &current {
            Some(current) => format!("{label}: {current}").into(),
            None => label.clone(),
        };
        Button::new(id)
            .ghost()
            .small()
            .compact()
            // Lines the text, not the invisible edge, up with the prompt.
            .ml(rems(-0.375))
            // The menu around the button does not shrink, so `max_w_full` would
            // not keep a long name inside a narrow window.
            .max_w(rems(12.))
            .label(current.unwrap_or_else(|| label.clone()))
            .accessibility_label(name)
            .dropdown_caret(true)
            .disabled(options.is_empty() || on_select.is_none())
            // Prompts are usually written at the bottom of the window.
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                let menu = menu
                    .accessibility_label(label.clone())
                    .label(label.clone())
                    .scrollable(true);
                options.iter().fold(menu, |menu, option| {
                    let id = option.id.clone();
                    let on_select = on_select.clone();
                    menu.item(
                        PopupMenuItem::new(option.label.clone())
                            .checked(Some(&id) == selected.as_ref())
                            .on_click(move |_, window, cx| {
                                if let Some(on_select) = &on_select {
                                    on_select(&id, window, cx);
                                }
                            }),
                    )
                })
            })
    }
}
