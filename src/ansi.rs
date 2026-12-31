//! Turns what a command wrote to a terminal into styled text.
//!
//! This is not a terminal: it keeps lines and their styles, and lets a line
//! overwrite itself as progress bars do. Everything else is dropped.

use std::{collections::VecDeque, ops::Range};

use anstyle_parse::{Params, Parser, Perform};

/// How a piece of text looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Style {
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Color {
    /// One of the 16 standard colors, which look different in every terminal.
    Standard(u8),
    Rgb(u8, u8, u8),
}

impl Color {
    fn from_palette(index: u8) -> Self {
        match index {
            0..=15 => Self::Standard(index),
            16..=231 => {
                let index = index - 16;
                let level = |step: u8| if step == 0 { 0 } else { 55 + step * 40 };
                Self::Rgb(level(index / 36), level(index / 6 % 6), level(index % 6))
            }
            232.. => {
                let gray = 8 + (index - 232) * 10;
                Self::Rgb(gray, gray, gray)
            }
        }
    }
}

/// Text and the styles of its parts, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StyledString {
    pub text: String,
    pub styles: Vec<(Range<usize>, Style)>,
}

impl StyledString {
    fn push(&mut self, character: char, style: Style) {
        let start = self.text.len();
        self.text.push(character);
        self.add_style(start..self.text.len(), style);
    }

    fn append(&mut self, other: &Self) {
        let offset = self.text.len();
        self.text.push_str(&other.text);
        for (range, style) in &other.styles {
            self.add_style(range.start + offset..range.end + offset, *style);
        }
    }

    fn add_style(&mut self, range: Range<usize>, style: Style) {
        if style == Style::default() {
            return;
        }
        match self.styles.last_mut() {
            Some((last, last_style)) if last.end == range.start && *last_style == style => {
                last.end = range.end;
            }
            _ => self.styles.push((range, style)),
        }
    }
}

/// Reads output as it arrives and keeps the end of it.
pub(crate) struct Output {
    parser: Parser,
    screen: Screen,
}

struct Screen {
    max_lines: usize,
    max_columns: usize,
    lines: VecDeque<StyledString>,
    hidden_lines: usize,
    /// The line being written, which can still change.
    line: Vec<(char, Style)>,
    /// Whether the end of `line` is missing because it was too long.
    cut: bool,
    column: usize,
    style: Style,
}

impl Output {
    /// Keeps the last `max_lines` finished lines and the first `max_columns`
    /// characters of each, so that no output is too large to draw.
    pub fn new(max_lines: usize, max_columns: usize) -> Self {
        Self {
            parser: Parser::default(),
            screen: Screen {
                max_lines,
                max_columns,
                lines: VecDeque::new(),
                hidden_lines: 0,
                line: Vec::new(),
                cut: false,
                column: 0,
                style: Style::default(),
            },
        }
    }

    pub fn write(&mut self, output: &str) {
        for byte in output.bytes() {
            self.parser.advance(&mut self.screen, byte);
        }
    }

    /// The lines that were kept, and the one being written.
    pub fn text(&self) -> StyledString {
        let mut text = StyledString::default();
        for line in &self.screen.lines {
            text.append(line);
            text.text.push('\n');
        }
        text.append(&self.screen.current_line());
        // The end of the last line does not start another one.
        if text.text.ends_with('\n') {
            text.text.pop();
        }
        text
    }

    /// How many lines came before the ones that were kept.
    pub fn hidden_lines(&self) -> usize {
        self.screen.hidden_lines
    }
}

/// All of `output`, as it would look without styles.
pub(crate) fn plain_text(output: &str) -> String {
    let mut all = Output::new(usize::MAX, usize::MAX);
    all.write(output);
    all.text().text
}

impl Screen {
    fn current_line(&self) -> StyledString {
        let mut line = StyledString::default();
        for (character, style) in &self.line {
            line.push(*character, *style);
        }
        if self.cut {
            line.push('…', Style::default());
        }
        line
    }

    fn finish_line(&mut self) {
        self.lines.push_back(self.current_line());
        if self.lines.len() > self.max_lines {
            self.lines.pop_front();
            self.hidden_lines += 1;
        }
        self.line.clear();
        self.cut = false;
        self.column = 0;
    }

    /// `mode` is 0 for the rest of the line, 1 for its start and 2 for all.
    fn erase_line(&mut self, mode: u16) {
        match mode {
            0 => {
                self.line.truncate(self.column);
                self.cut = false;
            }
            1 => {
                for cell in self.line.iter_mut().take(self.column.saturating_add(1)) {
                    *cell = (' ', Style::default());
                }
            }
            2 => {
                self.line.clear();
                self.cut = false;
            }
            _ => {}
        }
    }

