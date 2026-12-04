//! terminal-journal — Complete check-in in the terminal, through the public launch and app APIs
//! on temporary data folders with synthetic journals.
//!
//! Each test quits `diary`, then reopens the journal through journal-core's public API, as the
//! desktop app does, and reads the entry in the desktop's format.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{DateTime, Utc};
use journal_core::{Depth, Entry, Journal, Preferences, Slot};
use journal_host::paths::DataPaths;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};
use through_the_days_terminal::{
    app::{App, Control, Store},
    launch::{self, Session},
    writing::AUTOSAVE_DELAY,
};

/// 23:30 in Paris on 2 December 2026: already 3 December in Auckland.
fn now() -> DateTime<Utc> {
    "2026-12-02T22:30:00Z".parse().unwrap()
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

fn press(app: &mut App, codes: &[KeyCode], store: &impl Store) {
    for code in codes {
        let key = KeyEvent::new(*code, KeyModifiers::NONE);
        assert_eq!(app.handle(key, now(), store), Control::Continue);
    }
}

fn type_text(app: &mut App, text: &str, store: &impl Store) {
    for character in text.chars() {
        press(app, &[KeyCode::Char(character)], store);
    }
}

fn quit(app: &mut App, store: &impl Store) {
    let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);
    assert_eq!(app.handle(key, now(), store), Control::Quit);
}

fn auckland() -> Preferences {
    Preferences {
        time_zone: "Pacific/Auckland".into(),
        ..Preferences::default()
    }
}

/// The only entry, as the desktop app reads it.
fn reopened(paths: &DataPaths) -> Value {
    let mut entries = Journal::open(&paths.journal).unwrap().list().unwrap();
    assert_eq!(entries.len(), 1);
    serde_json::to_value(entries.remove(0)).unwrap()
}

/// terminal-journal — Complete check-in in the terminal: every answer of a Morning check-in
/// is saved as its own value and reopens in the desktop's format; searching saves nothing.
#[test]
fn every_answer_reopens_in_the_desktop_format() {
    let (_directory, paths) = data_folder(&auckland(), Vec::new());
    let session = opened(&paths);
    let journal = session.journal();
    let mut app = app_for(&session);
    press(
        &mut app,
        &[KeyCode::Char('i'), KeyCode::Tab, KeyCode::Tab],
        journal,
    );
    type_text(&mut app, "cal", journal);
    app.tick(now() + AUTOSAVE_DELAY, session.preferences(), journal);
    assert!(
        journal.list().unwrap().is_empty(),
        "searching saved an entry"
    );
    // Calm, then the person's own word, then mood 7 and energy 3.
    press(
        &mut app,
        &[KeyCode::Enter, KeyCode::Tab, KeyCode::Tab],
        journal,
    );
    type_text(&mut app, "apaisée", journal);
    press(
        &mut app,
        &[KeyCode::BackTab, KeyCode::BackTab, KeyCode::BackTab],
        journal,
    );
    press(
        &mut app,
        &[KeyCode::Char('3'), KeyCode::BackTab, KeyCode::Char('7')],
        journal,
    );
    // Today's intention, a small step and activities.
    press(&mut app, &[KeyCode::PageDown], journal);
    type_text(&mut app, "Call Léa", journal);
    press(&mut app, &[KeyCode::Tab], journal);
    type_text(&mut app, "One email", journal);
    press(
        &mut app,
        &[
            KeyCode::Tab,
            KeyCode::Right,
            KeyCode::Char(' '),
            KeyCode::Tab,
        ],
        journal,
    );
    type_text(&mut app, "Piano", journal);
    // A small win, pride added as a small win, and a pride score.
    press(&mut app, &[KeyCode::PageDown], journal);
    type_text(&mut app, "Finished the draft", journal);
    press(&mut app, &[KeyCode::Tab], journal);
    type_text(&mut app, "Kept calm", journal);
    press(
        &mut app,
        &[
            KeyCode::Tab,
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::Char('8'),
        ],
        journal,
    );
    // Progress, what helped and was learned, and a difficulty.
    press(
        &mut app,
        &[KeyCode::PageDown, KeyCode::Char('6'), KeyCode::PageDown],
        journal,
    );
    type_text(&mut app, "A walk", journal);
    press(&mut app, &[KeyCode::Enter], journal);
    type_text(&mut app, "and tea", journal);
    press(&mut app, &[KeyCode::Tab], journal);
    type_text(&mut app, "Rest helps", journal);
    press(&mut app, &[KeyCode::PageDown], journal);
    type_text(&mut app, "Tired", journal);
    quit(&mut app, journal);
    drop(session);

    let entry = reopened(&paths);
    let id = |index: usize, list: &str| entry[list][index]["id"].clone();
    assert_eq!(entry["date"], "2026-12-03");
    assert_eq!(entry["slot"], "morning");
    assert_eq!(entry["createdTimeZone"], "Pacific/Auckland");
    assert_eq!(
        entry["document"],
        json!({"type": "doc", "content": [{"type": "paragraph"}]})
    );
    assert_eq!(
        [
            &entry["mood"],
            &entry["energy"],
            &entry["pride"],
            &entry["progress"]
        ],
        [&json!(7), &json!(3), &json!(8), &json!(6)]
    );
    assert_eq!(entry["emotion"], "calm");
    assert_eq!(entry["anotherEmotion"], "apaisée");
    assert_eq!(
        entry["reflection"],
        json!({
            "intention": "Call Léa",
            "proudOf": "Kept calm",
            "difficulty": "Tired",
            "nextStep": "One email",
            "helped": "A walk\nand tea",
            "learned": "Rest helps",
        })
    );
    assert_eq!(
        entry["actions"],
        json!([
            {"id": id(0, "actions"), "text": "Walking", "category": "walking"},
            {"id": id(1, "actions"), "text": "Piano", "category": ""},
        ])
    );
    assert_eq!(
        entry["wins"],
        json!([
            {"id": id(0, "wins"), "text": "Finished the draft", "origin": "manual", "includeInInsights": true},
            {"id": id(1, "wins"), "text": "Kept calm", "origin": "pride", "includeInInsights": true},
        ])
    );
    assert_eq!(entry["complete"], false);
}

