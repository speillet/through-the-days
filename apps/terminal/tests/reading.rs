//! terminal-journal — Reading in the terminal, through the public launch and app APIs on
//! temporary data folders with synthetic journals.
//!
//! Search runs journal-core's own index, the calendar and the week read the journal, and the
//! weekly notes are reopened through journal-core's public API, as the desktop's Weekly Review
//! reads them.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{DateTime, NaiveDate, Utc};
use journal_core::{Entry, Error, Journal, Preferences, Slot, WeeklyReview, Win};
use journal_host::paths::DataPaths;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;
use std::cell::Cell;
use through_the_days_terminal::{
    app::{App, Control, Entries, Notice, Store},
    autosave::SaveFailure,
    launch::{self, Session},
    reading::{SEARCH_DELAY, Tab},
    writing::AUTOSAVE_DELAY,
};

/// 10:00 in Paris on Thursday 3 December 2026.
fn now() -> DateTime<Utc> {
    "2026-12-03T09:00:00Z".parse().unwrap()
}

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

fn quit(app: &mut App, store: &impl Store) {
    assert_eq!(app.handle(control('q'), now(), store), Control::Quit);
}

fn date(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

/// A saved entry with one paragraph of writing.
fn entry(day: &str, slot: Slot, text: &str) -> Entry {
    let mut entry = Entry::draft(day, slot);
    entry.document = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": text}]}
    ]});
    entry
}

/// The journal as the desktop app reopens it.
fn reopened(paths: &DataPaths) -> Journal {
    Journal::open(&paths.journal).unwrap()
}

/// terminal-journal — Reading in the terminal / Search covers the whole entry: a word that
/// appears only in a difficulty answer finds its entry through journal-core's own search, with
/// its accent folding, and Enter opens that date and slot. Searching saves nothing.
#[test]
fn a_word_found_only_in_a_difficulty_answer_opens_its_entry() {
    let mut difficult = entry("2026-12-01", Slot::Evening, "Nothing to see here.");
    difficult.reflection.difficulty = "Fatigue".to_owned();
    let (_directory, paths) = data_folder(
        &Preferences::default(),
        vec![
            difficult,
            entry("2026-12-02", Slot::Morning, "Une journée paisible 🌿"),
        ],
    );
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Char('/')], journal);
    assert_eq!(app.reading().tab(), Tab::Search);
    type_text(&mut app, "fatigue", journal);
    app.tick(now() + SEARCH_DELAY, session.preferences(), journal);
    let found: Vec<_> = app
        .reading()
        .search()
        .results()
        .iter()
        .map(|entry| entry.date.clone())
        .collect();
    assert_eq!(found, ["2026-12-01"]);
    press(&mut app, &[KeyCode::Enter], journal);
    assert!(!app.browsing());
    assert_eq!(
        (app.date(), app.slot()),
        (date("2026-12-01"), Slot::Evening)
    );
    assert_eq!(app.entry().unwrap().reflection.difficulty, "Fatigue");
    // Latin accents fold and an emoji beside a word is ignored, as on the desktop; words in no
    // entry, or an emoji alone, find nothing.
    for (words, expected) in [
        ("journee", vec!["2026-12-02"]),
        ("fatigue 🌿", vec!["2026-12-01"]),
        ("🌿", vec![]),
        ("fatigue paisible", vec![]),
    ] {
        press(&mut app, &[KeyCode::Char('/')], journal);
        let typed = app.reading().search().words();
        for _ in 0..typed.chars().count() {
            press(&mut app, &[KeyCode::Backspace], journal);
        }
        type_text(&mut app, words, journal);
        app.tick(now() + SEARCH_DELAY, session.preferences(), journal);
        let found: Vec<_> = app
            .reading()
            .search()
            .results()
            .iter()
            .map(|entry| entry.date.clone())
            .collect();
        assert_eq!(found, expected, "{words}");
        press(&mut app, &[KeyCode::Esc], journal);
    }
    quit(&mut app, journal);
    drop(session);
    let entries = reopened(&paths).list().unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.revision == 1));
}

