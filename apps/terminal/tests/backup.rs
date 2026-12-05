//! terminal-journal — Daily backup at quit, through the public launch and app APIs on temporary
//! data folders with synthetic journals, a temporary backup folder and the in-memory Keychain,
//! so the real Keychain is never touched. The last test runs the real development `diary` on a
//! pseudo-terminal, with the passphrase typed twice.
//!
//! Each backup is checked as Through the Days checks one: listed in the folder's registry and
//! decrypted and validated with `verify_backup`; the shared backup plan is read back with
//! `BackupPlan::load` and the desktop's due rule.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(unix)]
mod pty;

use chrono::{DateTime, Utc};
use journal_core::{BackupPlan, Entry, Journal, Slot, list_backups, verify_backup};
use journal_host::{
    keychain::{BACKUP_PASSPHRASE, SecretStore, fake::FakeKeychain},
    paths::DataPaths,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use through_the_days_terminal::{
    app::{App, Control, Notice},
    backup::{BackupNote, Backups, NOT_SET_UP, PASSPHRASE_ITEM, Stage},
    launch::{self, Session},
};

const PASSPHRASE: &str = "correct horse battery";
/// 10:00 in Paris on Thursday 3 December 2026.
const TODAY: &str = "2026-12-03";

fn now() -> DateTime<Utc> {
    "2026-12-03T09:00:00Z".parse().unwrap()
}

/// A data folder holding a journal with one synthetic entry, and a backup folder beside it.
fn folders() -> (tempfile::TempDir, DataPaths, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().join("data"));
    fs::create_dir(&paths.data_dir).unwrap();
    let journal = Journal::open(&paths.journal).unwrap();
    let mut entry = Entry::draft(TODAY, Slot::Morning);
    entry.document = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": "Une journée paisible 🌿"}]}
    ]});
    journal.save(entry).unwrap();
    let backups = directory.path().join("Backups");
    fs::create_dir(&backups).unwrap();
    (directory, paths, backups)
}

fn store_plan(paths: &DataPaths, folder: Option<&Path>, remember: bool) -> Vec<u8> {
    BackupPlan {
        folder: folder.map(Path::to_path_buf),
        remember,
        ..BackupPlan::default()
    }
    .store(&paths.plan)
    .unwrap();
    fs::read(&paths.plan).unwrap()
}

fn opened(paths: &DataPaths) -> Session {
    match launch::open(paths) {
        Ok(session) => session,
        Err(refusal) => panic!("refused: {refusal:?}"),
    }
}

/// The app of `session`, with its backup plan and `keychain` as the Keychain store.
fn app_for(session: &Session, keychain: Option<&FakeKeychain>) -> App {
    let backups = Backups::new(
        session.backup_plan().cloned(),
        session.plan_path().to_path_buf(),
        keychain.map(|keychain| Arc::new(keychain.clone()) as Arc<dyn SecretStore>),
    );
    let mut app = App::new(
        session.preferences(),
        session.preferences_unreadable(),
        now(),
    )
    .with_backups(backups);
    app.load(session.journal());
    app
}

fn press(app: &mut App, codes: &[KeyCode], session: &Session) -> Control {
    let mut control = Control::Continue;
    for code in codes {
        control = app.handle(
            KeyEvent::new(*code, KeyModifiers::NONE),
            now(),
            session.journal(),
        );
    }
    control
}

fn type_text(app: &mut App, text: &str, session: &Session) {
    for character in text.chars() {
        press(app, &[KeyCode::Char(character)], session);
    }
}