/// terminal-journal — Complete check-in in the terminal / Unanswered stays unanswered.
#[test]
fn a_cleared_mood_and_an_untouched_energy_are_saved_as_no_answer() {
    let mut entry = Entry::draft_in("2026-12-03", Slot::Evening, "Europe/Paris", Depth::Daily);
    entry.mood = Some(6);
    let (_directory, paths) = data_folder(&auckland(), vec![entry]);
    let session = opened(&paths);
    let mut app = app_for(&session);
    press(
        &mut app,
        &[
            KeyCode::Char('e'),
            KeyCode::Char('i'),
            KeyCode::Delete,
            KeyCode::Esc,
        ],
        session.journal(),
    );
    quit(&mut app, session.journal());
    drop(session);
    let entry = reopened(&paths);
    assert_eq!(
        (&entry["mood"], &entry["energy"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(entry["revision"], 2);
}

/// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce: check-in
/// answers still save, and the stored writing stays byte-identical.
#[test]
fn a_check_in_save_keeps_read_only_writing_byte_identical() {
    // Bold that starts with a space, as another editor may store it.
    let document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Desktop"},
        {"type": "text", "text": " writing", "marks": [{"type": "bold"}]}
    ]}]});
    let mut entry = Entry::draft_in("2026-12-03", Slot::Morning, "Europe/Paris", Depth::Daily);
    entry.document = document.clone();
    let (_directory, paths) = data_folder(&auckland(), vec![entry]);
    let before = reopened(&paths);
    let bytes = |value: &Value| serde_json::to_vec(value).unwrap();

    let session = opened(&paths);
    let mut app = app_for(&session);
    assert!(app.read_only());
    press(
        &mut app,
        &[
            KeyCode::Char('i'),
            KeyCode::Char('4'),
            KeyCode::Tab,
            KeyCode::Tab,
        ],
        session.journal(),
    );
    type_text(&mut app, "ten", session.journal());
    press(&mut app, &[KeyCode::Enter, KeyCode::Esc], session.journal());
    assert_eq!(app.save_state(), "Saved");
    drop(session);

    let after = reopened(&paths);
    assert_eq!(
        (&after["mood"], &after["emotion"]),
        (&json!(4), &json!("tense"))
    );
    assert_eq!(
        after["revision"],
        json!(before["revision"].as_u64().unwrap() + 1)
    );
    assert_eq!(after["document"], document);
    assert_eq!(bytes(&after["document"]), bytes(&before["document"]));
}
