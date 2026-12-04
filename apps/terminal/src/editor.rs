//! A text field: the writing editor, and the check-in's answers.
//!
//! Keys are mapped here rather than with the text area's own shortcuts, so Control-C and
//! Control-Q still quit and no Option shortcut takes a character that a French keyboard types
//! with Option. Word moves and deletions follow what terminals send: Control or Option with the
//! arrows and Backspace, Control-W, and Escape followed by b or f, which many macOS terminals
//! send for Option-← and Option-→.
//!
//! The text area edits and lays out the rows, but `diary` draws them: the text area measures
//! each character on its own, so it counts ❤️ (U+2764 U+FE0F) as one cell where terminals draw
//! two, and it would cut such a row at the field's edge.

use ratatui::{
    buffer::{Buffer, CellWidth},
    crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};
use ratatui_textarea::{CursorMove, DataCursor, TextArea, WrapMode};
use std::cell::Cell;
use unicode_segmentation::UnicodeSegmentation;

/// Edits that undo and redo remember.
const HISTORY: usize = 10_000;

/// Columns of a tab stop.
const TAB: u8 = 2;

/// How many times one drawing may wrap the text narrower to keep every row on screen.
const FITTING_ROUNDS: usize = 6;

/// What a key did in the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The field does not use the key; the caller may.
    Ignored,
    /// The caret moved; the text is the same.
    Moved,
    /// The text changed.
    Changed,
}

/// A text field.
pub struct Editor {
    area: TextArea<'static>,
    /// Shown, in italics, while the field is empty.
    placeholder: &'static str,
    /// One line of text: Enter, Tab, ↑, ↓, Page Up and Page Down are left to the caller, and a
    /// pasted line break becomes a space.
    single_line: bool,
    /// Columns the text is wrapped short of the field's width, and the width they were found
    /// for; see `render`.
    narrowing: Cell<(u16, u16)>,
}

impl Editor {
    /// A field holding `text`, with the caret at its end.
    pub fn new(text: &str) -> Self {
        let mut area = TextArea::new(text.split('\n').map(str::to_owned).collect());
        area.set_wrap_mode(WrapMode::WordOrGlyph);
        area.set_tab_length(TAB);
        area.set_max_histories(HISTORY);
        area.set_cursor_line_style(Style::default());
        // The terminal's own cursor marks the caret, where input methods also place their
        // candidates.
        area.set_cursor_style(Style::default());
        area.move_cursor(CursorMove::Bottom);
        area.move_cursor(CursorMove::End);
        Self {
            area,
            placeholder: "",
            single_line: false,
            narrowing: Cell::new((0, 0)),
        }
    }

    /// A field for one line of text.
    pub fn single_line(text: &str) -> Self {
        Self {
            single_line: true,
            ..Self::new(text)
        }
    }

    #[must_use]
    pub fn with_placeholder(self, placeholder: &'static str) -> Self {
        Self {
            placeholder,
            ..self
        }
    }

    pub fn text(&self) -> String {
        self.area.lines().join("\n")
    }

    /// The caret's row and column in the drawn field, once it has been drawn.
    ///
    /// The text area measures each character on its own, so it counts a joined emoji such as
    /// 👩‍💻 as two glyphs and ❤️ as one cell. The column is therefore measured again over what
    /// is drawn: the graphemes from the start of the caret's row. After a row that fills the
    /// field, the column is the field's width.
    pub fn caret(&self) -> (usize, usize) {
        let screen = self.area.screen_cursor();
        let row = screen
            .row
            .saturating_sub(usize::from(self.area.scroll_offset().0));
        let DataCursor(line, offset) = self.area.cursor();
        let DataCursor(start_line, start) = self.area.screen_to_data(screen.row, 0);
        let Some(text) = self
            .area
            .lines()
            .get(line)
            .filter(|_| start_line == line && start <= offset)
        else {
            return (row, screen.col);
        };
        let begin = byte_offset(text, start);
        let end = begin + byte_offset(&text[begin..], offset - start);
        (row, drawn_width(&expand_tabs(&text[begin..end])))
    }