/// terminal-journal — Reading in the terminal / Calendar to a day and Days without entries: a
/// marked day of the previous month opens on its entry, returning keeps the browsed month, and
/// unmarked days carry nothing.
#[test]
fn the_calendar_keeps_its_month_when_a_day_opened_from_it_is_left() {
    let (_directory, paths) = data_folder(
        &Preferences::default(),
        vec![
            entry("2026-11-05", Slot::Morning, "Early November."),
            entry("2026-11-20", Slot::Evening, "Later in November."),
        ],
    );
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Char('r'), KeyCode::Tab], journal);
    assert_eq!(app.reading().tab(), Tab::Calendar);
    assert_eq!(app.reading().calendar().month(), date("2026-12-01"));
    press(&mut app, &[KeyCode::PageUp], journal);
    let calendar = app.reading().calendar();
    assert_eq!(calendar.month(), date("2026-11-01"));
    assert!(calendar.has_entry(date("2026-11-05"), Slot::Morning));
    assert!(!calendar.has_entry(date("2026-11-05"), Slot::Evening));
    assert!(calendar.has_entry(date("2026-11-20"), Slot::Evening));
    assert_eq!(calendar.entries_on(date("2026-11-06")).count(), 0);
    for _ in 0..17 {
        press(&mut app, &[KeyCode::Right], journal);
    }
    assert_eq!(app.reading().calendar().focus(), date("2026-11-20"));
    press(&mut app, &[KeyCode::Enter], journal);
    assert!(!app.browsing());
    assert_eq!(
        (app.date(), app.slot()),
        (date("2026-11-20"), Slot::Evening)
    );
    assert_eq!(
        journal_core::document_text(&app.entry().unwrap().document),
        "Later in November."
    );
    // The Morning slot of that date is empty, shown as such.
    press(&mut app, &[KeyCode::Char('m')], journal);
    assert!(app.entry().is_none());
    press(&mut app, &[KeyCode::Char('r')], journal);
    assert_eq!(app.reading().tab(), Tab::Calendar);
    assert_eq!(app.reading().calendar().month(), date("2026-11-01"));
    assert_eq!(app.reading().calendar().focus(), date("2026-11-20"));
    // A day chosen in the day view starts the calendar from it.
    press(&mut app, &[KeyCode::Esc, KeyCode::Char('t')], journal);
    press(&mut app, &[KeyCode::Char('r')], journal);
    assert_eq!(app.reading().calendar().month(), date("2026-12-01"));
    assert_eq!(app.reading().calendar().focus(), date("2026-12-03"));
    quit(&mut app, journal);
}

