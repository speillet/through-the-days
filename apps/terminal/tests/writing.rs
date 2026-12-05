//! terminal-journal — Writing first in the terminal and Light Markdown writing, through the
//! public launch and app APIs on temporary data folders with synthetic journals.
//!
//! Each test quits `diary`, then reopens the journal through journal-core's public API, as the
//! desktop app does.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{DateTime, Utc};
use journal_core::{Depth, Entry, Error, Journal, Preferences, Slot, WeeklyReview};
use journal_host::paths::DataPaths;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};
use std::cell::Cell;
use through_the_days_terminal::{
    app::{App, Control, Entries, Notice, Store},
    launch::{self, Session},
    markdown::parse,
    writing::{AUTOSAVE_DELAY, SaveFailure},
};

/// 23:30 in Paris on 2 December 2026: already 3 December in Auckland.
fn now() -> DateTime<Utc> {
    "2026-12-02T22:30:00Z".parse().unwrap()
}

/// A data folder holding a journal with these preferences and entries.
fn data_folder(preferences: &Preferences, entries: Vec<Entry>) -> (tempfile::TempDir, DataPaths) {
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().to_path_buf());
    let journal = Journal::open(&paths.journal).unwrap();
    journal.set_preferences(preferences).unwrap();
    for entry in entries {
        journal.save(entry).unwrap();
    }
    (directory, paths)
}

fn opened(paths: &DataPaths) -> Session {
    match launch::open(paths) {
        Ok(session) => session,
        Err(refusal) => panic!("refused: {refusal:?}"),
    }
}

fn app_for(session: &Session) -> App {
    let mut app = App::new(
        session.preferences(),
        session.preferences_unreadable(),
        now(),
    );
    app.load(session.journal());
    app
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn control(character: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
}

fn press(app: &mut App, codes: &[KeyCode], store: &impl Store) {
    for code in codes {
        assert_eq!(app.handle(key(*code), now(), store), Control::Continue);
    }
}

/// Types `text` key by key, with Enter for each line break.
fn type_text(app: &mut App, text: &str, store: &impl Store) {
    for character in text.chars() {
        let code = if character == '\n' {
            KeyCode::Enter
        } else {
            KeyCode::Char(character)
        };
        app.handle(key(code), now(), store);
    }
}

fn auckland() -> Preferences {
    Preferences {
        time_zone: "Pacific/Auckland".into(),
        ..Preferences::default()
    }
}

/// The journal as the desktop app reopens it.
fn reopened(paths: &DataPaths) -> Journal {
    Journal::open(&paths.journal).unwrap()
}

/// terminal-journal — Terminal front end for the same journal / Same entry in both programs and
/// Journal text in another language; Writing first in the terminal / First input creates the
/// draft; Light Markdown writing / Formatted writing reaches the desktop and Characters typed as
/// text.
#[test]
fn formatted_writing_is_saved_once_and_reopens_the_same_in_both_programs() {
    let (_directory, paths) = data_folder(&auckland(), Vec::new());
    let typed = "Une journée paisible 🌿 — Café & co <3, [a link](https://example.invalid) <b>x</b>\n\n- finish the report\n\n> Small steps count\n\nThen **two calls**.";
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(
        &mut app,
        &[KeyCode::Char('e'), KeyCode::Enter],
        session.journal(),
    );
    type_text(&mut app, typed, session.journal());
    app.tick(
        now() + AUTOSAVE_DELAY,
        session.preferences(),
        session.journal(),
    );
    assert_eq!(app.save_state(), "Saved");
    type_text(&mut app, " Done.", session.journal());
    assert_eq!(
        app.handle(control('q'), now(), session.journal()),
        Control::Quit
    );
    drop(session);

    let journal = reopened(&paths);
    assert_eq!(journal.list().unwrap().len(), 1);
    let entries = journal.entries_on("2026-12-03").unwrap();
    let [entry] = entries.as_slice() else {
        panic!("one entry expected, found {}", entries.len());
    };
    assert_eq!(entry.slot, Slot::Evening);
    assert_eq!(entry.created_time_zone, "Pacific/Auckland");
    assert_eq!(entry.depth, Depth::Daily);
    assert_eq!(entry.revision, 2);
    let expected = parse(&format!("{typed} Done.")).unwrap();
    assert_eq!(entry.document, expected);
    let kinds: Vec<&str> = entry.document["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["paragraph", "bulletList", "blockquote", "paragraph"]
    );
    assert_eq!(
        entry.document["content"][0]["content"][0]["text"],
        "Une journée paisible 🌿 — Café & co <3, [a link](https://example.invalid) <b>x</b>"
    );
    assert_eq!(
        entry.document["content"][3]["content"][1],
        json!({"type": "text", "text": "two calls", "marks": [{"type": "bold"}]})
    );
    drop(journal);

    // diary opens the same writing for editing again.
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(
        &mut app,
        &[KeyCode::Char('e'), KeyCode::Enter],
        session.journal(),
    );
    assert_eq!(app.writing().unwrap().text(), format!("{typed} Done."));
}

/// terminal-journal — Writing first in the terminal / Opening without typing.
#[test]
fn opening_moving_and_quitting_without_typing_creates_nothing() {
    let (_directory, paths) = data_folder(&auckland(), Vec::new());
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(
        &mut app,
        &[
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Left,
            KeyCode::Tab,
            KeyCode::Char('d'),
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('c'),
            KeyCode::Char('t'),
        ],
        session.journal(),
    );
    app.tick(
        now() + AUTOSAVE_DELAY,
        session.preferences(),
        session.journal(),
    );
    assert_eq!(
        app.handle(control('q'), now(), session.journal()),
        Control::Quit
    );
    drop(session);
    let journal = reopened(&paths);
    assert!(journal.list().unwrap().is_empty());
    assert_eq!(journal.preferences().unwrap(), auckland());
}

/// A journal whose saves fail on request, as on a full disk.
struct Failing<'a> {
    journal: &'a Journal,
    fail: Cell<bool>,
}