    fn set_style(&mut self, params: &Params) {
        let mut params = params.iter();
        while let Some(param) = params.next() {
            let style = &mut self.style;
            match *param {
                [] | [0] => *style = Style::default(),
                [1] => style.bold = true,
                [2] => style.dim = true,
                [3] => style.italic = true,
                [4] => style.underline = true,
                // Curly and other fancy underlines.
                [4, kind] => style.underline = kind != 0,
                [7] => style.inverse = true,
                [22] => (style.bold, style.dim) = (false, false),
                [23] => style.italic = false,
                [24] => style.underline = false,
                [27] => style.inverse = false,
                [code @ 30..=37] => style.foreground = Some(Color::Standard(code as u8 - 30)),
                [39] => style.foreground = None,
                [code @ 40..=47] => style.background = Some(Color::Standard(code as u8 - 40)),
                [49] => style.background = None,
                [code @ 90..=97] => style.foreground = Some(Color::Standard(code as u8 - 82)),
                [code @ 100..=107] => style.background = Some(Color::Standard(code as u8 - 92)),
                [target @ (38 | 48 | 58), ref rest @ ..] => {
                    let color = if rest.is_empty() {
                        // 38;5;1: the color is in the parameters that follow.
                        let mut next = || params.next().and_then(|param| param.first().copied());
                        match next() {
                            Some(5) => next().and_then(palette_color),
                            Some(2) => rgb_color(next(), next(), next()),
                            _ => None,
                        }
                    } else {
                        // 38:5:1: the color is part of this parameter.
                        match *rest {
                            [5, index] => palette_color(index),
                            [2, r, g, b] | [2, _, r, g, b, ..] => {
                                rgb_color(Some(r), Some(g), Some(b))
                            }
                            _ => None,
                        }
                    };
                    match target {
                        38 => style.foreground = color.or(style.foreground),
                        48 => style.background = color.or(style.background),
                        // The color of the underline is not supported.
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
}

fn palette_color(index: u16) -> Option<Color> {
    u8::try_from(index).ok().map(Color::from_palette)
}

fn rgb_color(r: Option<u16>, g: Option<u16>, b: Option<u16>) -> Option<Color> {
    let level = |level: Option<u16>| u8::try_from(level?).ok();
    Some(Color::Rgb(level(r)?, level(g)?, level(b)?))
}

impl Perform for Screen {
    fn print(&mut self, character: char) {
        if self.column >= self.max_columns {
            self.cut = true;
            return;
        }
        if self.column > self.line.len() {
            self.line.resize(self.column, (' ', Style::default()));
        }
        let cell = (character, self.style);
        match self.line.get_mut(self.column) {
            Some(old) => *old = cell,
            None => self.line.push(cell),
        }
        self.column += 1;
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.finish_line(),
            b'\r' => self.column = 0,
            // Backspace
            0x08 => self.column = self.column.saturating_sub(1),
            b'\t' => self.column = (self.column / 8 + 1) * 8,
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _: bool, action: u8) {
        // Private sequences reuse the same letters for other things.
        if !intermediates.is_empty() {
            return;
        }
        let first = params
            .iter()
            .next()
            .and_then(|param| param.first().copied());
        match action {
            b'm' => self.set_style(params),
            b'K' => self.erase_line(first.unwrap_or(0)),
            // Moves to a column, which spinners use instead of a carriage return.
            b'G' => self.column = usize::from(first.unwrap_or(1).max(1)) - 1,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(output: &str) -> StyledString {
        let mut read = Output::new(100, 100);
        read.write(output);
        read.text()
    }

    /// The styled parts of `output` as (text, style).
    fn styles(output: &str) -> Vec<(String, Style)> {
        let read = read(output);
        let part =
            |(range, style): &(Range<usize>, Style)| (read.text[range.clone()].into(), *style);
        read.styles.iter().map(part).collect()
    }

    fn foreground(color: Color) -> Style {
        Style {
            foreground: Some(color),
            ..Style::default()
        }
    }

    #[test]
    fn plain_text_stays_as_it_is() {
        for text in ["", "one", "one\ntwo", "\n\none", "naïve 日本語 🎉"] {
            assert_eq!(read(text).text, text);
            assert_eq!(read(text).styles, []);
        }
        assert_eq!(read("one\n").text, "one", "no empty line at the end");
        assert_eq!(read("one\r\ntwo\r\n").text, "one\ntwo");
        assert_eq!(read("a\tb\n\tc").text, "a       b\n        c");
    }

    #[test]
    fn styles_apply_until_they_are_reset() {
        let red = foreground(Color::Standard(1));
        let bold = Style { bold: true, ..red };
        assert_eq!(
            styles("a \x1b[31mred \x1b[1mbold\x1b[22m red\x1b[0m b"),
            [
                ("red ".into(), red),
                ("bold".into(), bold),
                (" red".into(), red)
            ],
        );
        assert_eq!(
            styles("\x1b[31ma\nb\x1b[m c"),
            [("a".into(), red), ("b".into(), red)],
            "a style continues on the next line",
        );
        let all = Style {
            foreground: Some(Color::Standard(9)),
            background: Some(Color::Standard(10)),
            bold: true,
            dim: true,
            italic: true,
            underline: true,
            inverse: true,
        };
        assert_eq!(
            styles("\x1b[1;2;3;4;7;91;102mall\x1b[22;23;24;27;39;49mnone"),
            [("all".into(), all)],
        );
    }

    #[test]
    fn colors_can_be_written_in_several_ways() {
        for (code, color) in [
            ("38;5;1", Color::Standard(1)),
            ("38;5;16", Color::Rgb(0, 0, 0)),
            ("38;5;208", Color::Rgb(255, 135, 0)),
            ("38;5;231", Color::Rgb(255, 255, 255)),
            ("38;5;255", Color::Rgb(238, 238, 238)),
            ("38:5:208", Color::Rgb(255, 135, 0)),
            ("38;2;1;2;3", Color::Rgb(1, 2, 3)),
            ("38:2:1:2:3", Color::Rgb(1, 2, 3)),
            ("38:2::1:2:3", Color::Rgb(1, 2, 3)),
        ] {
            let output = format!("\x1b[{code}mx");
            assert_eq!(styles(&output), [("x".into(), foreground(color))], "{code}");
        }
        for code in ["38", "38;5", "38;5;256", "38;2;1;2", "58;5;1"] {
            assert_eq!(styles(&format!("\x1b[{code}mx")), [], "{code}");
        }
    }

    #[test]
    fn a_line_can_overwrite_itself() {
        for (output, text) in [
            ("10%\r20%\r100%\ndone", "100%\ndone"),
            ("long line\rshort", "shortline"),
            ("long line\r\x1b[Kshort", "short"),
            ("long line\x1b[2K\rshort", "short"),
            ("long line\x1b[2K\x1b[1Gshort", "short"),
            ("long line\x1b[5G\x1b[1Kx", "    xline"),
            ("|\x08/\x08-", "-"),
        ] {
            assert_eq!(read(output).text, text, "{output:?}");
        }
    }

    #[test]
    fn other_codes_are_dropped() {
        for output in [
            "\x1b[2Ja\x1b[3Ab\x07",
            "\x1b[?25la\x1b[?2004hb",
            "\x1b[>4;1mab",
            "\x1b]0;title\x07ab",
            "\x1b]8;;https://example.com\x1b\\ab\x1b]8;;\x1b\\",
            "\x1b]52;c;c2VjcmV0\x07ab",
            "ab\x1b[31",
        ] {
            assert_eq!(read(output).text, "ab", "{output:?}");
            assert_eq!(read(output).styles, [], "{output:?}");
        }
    }

    #[test]
    fn output_can_arrive_in_any_pieces() {
        let output = "a\x1b[38;5;208mé🎉\r\nb\x1b[0m\x1b]0;title\x07 10%\r20%\n";
        let mut pieces = Output::new(100, 100);
        for character in output.chars() {
            pieces.write(character.encode_utf8(&mut [0; 4]));
        }
        assert_eq!(pieces.text(), read(output));
    }

    #[test]
    fn only_the_end_of_long_output_is_kept() {
        let mut output = Output::new(2, 3);
        output.write("1\n2\n3\n12345\n");
        assert_eq!(output.text().text, "3\n123…");
        assert_eq!(output.hidden_lines(), 2);
        output.write("12345\r\x1b[Kab");
        assert_eq!(output.text().text, "3\n123…\nab");

        // A huge column must not allocate a huge line.
        output.write("\x1b[65535Gx");
        assert_eq!(output.text().text, "3\n123…\nab…");
    }

    #[test]
    fn copied_text_is_complete_and_has_no_codes() {
        let line = "x".repeat(5000);
        let output = format!("\x1b[32m{line}\x1b[0m\n").repeat(1000);
        assert_eq!(plain_text(&output), vec![line; 1000].join("\n"));
    }
}