/// terminal-journal — Reading in the terminal / Weekly notes: notes typed in diary are saved
/// as acknowledged revisions, and the desktop's Weekly Review reads the same notes.
#[test]
fn weekly_notes_are_saved_as_revisions_and_reopen_in_the_desktop_review() {
    let mut monday = entry("2026-11-30", Slot::Morning, "Monday.");
    monday.mood = Some(6);
    let mut thursday = entry("2026-12-03", Slot::Evening, "Thursday.");
    thursday.mood = Some(4);
    thursday.wins = vec![Win {
        id: "w".to_owned(),
        text: "A walk".to_owned(),
        origin: "manual".to_owned(),
        include_in_insights: true,
    }];
    let (_directory, paths) = data_folder(&Preferences::default(), vec![monday, thursday]);
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Char('r'), KeyCode::BackTab], journal);
    assert_eq!(app.reading().tab(), Tab::Week);
    let week = app.reading().week();
    assert_eq!(
        (week.start(), week.end()),
        (date("2026-11-30"), date("2026-12-06"))
    );
    let report = &week.reviewed().unwrap().report;
    assert_eq!(
        (
            report.entries,
            report.recorded_days,
            report.wins,
            report.actions
        ),
        (2, 2, 1, 0)
    );
    assert_eq!(report.mood.mean, Some(5.0));
    assert_eq!(week.notes().text(), "");
    press(&mut app, &[KeyCode::End, KeyCode::Enter], journal);
    type_text(&mut app, "A calm week.\nNext: rest.", journal);
    assert_eq!(app.save_state(), "Saving…");
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    assert_eq!(app.save_state(), "Saved");
    let stored = journal.weekly_review("2026-12-03").unwrap();
    assert_eq!(
        (stored.notes.as_str(), stored.revision),
        ("A calm week.\nNext: rest.", 1)
    );
    // Leaving the week with unsaved words saves them too.
    type_text(&mut app, " Then more.", journal);
    press(&mut app, &[KeyCode::Esc, KeyCode::Left], journal);
    assert_eq!(app.reading().week().start(), date("2026-11-23"));
    assert_eq!(app.reading().week().notes().text(), "");
    quit(&mut app, journal);
    drop(session);

    // As the desktop reads the week, from any of its days.
    let journal = reopened(&paths);
    for day in ["2026-11-30", "2026-12-03", "2026-12-06"] {
        let review = journal.weekly_review(day).unwrap();
        assert_eq!(review.week_start, "2026-11-30");
        assert_eq!(review.notes, "A calm week.\nNext: rest. Then more.");
        assert_eq!(review.revision, 2);
    }
    assert_eq!(journal.weekly_review("2026-11-23").unwrap().revision, 0);
    // The desktop's own save then continues the revisions.
    let review = journal
        .save_weekly_notes("2026-12-01", "Desktop words", 2)
        .unwrap();
    assert_eq!(review.revision, 3);
    assert_eq!(journal.list().unwrap().len(), 2);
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

/// terminal-journal — Reading in the terminal / Weekly notes: a failed save keeps the typed
/// notes on screen and the week open, quitting asks first, and a retry saves them.
#[test]
fn a_failed_notes_save_keeps_the_text_until_a_retry_saves_it() {
    let (_directory, paths) = data_folder(&Preferences::default(), Vec::new());
    let session = opened(&paths);
    let store = Failing {
        journal: session.journal(),
        fail: Cell::new(true),
    };
    let mut app = App::new(session.preferences(), false, now());
    app.load(&store);
    press(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::BackTab,
            KeyCode::End,
            KeyCode::Enter,
        ],
        &store,
    );
    type_text(&mut app, "Kept on a full disk.", &store);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), &store);
    assert_eq!(app.save_failure(), Some(SaveFailure::Storage));
    assert_eq!(app.save_state(), "Couldn't save");
    assert_eq!(
        app.save_failure_message(),
        Some(
            "Your notes could not be saved. They are kept here; diary tries again when you save or leave."
        )
    );
    assert_eq!(app.reading().week().notes().text(), "Kept on a full disk.");
    // Escape, the other views and the other weeks wait for the notes.
    press(&mut app, &[KeyCode::Esc], &store);
    assert!(app.reading().week().editing());
    press(&mut app, &[KeyCode::Tab, KeyCode::Right], &store);
    assert_eq!(app.reading().tab(), Tab::Week);
    assert_eq!(app.reading().week().start(), date("2026-11-30"));
    assert_eq!(app.handle(control('q'), now(), &store), Control::Continue);
    assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
    assert!(
        session
            .journal()
            .weekly_review("2026-12-03")
            .unwrap()
            .notes
            .is_empty()
    );
    // The disk has room again: Control-S saves, then Escape leaves.
    store.fail.set(false);
    type_text(&mut app, " Still here.", &store);
    app.handle(control('s'), now(), &store);
    assert_eq!(app.save_state(), "Saved");
    press(&mut app, &[KeyCode::Esc], &store);
    assert!(!app.reading().week().editing());
    quit(&mut app, &store);
    drop(session);
    let review = reopened(&paths).weekly_review("2026-12-03").unwrap();
    assert_eq!(review.notes, "Kept on a full disk. Still here.");
    assert_eq!(review.revision, 1);
}

