//! The writing editor: light Markdown text for one entry, with its save state.
//!
//! The text is saved after a short quiet moment, when the person leaves the editor, and on
//! quit; a failed save keeps the text and says why until a save succeeds (`autosave`). Keys and
//! drawing are the text field's (`editor`).

pub use crate::autosave::{AUTOSAVE_DELAY, SaveFailure};
use crate::{
    autosave::Autosave,
    editor::{Editor, Outcome},
};
use chrono::{DateTime, Utc};
use ratatui::{buffer::Buffer, crossterm::event::KeyEvent, layout::Rect, widgets::Widget};

/// What the empty editor shows.
pub const PLACEHOLDER: &str = "Write here. Light Markdown works: - lists, > quotes, **bold**.";

/// The editor of one entry's writing.
pub struct Writing {
    editor: Editor,
    /// The text as last saved, or as opened.
    saved: String,
    autosave: Autosave,
}

impl Writing {
    /// An editor holding `text`, with the caret at its end.
    pub fn new(text: &str) -> Self {
        Self {
            editor: Editor::new(text).with_placeholder(PLACEHOLDER),
            saved: text.to_owned(),
            autosave: Autosave::default(),
        }
    }

    pub fn text(&self) -> String {
        self.editor.text()
    }

    /// Whether the text differs from what was last saved.
    pub fn is_dirty(&self) -> bool {
        self.text() != self.saved
    }

    pub fn failure(&self) -> Option<SaveFailure> {
        self.autosave.failure()
    }

    /// The caret's row and column in the drawn editor, once it has been drawn; see
    /// `Editor::caret`.
    pub fn caret(&self) -> (usize, usize) {
        self.editor.caret()
    }

    /// Whether the text should be saved now: it changed, and the person stopped typing a
    /// moment ago. After a failure, only a new edit or an explicit save tries again; after a
    /// conflict, only an explicit save.
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        self.autosave.due(self.is_dirty(), now)
    }

    pub fn mark_saved(&mut self, text: String) {
        self.saved = text;
        self.autosave.mark_saved();
    }

    /// Records a failed save. Its reason stays shown until a save succeeds, as on the desktop.
    pub fn mark_failed(&mut self, failure: SaveFailure) {
        self.autosave.mark_failed(failure);
    }

    /// Applies an editing key; returns whether it was one. Keys the editor does not use, such
    /// as Escape or Control-S, are left to the caller.
    pub fn input(&mut self, key: KeyEvent, now: DateTime<Utc>) -> bool {
        match self.editor.input(key) {
            Outcome::Ignored => false,
            Outcome::Moved => true,
            Outcome::Changed => {
                self.autosave.edited(now);
                true
            }
        }
    }

    /// Inserts pasted text as typed. Line endings become line breaks; other control characters,
    /// which could change the terminal's state when drawn, are left out.
    pub fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        if self.editor.paste(text) {
            self.autosave.edited(now);
        }
    }
}

impl Widget for &Writing {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        (&self.editor).render(area, buffer);
    }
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