    /// Applies an editing key. Keys the field does not use, such as Escape or Control-S, are
    /// left to the caller.
    pub fn input(&mut self, key: KeyEvent) -> Outcome {
        if key.kind == KeyEventKind::Release {
            return Outcome::Ignored;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let single_line = self.single_line;
        let changed = match key.code {
            // Control-Shift-Z arrives with Shift only from terminals that report it (CSI u);
            // Terminal.app, and iTerm2 as it ships, send it as Control-Z, which undoes. Control-Y
            // is the redo key that always arrives.
            KeyCode::Char('z') if control && shift => self.area.redo(),
            KeyCode::Char('Z') if control => self.area.redo(),
            KeyCode::Char('z') if control => self.area.undo(),
            KeyCode::Char('y') if control => self.area.redo(),
            // Terminals set to send Control-H for Backspace.
            KeyCode::Char('h') if control => self.area.delete_char(),
            KeyCode::Char('w') if control => self.area.delete_word(),
            KeyCode::Char(_) if control => return Outcome::Ignored,
            KeyCode::Char('b') if alt => self.moved(CursorMove::WordBack),
            KeyCode::Char('f') if alt => self.moved(CursorMove::WordForward),
            KeyCode::Char(character) if character.is_control() => return Outcome::Ignored,
            KeyCode::Char(character) => {
                self.area.insert_char(character);
                true
            }
            KeyCode::Enter
            | KeyCode::Tab
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::PageUp
            | KeyCode::PageDown
                if single_line =>
            {
                return Outcome::Ignored;
            }
            KeyCode::Enter => {
                self.area.insert_newline();
                true
            }
            KeyCode::Tab => self.area.insert_tab(),
            KeyCode::Backspace if control || alt => self.area.delete_word(),
            KeyCode::Backspace => self.area.delete_char(),
            KeyCode::Delete if control || alt => self.area.delete_next_word(),
            KeyCode::Delete => self.area.delete_next_char(),
            KeyCode::Left if control || alt => self.moved(CursorMove::WordBack),
            KeyCode::Right if control || alt => self.moved(CursorMove::WordForward),
            KeyCode::Left => self.moved(CursorMove::Back),
            KeyCode::Right => self.moved(CursorMove::Forward),
            KeyCode::Up => self.moved(CursorMove::Up),
            KeyCode::Down => self.moved(CursorMove::Down),
            KeyCode::Home if control => self.moved(CursorMove::Top),
            KeyCode::End if control => self.moved(CursorMove::Bottom),
            KeyCode::Home => self.moved(CursorMove::Head),
            KeyCode::End => self.moved(CursorMove::End),
            KeyCode::PageUp => {
                for _ in 0..10 {
                    self.area.move_cursor(CursorMove::Up);
                }
                false
            }
            KeyCode::PageDown => {
                for _ in 0..10 {
                    self.area.move_cursor(CursorMove::Down);
                }
                false
            }
            _ => return Outcome::Ignored,
        };
        if changed {
            Outcome::Changed
        } else {
            Outcome::Moved
        }
    }

    /// Inserts pasted text as typed; returns whether the text changed. Line endings become line
    /// breaks, or spaces in a one-line field; other control characters, which could change the
    /// terminal's state when drawn, are left out.
    pub fn paste(&mut self, text: &str) -> bool {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let text: String = if self.single_line {
            text.replace('\n', " ")
        } else {
            text
        }
        .chars()
        .filter(|character| !is_hidden_control(*character))
        .collect();
        self.area.insert_str(text)
    }

    fn moved(&mut self, movement: CursorMove) -> bool {
        self.area.move_cursor(movement);
        false
    }

    /// The text of the rows on screen, from the top of the field as last laid out, with tabs as
    /// spaces.
    fn rows(&self, height: u16) -> Vec<String> {
        let lines = self.area.lines();
        let top = usize::from(self.area.scroll_offset().0);
        let mut rows = Vec::new();
        let mut previous = None;
        // Where the last row ended within its line, as a character and a byte offset, so that a
        // long paragraph is not walked again from its start for every row.
        let mut ended: Option<(usize, usize, usize)> = None;
        for row in top..top + usize::from(height) {
            let start = self.area.screen_to_data(row, 0);
            // A row past the text resolves to the last one.
            if previous == Some(start) {
                break;
            }
            previous = Some(start);
            let DataCursor(line, from) = start;
            let Some(text) = lines.get(line) else {
                break;
            };
            let begin = match ended {
                Some((known_line, character, byte)) if known_line == line && character <= from => {
                    byte + byte_offset(&text[byte..], from - character)
                }
                _ => byte_offset(text, from),
            };
            let DataCursor(next_line, next) = self.area.screen_to_data(row + 1, 0);
            let end = if next_line == line && next > from {
                let end = begin + byte_offset(&text[begin..], next - from);
                ended = Some((line, next, end));
                end
            } else {
                ended = None;
                text.len()
            };
            rows.push(expand_tabs(&text[begin..end]));
        }
        rows
    }

    /// The width the text is wrapped to within a field `full` columns wide.
    fn wrap_width(&self, full: u16) -> u16 {
        let (narrowing, measured) = self.narrowing.get();
        if measured == full {
            full.saturating_sub(narrowing)
        } else {
            self.narrowing.set((0, full));
            full
        }
    }

    /// Wraps the text narrower when its widest row on screen is drawn wider than `full`
    /// columns, giving up at most half the width; returns whether it did.
    fn narrow(&self, widest: usize, full: u16) -> bool {
        let (narrowing, _) = self.narrowing.get();
        let over = u16::try_from(widest.saturating_sub(usize::from(full))).unwrap_or(u16::MAX);
        let wanted = narrowing.saturating_add(over).min(full / 2);
        if over == 0 || wanted == narrowing {
            return false;
        }
        self.narrowing.set((wanted, full));
        true
    }
}

impl Widget for &Editor {
    /// Draws the rows as ratatui measures them, which is how terminals draw them. When a row on
    /// screen would reach past the field's edge, because the text area measured it narrower,
    /// the text is wrapped short of the edge. That width stays while the field is open at this
    /// size, so rows do not move back and forth as the person types or scrolls.
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let mut rows = Vec::new();
        for _ in 0..FITTING_ROUNDS {
            let wrapped = Rect {
                width: self.wrap_width(area.width),
                ..area
            };
            // Drawing the text area lays out its rows and scrolls them to the caret.
            (&self.area).render(wrapped, &mut Buffer::empty(wrapped));
            rows = self.rows(area.height);
            let widest = rows
                .iter()
                .map(|row| drawn_width(row.trim_end()))
                .max()
                .unwrap_or(0);
            if !self.narrow(widest, area.width) {
                break;
            }
        }
        let width = usize::from(area.width);
        if self.area.is_empty() {
            // One blank cell for the caret, then the hint.
            buffer.set_stringn(
                area.x.saturating_add(1),
                area.y,
                self.placeholder,
                width.saturating_sub(1),
                Style::default().add_modifier(Modifier::ITALIC),
            );
            return;
        }
        for (y, row) in (area.y..area.bottom()).zip(rows) {
            buffer.set_stringn(area.x, y, row, width, Style::default());
        }
    }
}