/// weekly-reviews — Authorship and source freshness / Notes changed elsewhere: after the
/// desktop saved the week, Control-R loads its notes and Control-S keeps the typed text over
/// them, each on the stored revision.
#[test]
fn notes_changed_by_the_desktop_are_loaded_or_kept_after_a_conflict() {
    let (_directory, paths) = data_folder(&Preferences::default(), Vec::new());
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(
        &mut app,
        &[
            KeyCode::Char('r'),
            KeyCode::BackTab,
            KeyCode::End,
            KeyCode::Enter,
        ],
        journal,
    );
    type_text(&mut app, "Mine", journal);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    assert_eq!(journal.weekly_review("2026-12-03").unwrap().revision, 1);
    // The desktop saves the week meanwhile.
    journal
        .save_weekly_notes("2026-12-01", "Changed in the app", 1)
        .unwrap();
    type_text(&mut app, "!", journal);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    assert_eq!(app.save_failure(), Some(SaveFailure::Conflict));
    assert_eq!(app.reading().week().notes().text(), "Mine!");
    assert_eq!(
        app.save_failure_message(),
        Some(
            "These notes changed since they were opened. Press Control-S to keep your text, or Control-R to load the saved notes."
        )
    );
    app.handle(control('r'), now(), journal);
    assert_eq!(app.reading().week().notes().text(), "Changed in the app");
    assert_eq!(app.save_failure(), None);
    type_text(&mut app, " and here", journal);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    let stored = journal.weekly_review("2026-12-03").unwrap();
    assert_eq!(
        (stored.notes.as_str(), stored.revision),
        ("Changed in the app and here", 3)
    );
    // Keeping the typed text over a newer desktop save.
    journal
        .save_weekly_notes("2026-12-01", "Changed again", 3)
        .unwrap();
    type_text(&mut app, "?", journal);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    assert_eq!(app.save_failure(), Some(SaveFailure::Conflict));
    app.handle(control('s'), now(), journal);
    assert_eq!(app.save_failure(), None);
    let stored = journal.weekly_review("2026-12-03").unwrap();
    assert_eq!(
        (stored.notes.as_str(), stored.revision),
        ("Changed in the app and here?", 5)
    );
    quit(&mut app, journal);
}

/// terminal-journal — Reading in the terminal / Days without entries: an empty journal shows
/// empty views, an empty week counts nothing, and its notes create no entry.
#[test]
fn an_empty_journal_shows_empty_views_and_an_empty_week_keeps_its_notes() {
    let (_directory, paths) = data_folder(&Preferences::default(), Vec::new());
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(&mut app, &[KeyCode::Char('r')], journal);
    assert!(app.reading().recent().entries().is_empty());
    assert!(!app.reading().recent().read_failed());
    press(&mut app, &[KeyCode::Tab], journal);
    let calendar = app.reading().calendar();
    assert!(calendar.weeks().iter().flatten().flatten().all(|day| {
        !calendar.has_entry(*day, Slot::Morning) && !calendar.has_entry(*day, Slot::Evening)
    }));
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab], journal);
    let week = app.reading().week();
    let report = &week.reviewed().unwrap().report;
    assert_eq!(
        (
            report.calendar_days,
            report.recorded_days,
            report.entries,
            report.wins,
            report.actions
        ),
        (7, 0, 0, 0, 0)
    );
    assert_eq!(report.mood.mean, None);
    assert!(week.reviewed().unwrap().entries.is_empty());
    press(&mut app, &[KeyCode::End, KeyCode::Enter], journal);
    type_text(&mut app, "Nothing written yet, and that is fine.", journal);
    quit(&mut app, journal);
    drop(session);
    let journal = reopened(&paths);
    assert!(journal.list().unwrap().is_empty());
    let review = journal.weekly_review("2026-12-03").unwrap();
    assert_eq!(review.notes, "Nothing written yet, and that is fine.");
    assert_eq!(review.revision, 1);
    assert_eq!(review.report.entries, 0);
}
