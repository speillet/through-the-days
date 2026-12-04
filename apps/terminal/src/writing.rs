//! The writing editor: light Markdown text for one entry, with its save state.
//!
//! Keys are mapped here rather than with the text area's own shortcuts, so Control-C and
//! Control-Q still quit and no Option shortcut takes a character that a French keyboard types
//! with Option. The text is saved after a short quiet moment, when the person leaves the
//! editor, and on quit; a failed save keeps the text and says why.

use chrono::{DateTime, TimeDelta, Utc};
use ratatui::{
    buffer::CellWidth,
    crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    style::{Modifier, Style},
};
use ratatui_textarea::{CursorMove, DataCursor, TextArea, WrapMode};
use unicode_segmentation::UnicodeSegmentation;

/// Quiet time after the last edit before the text is saved.
pub const AUTOSAVE_DELAY: TimeDelta = TimeDelta::milliseconds(700);

/// Edits that undo and redo remember.
const HISTORY: usize = 10_000;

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
}

impl Writing {
    /// An editor holding `text`, with the caret at its end.
    pub fn new(text: &str) -> Self {
        let mut area = TextArea::new(text.split('\n').map(str::to_owned).collect());
        area.set_wrap_mode(WrapMode::WordOrGlyph);
        area.set_tab_length(2);
        area.set_max_histories(HISTORY);
        area.set_cursor_line_style(Style::default());
        // The terminal's own cursor marks the caret, where input methods also place their
        // candidates; a reversed cell under it would hide a block cursor.
        area.set_cursor_style(Style::default());
        area.set_placeholder_text("Write here. Light Markdown works: - lists, > quotes, **bold**.");
        area.set_placeholder_style(Style::default().add_modifier(Modifier::ITALIC));
        area.move_cursor(CursorMove::Bottom);
        area.move_cursor(CursorMove::End);
        Self {
            area,
            saved: text.to_owned(),
            last_edit: None,
            failure: None,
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

    pub fn area(&self) -> &TextArea<'static> {
        &self.area
    }

    /// The caret's row and column in the drawn editor, once it has been drawn.
    ///
    /// The text area measures each character on its own, so it counts a joined emoji such as
    /// 👩‍💻 as two glyphs, while ratatui draws it as one. The column is therefore measured again
    /// over what is drawn: the graphemes from the start of the caret's screen row.
    pub fn caret(&self) -> (usize, usize) {
        let screen = self.area.screen_cursor();
        let row = screen
            .row
            .saturating_sub(usize::from(self.area.scroll_offset().0));
        let DataCursor(line, offset) = self.area.cursor();
        let before: Vec<char> = self
            .area
            .lines()
            .get(line)
            .map(|text| text.chars().take(offset).collect())
            .unwrap_or_default();
        if before.contains(&'\t') {
            // Tab widths depend on their column; the text area's own measure is kept.
            return (row, screen.col);
        }
        // Walk back from the caret over the text area's widths to the start of its screen row.
        let mut start = before.len();
        let mut width = 0;
        while start > 0 && width < screen.col {
            start -= 1;
            width += char_width(before[start]);
        }
        let drawn: String = before[start..].iter().collect();
        let column = drawn
            .graphemes(true)
            .filter(|grapheme| !grapheme.contains(char::is_control))
            .map(|grapheme| usize::from(grapheme.cell_width()))
            .sum();
        (row, column)
    }

    /// Whether the text should be saved now: it changed, and the person stopped typing a
    /// moment ago. After a failure, only a new edit or an explicit save tries again; after a
    /// conflict, only an explicit save.
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        self.failure.is_none()
            && self.is_dirty()
            && self
                .last_edit
                .is_some_and(|edited| now.signed_duration_since(edited) >= AUTOSAVE_DELAY)
    }

    pub fn mark_saved(&mut self, text: String) {
        self.saved = text;
        self.failure = None;
    }

    pub fn mark_failed(&mut self, failure: SaveFailure) {
        self.failure = Some(failure);
    }

    /// Applies an editing key; returns whether it was one. Keys the editor does not use, such
    /// as Escape or Control-S, are left to the caller.
    pub fn input(&mut self, key: KeyEvent, now: DateTime<Utc>) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let changed = match key.code {
            KeyCode::Char('z') if control && shift => self.area.redo(),
            KeyCode::Char('Z') if control => self.area.redo(),
            KeyCode::Char('z') if control => self.area.undo(),
            KeyCode::Char('y') if control => self.area.redo(),
            KeyCode::Char(_) if control => return false,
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
            KeyCode::Backspace => self.area.delete_char(),
            KeyCode::Delete => self.area.delete_next_char(),
            KeyCode::Left if control => self.moved(CursorMove::WordBack),
            KeyCode::Right if control => self.moved(CursorMove::WordForward),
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

    fn edited(&mut self, now: DateTime<Utc>) {
        self.last_edit = Some(now);
        // A new edit tries a failed save again once the person pauses, except after a conflict:
        // saving again would meet the same newer revision, so its notice and Control-R stay.
        if self.failure != Some(SaveFailure::Conflict) {
            self.failure = None;
        }
    }
}

/// The cells the text area counts for one character.
fn char_width(character: char) -> usize {
    if character.is_control() {
        0
    } else {
        usize::from(character.encode_utf8(&mut [0; 4]).cell_width())
    }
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
        writing.input(control('z'), now());
        writing.input(
            KeyEvent::new(
                KeyCode::Char('z'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            ),
            now(),
        );
        assert_eq!(writing.text(), "ab");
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
        assert!(writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_saved(writing.text());
        assert!(!writing.is_dirty());
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
        writing.mark_failed(SaveFailure::Conflict);
        type_text(&mut writing, "c");
        assert_eq!(writing.failure(), Some(SaveFailure::Conflict));
        assert!(!writing.due(now() + AUTOSAVE_DELAY));
    }
}