/// The cells ratatui and terminals draw `text` in: grapheme by grapheme, without control
/// characters.
pub fn drawn_width(text: &str) -> usize {
    text.graphemes(true)
        .filter(|grapheme| !grapheme.contains(char::is_control))
        .map(|grapheme| usize::from(grapheme.cell_width()))
        .sum()
}

/// The byte offset of the character `characters` into `text`, or its length.
fn byte_offset(text: &str, characters: usize) -> usize {
    text.char_indices()
        .nth(characters)
        .map_or(text.len(), |(offset, _)| offset)
}

/// `text` with each tab replaced by the spaces up to the next tab stop.
fn expand_tabs(text: &str) -> String {
    if !text.contains('\t') {
        return text.to_owned();
    }
    let mut expanded = String::new();
    let mut column = 0;
    for grapheme in text.graphemes(true) {
        if grapheme == "\t" {
            let spaces = usize::from(TAB) - column % usize::from(TAB);
            expanded.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            expanded.push_str(grapheme);
            column += drawn_width(grapheme);
        }
    }
    expanded
}

/// A control character other than a line break or a tab: a field could not show it.
pub fn is_hidden_control(character: char) -> bool {
    character.is_control() && character != '\n' && character != '\t'
}

#[cfg(test)]
mod tests {
    use super::{Editor, Outcome};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn a_one_line_field_leaves_line_and_page_keys_to_the_caller() {
        let mut field = Editor::single_line("Calm");
        for code in [
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::PageUp,
            KeyCode::PageDown,
        ] {
            assert_eq!(field.input(key(code)), Outcome::Ignored, "{code:?}");
        }
        assert_eq!(field.input(key(KeyCode::Left)), Outcome::Moved);
        assert_eq!(field.input(key(KeyCode::Char('s'))), Outcome::Changed);
        assert_eq!(field.text(), "Calsm");
        assert!(field.paste("one\r\ntwo\nthree\u{7}"));
        assert_eq!(field.text(), "Calsone two threem");
    }

    #[test]
    fn a_text_field_takes_line_breaks_and_tabs() {
        let mut field = Editor::new("");
        for code in [KeyCode::Char('a'), KeyCode::Enter, KeyCode::Tab] {
            assert_eq!(field.input(key(code)), Outcome::Changed);
        }
        // A tab is typed as spaces to the next tab stop.
        assert_eq!(field.text(), "a\n  ");
        assert_eq!(field.input(key(KeyCode::Esc)), Outcome::Ignored);
    }
}