impl Entries for Failing<'_> {
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
        self.journal.entries_on(date)
    }

    fn entries_between(&self, from: &str, to: &str) -> Result<Vec<Entry>, Error> {
        self.journal.entries_between(from, to)
    }

    fn recent(&self, limit: usize) -> Result<Vec<Entry>, Error> {
        self.journal.recent(limit)
    }

    fn search(&self, text: &str) -> Result<Vec<Entry>, Error> {
        Entries::search(self.journal, text)
    }

    fn weekly_review(&self, date: &str) -> Result<WeeklyReview, Error> {
        self.journal.weekly_review(date)
    }
}

impl Store for Failing<'_> {
    fn save(&self, entry: Entry) -> Result<Entry, Error> {
        if self.fail.get() {
            return Err(Error::Storage);
        }
        self.journal.save(entry)
    }

    fn save_weekly_notes(
        &self,
        date: &str,
        notes: &str,
        revision: u32,
    ) -> Result<WeeklyReview, Error> {
        if self.fail.get() {
            return Err(Error::Storage);
        }
        self.journal.save_weekly_notes(date, notes, revision)
    }

    fn start_backup(
        &self,
        folder: &std::path::Path,
        passphrase: zeroize::Zeroizing<String>,
        now: i64,
    ) -> Result<std::sync::mpsc::Receiver<Result<journal_core::BackupInfo, Error>>, Error> {
        Store::start_backup(self.journal, folder, passphrase, now)
    }
}

/// terminal-journal — Writing first in the terminal / Save failure keeps the text.
#[test]
fn a_failed_save_keeps_the_text_until_a_retry_saves_it() {
    let (_directory, paths) = data_folder(&Preferences::default(), Vec::new());
    let session = opened(&paths);
    let store = Failing {
        journal: session.journal(),
        fail: Cell::new(true),
    };
    let mut app = App::new(session.preferences(), false, now());
    app.load(&store);
    press(&mut app, &[KeyCode::Enter], &store);
    type_text(&mut app, "Written on a full disk.", &store);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), &store);
    assert_eq!(app.save_state(), "Couldn't save");
    assert_eq!(app.writing().unwrap().failure(), Some(SaveFailure::Storage));
    assert!(session.journal().list().unwrap().is_empty());
    press(&mut app, &[KeyCode::Esc], &store);
    assert_eq!(app.writing().unwrap().text(), "Written on a full disk.");
    assert_eq!(app.handle(control('q'), now(), &store), Control::Continue);
    assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
    store.fail.set(false);
    app.handle(control('s'), now(), &store);
    assert_eq!(app.save_state(), "Saved");
    assert_eq!(app.handle(control('q'), now(), &store), Control::Quit);
    drop(session);
    let entries = reopened(&paths).list().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].document,
        parse("Written on a full disk.").unwrap()
    );
}

