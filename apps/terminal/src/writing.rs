//! The writing editor: light Markdown text for one entry, with its save state.
//!
//! Keys are mapped here rather than with the text area's own shortcuts, so Control-C and
//! Control-Q still quit and no Option shortcut takes a character that a French keyboard types
//! with Option. Word moves and deletions follow what terminals send: Control or Option with the
//! arrows and Backspace, Control-W, and Escape followed by b or f, which many macOS terminals
//! send for Option-← and Option-→. The text is saved after a short quiet moment, when the
//! person leaves the editor, and on quit; a failed save keeps the text and says why until a
//! save succeeds.
//!
//! The text area edits and lays out the rows, but `diary` draws them: the text area measures
//! each character on its own, so it counts ❤️ (U+2764 U+FE0F) as one cell where terminals draw
//! two, and it would cut such a row at the editor's edge.

use chrono::{DateTime, TimeDelta, Utc};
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

/// Quiet time after the last edit before the text is saved.
pub const AUTOSAVE_DELAY: TimeDelta = TimeDelta::milliseconds(700);

/// What the empty editor shows.
pub const PLACEHOLDER: &str = "Write here. Light Markdown works: - lists, > quotes, **bold**.";

/// Edits that undo and redo remember.
const HISTORY: usize = 10_000;

/// Columns of a tab stop.
const TAB: u8 = 2;

/// How many times one drawing may wrap the text narrower to keep every row on screen.
const FITTING_ROUNDS: usize = 6;

/// Why the text could not be saved. The text stays in the editor in every case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFailure {
    /// Lists or quotations nested more deeply than the journal accepts.
    TooDeep,
    /// The saved entry changed or disappeared since it was opened.
    Conflict,
    /// The journal could not be written, for example on a full disk.
    Storage,
}

impl SaveFailure {
    pub fn message(self) -> &'static str {
        match self {
            Self::TooDeep => {
                "These lists or quotations are nested more deeply than your journal allows. Remove a level; your text is kept."
            }
            Self::Conflict => {
                "This entry changed since it was opened. Your text is kept; press Control-R to load the saved version instead."
            }
            Self::Storage => {
                "Your writing could not be saved. It is kept here; diary tries again when you save or leave."
            }
        }
    }
}

/// The editor of one entry's writing.
pub struct Writing {
    area: TextArea<'static>,
    /// The text as last saved, or as opened.
    saved: String,
    last_edit: Option<DateTime<Utc>>,
    failure: Option<SaveFailure>,
    /// Whether the text changed since the last failed save, so that a pause tries again.
    retry: bool,
    /// Columns the text is wrapped short of the editor's width, and the width they were found
    /// for; see `render`.
    narrowing: Cell<(u16, u16)>,
}

impl Writing {
    /// An editor holding `text`, with the caret at its end.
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
            saved: text.to_owned(),
            last_edit: None,
            failure: None,
            retry: false,
            narrowing: Cell::new((0, 0)),
        }
    }

    pub fn text(&self) -> String {
        self.area.lines().join("\n")
    }

    /// Whether the text differs from what was last saved.
    pub fn is_dirty(&self) -> bool {
        self.text() != self.saved
    }

    pub fn failure(&self) -> Option<SaveFailure> {
        self.failure
    }

    /// The caret's row and column in the drawn editor, once it has been drawn.
    ///
    /// The text area measures each character on its own, so it counts a joined emoji such as
    /// 👩‍💻 as two glyphs and ❤️ as one cell. The column is therefore measured again over what
    /// is drawn: the graphemes from the start of the caret's row. After a row that fills the
    /// editor, the column is the editor's width.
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

    /// Whether the text should be saved now: it changed, and the person stopped typing a
    /// moment ago. After a failure, only a new edit or an explicit save tries again; after a
    /// conflict, only an explicit save.
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        let retry = match self.failure {
            None => true,
            Some(SaveFailure::Conflict) => false,
            Some(_) => self.retry,
        };
        retry
            && self.is_dirty()
            && self
                .last_edit
                .is_some_and(|edited| now.signed_duration_since(edited) >= AUTOSAVE_DELAY)
    }

    pub fn mark_saved(&mut self, text: String) {
        self.saved = text;
        self.failure = None;
        self.retry = false;
    }

    /// Records a failed save. Its reason stays shown until a save succeeds, as on the desktop.
    pub fn mark_failed(&mut self, failure: SaveFailure) {
        self.failure = Some(failure);
        self.retry = false;
    }

    /// Applies an editing key; returns whether it was one. Keys the editor does not use, such
    /// as Escape or Control-S, are left to the caller.
    pub fn input(&mut self, key: KeyEvent, now: DateTime<Utc>) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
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
            KeyCode::Char(_) if control => return false,
            KeyCode::Char('b') if alt => self.moved(CursorMove::WordBack),
            KeyCode::Char('f') if alt => self.moved(CursorMove::WordForward),
            KeyCode::Char(character) if character.is_control() => return false,
            KeyCode::Char(character) => {
                self.area.insert_char(character);
                true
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
            _ => return false,
        };
        if changed {
            self.edited(now);
        }
        true
    }

    /// Inserts pasted text as typed. Line endings become line breaks; other control characters,
    /// which could change the terminal's state when drawn, are left out.
    pub fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        let text: String = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .chars()
            .filter(|character| !is_hidden_control(*character))
            .collect();
        if self.area.insert_str(text) {
            self.edited(now);
        }
    }

    fn moved(&mut self, movement: CursorMove) -> bool {
        self.area.move_cursor(movement);
        false
    }

    /// A new edit tries a failed save again once the person pauses, except after a conflict:
    /// saving again would meet the same newer revision, so its notice and Control-R stay.
    fn edited(&mut self, now: DateTime<Utc>) {
        self.last_edit = Some(now);
        self.retry = true;
    }

    /// The text of the rows on screen, from the top of the editor as last laid out, with tabs
    /// as spaces.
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

    /// The width the text is wrapped to within an editor `full` columns wide.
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