/// Ticks until the backup under way no longer waits for a worker, or panics after a while.
fn settle(app: &mut App, session: &Session) -> Control {
    let started = Instant::now();
    loop {
        let control = app.tick(now(), session.preferences(), session.journal());
        let waiting = matches!(
            app.backups().flow().map(|flow| flow.stage()),
            Some(Stage::Keychain(_) | Stage::Publishing { .. })
        );
        if control == Control::Quit || !waiting {
            return control;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the backup never ended"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

/// terminal-journal — Daily backup at quit / Due backup at quit: with the passphrase
/// remembered in Keychain, quitting publishes one validated backup and records it once, after
/// which the desktop's due rule says today's backup is done, and a second session makes none.
#[test]
fn a_due_backup_at_quit_is_verified_registered_and_recorded_once() {
    let (_directory, paths, folder) = folders();
    store_plan(&paths, Some(&folder), true);
    let keychain = FakeKeychain::holding(PASSPHRASE);
    let session = opened(&paths);
    let mut app = app_for(&session, Some(&keychain));
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Continue
    );
    assert!(app.backups().flow().is_some());
    assert_eq!(settle(&mut app, &session), Control::Quit);
    assert_eq!(
        app.closing(),
        Some(&BackupNote::Saved {
            retention_warning: false,
            recorded: true
        })
    );
    drop(session);

    let listed = list_backups(&folder).unwrap();
    assert_eq!(listed.len(), 1);
    verify_backup(&folder.join(&listed[0].name), PASSPHRASE).unwrap();
    let plan = BackupPlan::load(&paths.plan).unwrap();
    assert_eq!(plan.last_success_date.as_deref(), Some(TODAY));
    assert_eq!(plan.last_success_at, Some(listed[0].created_at));
    assert!(!plan.is_due(TODAY));
    assert!(plan.remember);
    // Keychain was read, never written.
    assert_eq!(keychain.contents().item.as_deref(), Some(PASSPHRASE));

    // The same day, quitting again makes no second backup and leaves the plan as it is.
    let bytes = fs::read(&paths.plan).unwrap();
    let session = opened(&paths);
    let mut app = app_for(&session, Some(&keychain));
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Quit
    );
    assert_eq!(app.closing(), Some(&BackupNote::NotDue));
    drop(session);
    assert_eq!(list_backups(&folder).unwrap().len(), 1);
    assert_eq!(fs::read(&paths.plan).unwrap(), bytes);
}

/// terminal-journal — Daily backup at quit / Passphrase not remembered: the passphrase typed
/// twice makes the backup and lasts for the session, so Back up now does not ask again; it is
/// written to no Keychain item and no file.
#[test]
fn a_typed_passphrase_makes_the_backup_and_is_written_nowhere() {
    let (directory, paths, folder) = folders();
    store_plan(&paths, Some(&folder), false);
    let keychain = FakeKeychain::default();
    let session = opened(&paths);
    let mut app = app_for(&session, Some(&keychain));
    press(&mut app, &[KeyCode::Char('b')], &session);
    type_text(&mut app, PASSPHRASE, &session);
    press(&mut app, &[KeyCode::Enter], &session);
    type_text(&mut app, PASSPHRASE, &session);
    press(&mut app, &[KeyCode::Enter], &session);
    assert_eq!(settle(&mut app, &session), Control::Continue);
    assert_eq!(
        app.notice(),
        Some(&Notice::Backup("Backup saved.".to_owned()))
    );
    // Back up now again: no passphrase asked.
    press(&mut app, &[KeyCode::Char('b')], &session);
    assert_eq!(settle(&mut app, &session), Control::Continue);
    assert_eq!(
        app.notice(),
        Some(&Notice::Backup("Backup saved.".to_owned()))
    );
    // Today's backup is done, so quitting makes no other.
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Quit
    );
    assert_eq!(app.closing(), Some(&BackupNote::NotDue));
    drop(session);
    let listed = list_backups(&folder).unwrap();
    assert_eq!(listed.len(), 2);
    for backup in &listed {
        verify_backup(&folder.join(&backup.name), PASSPHRASE).unwrap();
    }
    assert_eq!(keychain.contents().item, None);
    // No file in the data folder, the backup folder or beside them holds the passphrase.
    for file in walk(directory.path()) {
        let bytes = fs::read(&file).unwrap();
        assert!(
            !bytes
                .windows(PASSPHRASE.len())
                .any(|window| window == PASSPHRASE.as_bytes()),
            "{file:?} holds the passphrase"
        );
    }
}

/// Every file under `folder`.
fn walk(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for item in fs::read_dir(folder).unwrap() {
        let path = item.unwrap().path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// terminal-journal — Daily backup at quit / No backup folder, and an unreadable plan: diary
/// says why no backup is made, and the plan's bytes stay as they were, or absent.
#[test]
fn a_missing_folder_and_an_unreadable_plan_leave_the_plan_bytes_unchanged() {
    // No folder chosen.
    let (_directory, paths, _folder) = folders();
    let bytes = store_plan(&paths, None, true);
    let session = opened(&paths);
    let mut app = app_for(&session, Some(&FakeKeychain::holding(PASSPHRASE)));
    press(&mut app, &[KeyCode::Char('b')], &session);
    assert_eq!(app.notice(), Some(&Notice::Backup(NOT_SET_UP.to_owned())));
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Quit
    );
    assert_eq!(app.closing(), Some(&BackupNote::NotSetUp));
    drop(session);
    assert_eq!(fs::read(&paths.plan).unwrap(), bytes);

    // A plan that cannot be read.
    let (_directory, paths, _folder) = folders();
    fs::write(&paths.plan, b"{\"folder\": 42, \"remember\": tru").unwrap();
    let bytes = fs::read(&paths.plan).unwrap();
    let session = opened(&paths);
    assert!(session.backup_plan().is_none());
    let mut app = app_for(&session, Some(&FakeKeychain::holding(PASSPHRASE)));
    press(&mut app, &[KeyCode::Char('b')], &session);
    assert!(
        matches!(app.notice(), Some(Notice::Backup(text)) if text.starts_with("Backup settings on this Mac could not be read"))
    );
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Quit
    );
    assert_eq!(app.closing(), Some(&BackupNote::SettingsUnreadable));
    drop(session);
    assert_eq!(fs::read(&paths.plan).unwrap(), bytes);

    // No plan at all: none is created.
    let (_directory, paths, _folder) = folders();
    let session = opened(&paths);
    let mut app = app_for(&session, None);
    assert_eq!(
        press(&mut app, &[KeyCode::Char('q')], &session),
        Control::Quit
    );
    assert_eq!(app.closing(), Some(&BackupNote::NotSetUp));
    drop(session);
    assert!(!paths.plan.exists());
}