/// terminal-journal — Writing first in the terminal / Save failure keeps the text: journal-core
/// reports a conflict, and the person can load the saved version.
#[test]
fn a_conflict_reported_by_the_journal_keeps_the_text_and_offers_the_saved_version() {
    let mut entry = Entry::draft_in("2026-12-03", Slot::Morning, "Europe/Paris", Depth::Daily);
    entry.document = parse("Saved in the morning.").unwrap();
    let (_directory, paths) = data_folder(&auckland(), vec![entry]);
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Enter], session.journal());
    // Another revision is saved behind the editor through a second connection.
    let elsewhere = reopened(&paths);
    let mut changed = elsewhere.entries_on("2026-12-03").unwrap().remove(0);
    changed.document = parse("Changed elsewhere.").unwrap();
    elsewhere.save(changed).unwrap();
    type_text(&mut app, " Typed here.", session.journal());
    app.handle(control('s'), now(), session.journal());
    assert_eq!(
        app.writing().unwrap().failure(),
        Some(SaveFailure::Conflict)
    );
    assert_eq!(app.save_state(), "Couldn't save");
    assert_eq!(
        app.writing().unwrap().text(),
        "Saved in the morning. Typed here."
    );
    app.handle(control('r'), now(), session.journal());
    assert_eq!(app.writing().unwrap().text(), "Changed elsewhere.");
    assert_eq!(app.writing().unwrap().failure(), None);
}

/// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce: other
/// saves carry the document unchanged.
#[test]
fn read_only_writing_stays_byte_identical_after_depth_and_completion_saves() {
    // Bold that starts with a space, as another editor may store it.
    let document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Desktop"},
        {"type": "text", "text": " writing", "marks": [{"type": "bold"}]}
    ]}]});
    let mut entry = Entry::draft_in("2026-12-03", Slot::Morning, "Europe/Paris", Depth::Daily);
    entry.document = document.clone();
    entry.mood = Some(5);
    entry.energy = Some(6);
    let (_directory, paths) = data_folder(&auckland(), vec![entry]);
    let before = reopened(&paths).list().unwrap().remove(0);
    let bytes = |document: &Value| serde_json::to_vec(document).unwrap();

    let session = opened(&paths);
    let mut app = app_for(&session);
    assert!(app.read_only());
    press(&mut app, &[KeyCode::Enter], session.journal());
    assert!(app.writing().is_none());
    press(
        &mut app,
        &[KeyCode::Char('d'), KeyCode::Char('c')],
        session.journal(),
    );
    assert_eq!(app.save_state(), "Saved");
    drop(session);

    let after = reopened(&paths).list().unwrap().remove(0);
    assert_eq!((after.depth, after.complete), (Depth::Deep, true));
    assert_eq!(after.revision, before.revision + 2);
    assert_eq!(after.document, document);
    assert_eq!(bytes(&after.document), bytes(&before.document));
}

/// terminal-journal — Light Markdown writing / Nesting beyond the limit.
#[test]
fn nesting_beyond_the_limit_saves_nothing_and_keeps_the_text() {
    let (_directory, paths) = data_folder(&Preferences::default(), Vec::new());
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Enter], session.journal());
    let deep = format!("{}nested too deeply", "- ".repeat(40));
    app.paste(&deep, now());
    app.tick(
        now() + AUTOSAVE_DELAY,
        session.preferences(),
        session.journal(),
    );
    assert_eq!(app.writing().unwrap().failure(), Some(SaveFailure::TooDeep));
    assert_eq!(app.writing().unwrap().text(), deep);
    assert_eq!(
        app.handle(control('q'), now(), session.journal()),
        Control::Continue
    );
    assert_eq!(
        app.handle(control('q'), now(), session.journal()),
        Control::Quit
    );
    drop(session);
    assert!(reopened(&paths).list().unwrap().is_empty());
}