impl Widget for &Writing {
    /// Draws the rows as ratatui measures them, which is how terminals draw them. When a row on
    /// screen would reach past the editor's edge, because the text area measured it narrower,
    /// the text is wrapped short of the edge. That width stays while the editor is open at
    /// this size, so rows do not move back and forth as the person types or scrolls.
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
                PLACEHOLDER,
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
fn drawn_width(text: &str) -> usize {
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

/// A control character other than a line break or a tab: the editor could not show it.
pub fn is_hidden_control(character: char) -> bool {
    character.is_control() && character != '\n' && character != '\t'
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{AUTOSAVE_DELAY, SaveFailure, Writing};
    use chrono::{DateTime, Utc};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn now() -> DateTime<Utc> {
        "2026-12-04T09:00:00Z".parse().unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn control(character: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
    }

    fn type_text(writing: &mut Writing, text: &str) {
        for character in text.chars() {
            let code = if character == '\n' {
                KeyCode::Enter
            } else {
                KeyCode::Char(character)
            };
            writing.input(key(code), now());
        }
    }

    #[test]
    fn typing_continues_the_text_and_marks_it_unsaved() {
        let mut writing = Writing::new("Morning.");
        assert!(!writing.is_dirty());
        type_text(&mut writing, " Coffee.\n- é, ç, 🌿");
        assert_eq!(writing.text(), "Morning. Coffee.\n- é, ç, 🌿");
        assert!(writing.is_dirty());
    }

    #[test]
    fn undo_and_redo_use_control_z_and_control_y() {
        let mut writing = Writing::new("");
        type_text(&mut writing, "ab");
        writing.input(control('z'), now());
        assert_eq!(writing.text(), "a");
        writing.input(control('y'), now());
        assert_eq!(writing.text(), "ab");
    }

    /// Control-Shift-Z redoes only where the terminal reports Shift with Control (CSI u).
    /// Terminal.app, and iTerm2 as it ships, send it as Control-Z, which undoes.
    #[test]
    fn control_shift_z_redoes_only_where_the_terminal_reports_shift() {
        let mut writing = Writing::new("");
        type_text(&mut writing, "ab");
        writing.input(control('z'), now());
        let reported = KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        writing.input(reported, now());
        assert_eq!(writing.text(), "ab");
        // What most macOS terminals send for Control-Shift-Z.
        writing.input(control('z'), now());
        assert_eq!(writing.text(), "a");
    }

    /// Option-← and Option-→ arrive as Escape and b or f on many macOS terminals, Option with an
    /// arrow or Backspace as Alt, and Backspace as Control-H on some.
    #[test]
    fn word_keys_follow_what_terminals_send() {
        let alt = |code| KeyEvent::new(code, KeyModifiers::ALT);
        let mut writing = Writing::new("one two three");
        writing.input(alt(KeyCode::Char('b')), now());
        writing.input(key(KeyCode::Char('X')), now());
        assert_eq!(writing.text(), "one two Xthree");
        writing.input(alt(KeyCode::Left), now());
        writing.input(alt(KeyCode::Char('f')), now());
        writing.input(alt(KeyCode::Right), now());
        writing.input(alt(KeyCode::Backspace), now());
        assert_eq!(writing.text(), "one two ");
        writing.input(control('w'), now());
        assert_eq!(writing.text(), "one ");
        writing.input(control('h'), now());
        assert_eq!(writing.text(), "one");
        // Other Option letters still type their letter.
        writing.input(alt(KeyCode::Char('e')), now());
        assert_eq!(writing.text(), "onee");
    }

    #[test]
    fn control_keys_it_does_not_use_are_left_to_the_caller() {
        let mut writing = Writing::new("text");
        for character in ['c', 'q', 's', 'r'] {
            assert!(!writing.input(control(character), now()));
        }
        assert!(!writing.input(key(KeyCode::Esc), now()));
        assert_eq!(writing.text(), "text");
    }

    #[test]
    fn a_paste_is_inserted_as_typed() {
        let mut writing = Writing::new("Start ");
        writing.paste("pasted\r\nlines\u{1b}[2J\tand 👩\u{200d}💻", now());
        assert_eq!(writing.text(), "Start pasted\nlines[2J\tand 👩\u{200d}💻");
        assert!(writing.is_dirty());
    }

    /// As on the desktop, typing again after a failure retries quietly once the person
    /// pauses, and the failure stays on screen until a save succeeds.
    #[test]
    fn saving_is_due_after_a_quiet_moment_and_not_after_a_failure() {
        let mut writing = Writing::new("");
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
        type_text(&mut writing, "a");
        assert!(!writing.due(now()));
        assert!(writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_failed(SaveFailure::Storage);
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
        type_text(&mut writing, "b");
        assert_eq!(writing.failure(), Some(SaveFailure::Storage));
        assert!(writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_failed(SaveFailure::Storage);
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_saved(writing.text());
        assert_eq!(writing.failure(), None);
        assert!(!writing.is_dirty());
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_failed(SaveFailure::Conflict);
        type_text(&mut writing, "c");
        assert_eq!(writing.failure(), Some(SaveFailure::Conflict));
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
    }
}
