use gpui_kit::{
    App, ElementId, FontStyle, FontWeight, HighlightStyle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledText, TestSupportExt as _, UnderlineStyle,
    Window,
    component::{
        ActiveTheme as _, Theme, clipboard::Clipboard, h_flex, scroll::ScrollableElement as _,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, rems, rgb,
};

use crate::ansi::{Color, Output, Style, StyledString, plain_text};

/// Enough to see what went wrong, and little enough to draw on every frame.
const MAX_LINES: usize = 500;
const MAX_COLUMNS: usize = 2000;

/// A command, what it printed and how it ended.
///
/// Pass everything the command has printed so far, including its ANSI escape
/// codes. Colors and text styles are shown, and lines can overwrite themselves
/// as progress bars do. Other codes, such as moving to another line, are
/// dropped, so full-screen programs do not look right.
///
/// Only the end of long output is shown, but the copy button copies all of it.
/// The view follows new output unless the user has scrolled up.
///
/// Nothing is read out when the output changes. Put it in a
/// [`ToolCall`](crate::ToolCall), which announces how the command ended.
///
/// ```no_run
/// # use gpui_kit_ai::TerminalOutput;
/// TerminalOutput::new("tests", "\x1b[31mFAILED\x1b[0m greeting\n")
///     .command("cargo test")
///     .exit_code(101);
/// ```
#[derive(IntoElement)]
pub struct TerminalOutput {
    id: ElementId,
    output: SharedString,
    command: Option<SharedString>,
    exit_code: Option<i32>,
}

impl TerminalOutput {
    /// Shows `output`, which is everything printed so far.
    pub fn new(id: impl Into<ElementId>, output: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            output: output.into(),
            command: None,
            exit_code: None,
        }
    }

    /// Shows the command above its output.
    pub fn command(mut self, command: impl Into<SharedString>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Shows how the command ended. Leave it out while the command runs.
    pub fn exit_code(mut self, exit_code: i32) -> Self {
        self.exit_code = Some(exit_code);
        self
    }
}

/// What is kept between frames, so that only new output has to be read.
struct Reader {
    read: SharedString,
    output: Output,
    text: SharedString,
    styles: Vec<(std::ops::Range<usize>, Style)>,
    scroll: ScrollHandle,
}

impl Reader {
    fn new() -> Self {
        Self {
            read: SharedString::default(),
            output: Output::new(MAX_LINES, MAX_COLUMNS),
            text: SharedString::default(),
            styles: Vec::new(),
            scroll: ScrollHandle::new(),
        }
    }

    fn read(&mut self, output: &SharedString) {
        if self.read != *output {
            match output.strip_prefix(self.read.as_ref()) {
                Some(new) => self.output.write(new),
                None => {
                    *self = Self::new();
                    self.output.write(output);
                }
            }
            let StyledString { text, styles } = self.output.text();
            self.text = text.into();
            self.styles = styles;
            self.read = output.clone();
        }
        // This is where the last frame ended, before the output grew.
        if self.scroll.offset().y <= -self.scroll.max_offset().y {
            self.scroll.scroll_to_bottom();
        }
    }
}

impl RenderOnce for TerminalOutput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            output,
            command,
            exit_code,
        } = self;
        let reader = window.use_keyed_state(id.clone(), cx, |_, _| Reader::new());
        reader.update(cx, |reader, _| reader.read(&output));
        let Reader {
            output: read,
            text,
            styles,
            scroll,
            ..
        } = reader.read(cx);

        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let name = match &command {
            Some(command) => format!("Output of {command}"),
            None => "Output".into(),
        };
        let title = match command {
            Some(command) => div()
                .id("command")
                .role(Role::Label)
                .aria_value(command.clone())
                .font_family(theme.mono_font_family.clone())
                .child(format!("$ {command}")),
            None => div().id("title").text_color(muted).child("Output"),
        };
        let exit_code = exit_code.map(|code| {
            let text = SharedString::from(format!("Exit code {code}"));
            div()
                .id("exit-code")
                .role(Role::Label)
                .aria_value(text.clone())
                .flex_shrink_0()
                .text_color(if code == 0 { muted } else { theme.danger })
                .child(text)
        });
        let body = if text.is_empty() {
            exit_code.is_some().then(|| {
                div()
                    .text_color(muted)
                    .child("No output")
                    .into_any_element()
            })
        } else {
            let highlights = styles
                .iter()
                .map(|(range, style)| (range.clone(), highlight(*style, theme)));
            Some(
                div()
                    .id("output")
                    .test_support()
                    .role(Role::Label)
                    .aria_value(text.clone())
                    .font_family(theme.mono_font_family.clone())
                    .child(StyledText::new(text.clone()).with_highlights(highlights))
                    .into_any_element(),
            )
        };
        let hidden = match read.hidden_lines() {
            0 => None,
            1 => Some("1 earlier line is hidden".to_owned()),
            lines => Some(format!("{lines} earlier lines are hidden")),
        };

        v_flex()
            .id(id)
            .test_support()
            .role(Role::Group)
            .aria_label(name)
            .w_full()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .text_xs()
            .child(
                h_flex()
                    .items_start()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .child(title.flex_1().min_w_0())
                    .children(exit_code)
                    .when(!output.is_empty(), |this| {
                        this.child(
                            div().flex_shrink_0().child(
                                Clipboard::new("copy")
                                    .accessibility_label("Copy output")
                                    .value_fn(move |_, _| plain_text(&output).into()),
                            ),
                        )
                    }),
            )
            .when_some(body, |this, body| {
                this.child(
                    div()
                        .relative()
                        .w_full()
                        .border_t_1()
                        .border_color(theme.border)
                        .child(
                            v_flex()
                                .id("scroll")
                                .test_support()
                                .max_h(rems(20.))
                                .px_3()
                                .py_2()
                                .gap_2()
                                .overflow_y_scroll()
                                .track_scroll(scroll)
                                .children(hidden.map(|text| {
                                    div()
                                        .id("hidden")
                                        .role(Role::Label)
                                        .aria_value(text.clone())
                                        .text_color(muted)
                                        .child(text)
                                }))
                                .child(body),
                        )
                        .vertical_scrollbar(scroll),
                )
            })
    }
}