/// terminal-journal — Daily backup at quit / Backup fails: an unavailable folder is reported
/// with its cause; the journal, the earlier backups and the plan are unchanged, and the person
/// can still quit.
#[test]
fn an_unavailable_folder_fails_and_leaves_the_plan_and_earlier_backups_intact() {
    let (directory, paths, folder) = folders();
    // An earlier backup, made by Through the Days.
    Journal::open(&paths.journal)
        .unwrap()
        .backup_to(&folder, PASSPHRASE, now().timestamp() - 86_400)
        .unwrap();
    let bytes = store_plan(&paths, Some(&folder), true);
    // The drive goes away.
    let moved = directory.path().join("Unplugged");
    fs::rename(&folder, &moved).unwrap();
    let session = opened(&paths);
    let mut app = app_for(&session, Some(&FakeKeychain::holding(PASSPHRASE)));
    press(&mut app, &[KeyCode::Char('q')], &session);
    assert_eq!(settle(&mut app, &session), Control::Continue);
    let flow = app.backups().flow().expect("the failure is shown");
    assert!(matches!(
        flow.stage(),
        Stage::Failed(journal_core::Error::BackupFolder)
    ));
    assert_eq!(fs::read(&paths.plan).unwrap(), bytes);
    // Control-Q quits without the backup, and says so.
    let quit = app.handle(
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        now(),
        session.journal(),
    );
    assert_eq!(quit, Control::Quit);
    assert_eq!(
        app.closing(),
        Some(&BackupNote::Failed(journal_core::Error::BackupFolder))
    );
    drop(session);
    assert_eq!(fs::read(&paths.plan).unwrap(), bytes);
    fs::rename(&moved, &folder).unwrap();
    let listed = list_backups(&folder).unwrap();
    assert_eq!(listed.len(), 1);
    verify_backup(&folder.join(&listed[0].name), PASSPHRASE).unwrap();
    assert_eq!(
        Journal::open(&paths.journal).unwrap().list().unwrap().len(),
        1
    );
}

/// terminal-journal — Development isolation: a development build reads the development
/// Keychain item, which the release app never uses.
#[test]
fn development_builds_use_the_development_keychain_item() {
    assert_eq!(PASSPHRASE_ITEM, BACKUP_PASSPHRASE);
    if cfg!(debug_assertions) {
        assert_eq!(PASSPHRASE_ITEM.service, "com.throughthedays.app.dev.backup");
    }
}

/// terminal-journal — Daily backup at quit / Due backup at quit and Passphrase not remembered,
/// with the real development `diary` on a pseudo-terminal: q asks for the passphrase in hidden
/// fields, the backup is made before diary closes, and nothing it prints holds the passphrase.
#[cfg(unix)]
#[test]
fn the_real_diary_asks_for_the_passphrase_at_quit_and_makes_the_backup() {
    use std::io::Write;
    let (_directory, paths, folder) = folders();
    store_plan(&paths, Some(&folder), false);
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    // The real clock decides today's date, whose Morning is empty here.
    pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
    controller.write_all(b"q").unwrap();
    pty::wait_for(&mut controller, &mut output, "Backup passphrase");
    controller.write_all(PASSPHRASE.as_bytes()).unwrap();
    pty::wait_for(
        &mut controller,
        &mut output,
        &"•".repeat(PASSPHRASE.chars().count()),
    );
    controller.write_all(b"\r").unwrap();
    controller.write_all(PASSPHRASE.as_bytes()).unwrap();
    controller.write_all(b"\r").unwrap();
    let status = pty::wait_for_exit_reading(&mut child, &mut controller, &mut output);
    assert!(status.success(), "{status}");
    let printed = String::from_utf8_lossy(&output);
    assert!(
        printed.contains("diary closed your journal."),
        "{printed:?}"
    );
    assert!(printed.contains("Today’s backup was saved."), "{printed:?}");
    assert!(
        !printed.contains(PASSPHRASE),
        "the passphrase reached the terminal"
    );
    let listed = list_backups(&folder).unwrap();
    assert_eq!(listed.len(), 1);
    verify_backup(&folder.join(&listed[0].name), PASSPHRASE).unwrap();
    let plan = BackupPlan::load(&paths.plan).unwrap();
    assert!(plan.last_success_date.is_some());
    assert!(!plan.is_due(plan.last_success_date.as_deref().unwrap()));
}