fn highlight(style: Style, theme: &Theme) -> HighlightStyle {
    let mut foreground = style.foreground.map(|color| foreground(color, theme));
    let mut background = style.background.map(|color| background(color, theme));
    if style.inverse {
        (foreground, background) = (
            Some(background.unwrap_or(theme.background)),
            Some(foreground.unwrap_or(theme.foreground)),
        );
    }
    HighlightStyle {
        color: foreground,
        background_color: background,
        font_weight: style.bold.then_some(FontWeight::BOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            ..UnderlineStyle::default()
        }),
        fade_out: style.dim.then_some(0.4),
        ..HighlightStyle::default()
    }
}

/// Black and white would be invisible in some themes, so they become the color
/// that text normally has.
fn foreground(color: Color, theme: &Theme) -> Hsla {
    match color {
        Color::Standard(8) => theme.muted_foreground,
        _ => shared_color(color, theme).unwrap_or(theme.foreground),
    }
}

fn background(color: Color, theme: &Theme) -> Hsla {
    shared_color(color, theme).unwrap_or(theme.muted)
}

/// Bright colors look like the normal ones, as themes only have one shade that
/// is easy to read.
fn shared_color(color: Color, theme: &Theme) -> Option<Hsla> {
    Some(match color {
        Color::Standard(1 | 9) => theme.red,
        Color::Standard(2 | 10) => theme.green,
        Color::Standard(3 | 11) => theme.yellow,
        Color::Standard(4 | 12) => theme.blue,
        Color::Standard(5 | 13) => theme.magenta,
        Color::Standard(6 | 14) => theme.cyan,
        Color::Standard(_) => return None,
        Color::Rgb(r, g, b) => rgb(u32::from_be_bytes([0, r, g, b])).into(),
    })
}
