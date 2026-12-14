//! Flow tests of the native application state, at the interface the commands use.
//!
//! They run real temporary journals with synthetic, fictional entries and an in-memory
//! Keychain; nothing here touches the real data folder or the login Keychain. Published backups
//! use journal-core's calibrated scrypt cost, about a second per encryption or decryption.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a failed unwrap is a failed test"
)]

use super::{
    AppState, ERASE_CONFIRMATION, OPEN_FAILED, RestoreOutcome, RestoreSource, StartupState,
    backup::{BackupState, KeychainWarning},
};
use crate::{
    error::CommandError,
    keychain::fake::FakeKeychain,
    paths::{self, DataPaths},
    testing::names_in,
};
use chrono::{DateTime, Duration, TimeZone, Utc};
use journal_core::{
    BackupPlan, Entry, Error, Journal, Slot, document_text, list_backups, verify_backup,
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs,
    os::unix::fs::{FileExt, PermissionsExt},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration as Wait,
};
use tempfile::TempDir;
use zeroize::Zeroizing;

/// Frozen synthetic content of earlier schema versions, shared with journal-core's tests.
#[allow(dead_code, reason = "the shared fixtures serve several test crates")]
mod fixtures {
    include!("../../../../../crates/journal-core/tests/common/fixtures.rs");
}

const PASSPHRASE: &str = "synthetic portable backup passphrase";
const WRONG_PASSPHRASE: &str = "not the synthetic passphrase";

/// A data folder, a backup folder and a Keychain, all private to one test.
struct Fixture {
    data: TempDir,
    backups: TempDir,
    keychain: FakeKeychain,
}

impl Fixture {
    fn new() -> Self {
        Self {
            data: tempfile::tempdir().unwrap(),
            backups: tempfile::tempdir().unwrap(),
            keychain: FakeKeychain::default(),
        }
    }

    fn with_keychain(keychain: FakeKeychain) -> Self {
        Self {
            keychain,
            ..Self::new()
        }
    }

    /// Backups go to the fixture's folder, with [`PASSPHRASE`] remembered in Keychain.
    fn remembering() -> Self {
        let fixture = Self::with_keychain(FakeKeychain::holding(PASSPHRASE));
        fixture.store_plan(&BackupPlan {
            folder: Some(fixture.folder()),
            remember: true,
            ..BackupPlan::default()
        });
        fixture
    }

    /// A nested data folder, so launch must create it.
    fn paths(&self) -> DataPaths {
        DataPaths::new(
            self.data
                .path()
                .join("Application Support")
                .join("synthetic"),
        )
    }

    fn folder(&self) -> PathBuf {
        self.backups.path().to_path_buf()
    }

    /// The managed state before launch, as `setup` creates it.
    fn state(&self) -> AppState {
        AppState::new(self.paths(), Box::new(self.keychain.clone()))
    }

    fn launch(&self) -> AppState {
        self.launch_at(noon())
    }

    fn launch_at(&self, now: DateTime<Utc>) -> AppState {
        let state = self.state();
        state.launch(now);
        state
    }

    fn stored_plan(&self) -> BackupPlan {
        BackupPlan::load(&self.paths().plan).unwrap()
    }

    fn store_plan(&self, plan: &BackupPlan) {
        fs::create_dir_all(&self.paths().data_dir).unwrap();
        plan.store(&self.paths().plan).unwrap();
    }

    fn journal_bytes(&self) -> Vec<u8> {
        fs::read(self.paths().journal).unwrap()
    }

    /// A new fixture whose data folder holds a copy of the files in `data_dir`.
    fn with_files_of(data_dir: &Path) -> Self {
        let fixture = Self::new();
        let copy = fixture.paths().data_dir;
        fs::create_dir_all(&copy).unwrap();
        for entry in fs::read_dir(data_dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), copy.join(entry.file_name())).unwrap();
            }
        }
        fixture
    }
}

/// Runs `operation`, copying the data folder of `fixture` at each interruption point it reaches.
/// Each copy holds the files that a quit, a crash or a power cut at that point would leave.
fn copies_at_interruptions<T>(
    fixture: &Fixture,
    operation: impl FnOnce() -> T,
) -> (T, Vec<Fixture>) {
    let data_dir = fixture.paths().data_dir;
    let copies = Rc::new(RefCell::new(Vec::new()));
    let observed = Rc::clone(&copies);
    let result = paths::interruption::observe(
        move || {
            observed
                .borrow_mut()
                .push(Fixture::with_files_of(&data_dir))
        },
        operation,
    );
    (result, copies.take())
}

/// 22 November 2026 at noon in Paris, the default journal time zone.
fn noon() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 22, 11, 0, 0).unwrap()
}

fn secret(text: &str) -> Zeroizing<String> {
    Zeroizing::new(text.to_owned())
}

fn document(text: &str) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": text}]}]})
}

/// A new draft as the renderer sends it.
fn draft(date: &str, slot: Slot, text: &str) -> Value {
    let mut entry = Entry::draft(date, slot);
    entry.document = document(text);
    serde_json::to_value(entry).unwrap()
}

fn edited(entry: &Entry, text: &str) -> Value {
    let mut entry = entry.clone();
    entry.document = document(text);
    serde_json::to_value(entry).unwrap()
}

fn text_of(entry: &Entry) -> String {
    document_text(&entry.document)
}

fn execute(path: &Path, sql: &str) {
    rusqlite::Connection::open(path)
        .unwrap()
        .execute_batch(sql)
        .unwrap();
}

/// Writes the frozen fictional journal of schema version 2, the release before weekly reviews
/// and milestones, exactly as it stored one: an active Evening entry on 21 November 2026, an
/// earlier Evening entry of that date in the trash, and display preferences with every field
/// set.
fn version_2_journal(path: &Path) {
    let connection = rusqlite::Connection::open(path).unwrap();
    connection.execute_batch(fixtures::V2_SCHEMA).unwrap();
    for (id, revision, payload, trashed_at) in fixtures::V2_ENTRY_ROWS {
        connection
            .execute(
                fixtures::V2_INSERT_ENTRY,
                rusqlite::params![id, revision, payload, trashed_at],
            )
            .unwrap();
    }
    connection
        .execute(
            fixtures::V2_INSERT_PREFERENCES,
            [fixtures::V2_DISPLAY_PREFERENCES],
        )
        .unwrap();
}

/// Writes the frozen fictional schema-version-1 journal, with one Morning entry on 22 November
/// 2026, and returns that entry's id. Version 1 had no trash column and no perceived progress.
fn previous_journal(path: &Path) -> String {
    let connection = rusqlite::Connection::open(path).unwrap();
    connection.execute_batch(fixtures::V1_SCHEMA).unwrap();
    connection
        .execute(
            fixtures::V1_INSERT_ENTRY,
            [fixtures::V1_ENTRY_ID, fixtures::V1_ENTRY_PAYLOAD],
        )
        .unwrap();
    fixtures::V1_ENTRY_ID.to_owned()
}

/// The frozen version-1 journal with the root page of its entries damaged. Its header and
/// schema still read, so it waits for its upgrade, but no snapshot of it can be made.
fn previous_journal_with_a_damaged_page(path: &Path) {
    previous_journal(path);
    let (offset, length) = root_page(path, "journal_entries");
    damage(path, offset, length);
}

/// A version-1 journal whose only entry has a mood of 42, which validation refuses. It waits for
/// its upgrade, but its pre-migration backup fails validation.
fn previous_journal_with_an_invalid_entry(path: &Path) {
    let payload = fixtures::V1_ENTRY_PAYLOAD.replace(r#""mood":3"#, r#""mood":42"#);
    assert_ne!(payload, fixtures::V1_ENTRY_PAYLOAD);
    let connection = rusqlite::Connection::open(path).unwrap();
    connection.execute_batch(fixtures::V1_SCHEMA).unwrap();
    connection
        .execute(
            fixtures::V1_INSERT_ENTRY,
            [fixtures::V1_ENTRY_ID, payload.as_str()],
        )
        .unwrap();
}

fn newer_journal(path: &Path) {
    execute(
        path,
        "CREATE TABLE journal_entries(id TEXT PRIMARY KEY,entry_date TEXT NOT NULL,slot TEXT NOT NULL,revision INTEGER NOT NULL,payload TEXT NOT NULL,trashed_at INTEGER NULL);
         CREATE TABLE preferences(key TEXT PRIMARY KEY,value TEXT NOT NULL);
         PRAGMA user_version=99;",
    );
}

fn foreign_database(path: &Path) {
    execute(
        path,
        "CREATE TABLE notes(id INTEGER PRIMARY KEY, body TEXT); PRAGMA user_version=3;",
    );
}

/// Overwrites `length` bytes at `offset` with a synthetic damage pattern, as a failing disk can.
fn damage(path: &Path, offset: u64, length: usize) {
    let file = fs::OpenOptions::new().write(true).open(path).unwrap();
    file.write_all_at(&vec![0xA5; length], offset).unwrap();
    file.sync_all().unwrap();
}

/// Writes a closed journal with one synthetic entry, then damages its file header.
fn damaged_header(path: &Path) {
    let journal = Journal::open(path).unwrap();
    let mut entry = Entry::draft("2026-11-20", Slot::Morning);
    entry.document = document("Synthetic entry on a damaged disk.");
    journal.save(entry).unwrap();
    drop(journal);
    damage(path, 0, 16);
}

/// Writes plain text where the journal database belongs.
fn not_a_database(path: &Path) {
    fs::write(path, "Synthetic plain text where the journal should be.").unwrap();
}

/// Byte offset and size of the root page of `table` in the closed database at `path`.
fn root_page(path: &Path, table: &str) -> (u64, usize) {
    let connection = rusqlite::Connection::open(path).unwrap();
    let page_size: i64 = connection
        .pragma_query_value(None, "page_size", |row| row.get(0))
        .unwrap();
    let root: i64 = connection
        .query_row(
            "SELECT rootpage FROM sqlite_master WHERE name=?1",
            [table],
            |row| row.get(0),
        )
        .unwrap();
    (
        u64::try_from((root - 1) * page_size).unwrap(),
        usize::try_from(page_size).unwrap(),
    )
}

/// Saves 40 synthetic entries on 20 dates, enough to fill several database pages.
fn fill(app: &AppState) {
    for index in 0..40 {
        let slot = if index % 2 == 0 {
            Slot::Morning
        } else {
            Slot::Evening
        };
        let date = format!("2026-10-{:02}", 1 + index / 2);
        let text = format!("Synthetic entry {index}: a fictional paragraph for several pages.");
        app.lock().save_entry(draft(&date, slot, &text)).unwrap();
    }
}

/// terminal-journal — Exclusive ownership at launch and desktop-shell One running copy /
/// Desktop app and terminal journal: while `diary` owns the data folder, through the same lock
/// it claims with `journal_host::ownership`, the desktop refuses, names both programs and
/// changes nothing; it opens once `diary` has released the folder.
#[test]
fn the_desktop_refuses_while_diary_holds_the_data_folder() {
    let fixture = Fixture::new();
    let first = fixture.launch();
    let entry = first
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic entry."))
        .unwrap();
    drop(first);
    let journal = fs::read(&fixture.paths().journal).unwrap();
    let diary = journal_host::ownership::lock_data_folder(&fixture.paths().data_dir).unwrap();
    let blocked = fixture.launch();
    let status = blocked.startup_status();
    assert_eq!(status.state, StartupState::Failed);
    assert_eq!(
        status.message.as_deref(),
        Some(
            "This journal is already open in Through the Days or diary. Quit the other program, then try again."
        )
    );
    assert_eq!(fs::read(&fixture.paths().journal).unwrap(), journal);
    assert!(!fixture.paths().plan.exists());
    drop(diary);
    assert_eq!(blocked.retry_startup(noon()).state, StartupState::Ready);
    assert_eq!(blocked.lock().list_entries().unwrap(), vec![entry]);
}

#[test]
fn a_data_folder_owner_blocks_another_state_before_cleanup_or_mutation() {
    let fixture = Fixture::new();
    let owner = fixture.launch();
    let entry = owner
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic owned journal.",
        ))
        .unwrap();
    let temporary = fixture.paths().data_dir.join(".ttd-incomplete-busy-owner");
    fs::write(&temporary, "Synthetic in-progress backup.").unwrap();
    let blocked = fixture.launch();
    assert_eq!(blocked.startup_status().state, StartupState::Failed);
    assert!(temporary.is_file());
    assert!(
        blocked
            .lock()
            .save_entry(draft("2026-11-23", Slot::Morning, "Must not be written."))
            .is_err()
    );
    assert!(
        blocked
            .choose_backup_folder(fixture.folder(), noon())
            .is_err()
    );
    assert!(
        blocked
            .set_backup_passphrase(secret(PASSPHRASE), true, noon())
            .is_err()
    );
    assert!(blocked.erase_app_data(ERASE_CONFIRMATION, noon()).is_err());
    assert!(
        blocked
            .restore_backup(RestoreSource::Picked, PASSPHRASE, true, noon)
            .is_err()
    );
    assert_eq!(owner.lock().list_entries().unwrap(), vec![entry.clone()]);
    assert!(!fixture.paths().plan.exists());
    assert!(temporary.is_file());
    drop(owner);
    assert_eq!(blocked.retry_startup(noon()).state, StartupState::Ready);
    assert!(!temporary.exists());
    assert_eq!(blocked.lock().list_entries().unwrap(), vec![entry]);
}

#[test]
fn retry_after_the_owner_exits_recovers_the_remembered_backup_passphrase() {
    let fixture = Fixture::remembering();
    let owner = fixture.launch();
    let blocked = fixture.launch();
    assert_eq!(blocked.startup_status().state, StartupState::Failed);
    drop(owner);

    assert_eq!(blocked.retry_startup(noon()).state, StartupState::Ready);
    let status = blocked.backup_status(noon());
    assert!(status.remembered && status.passphrase_available);
    assert_eq!(
        blocked.run_daily_backup(noon).unwrap().state,
        BackupState::UpToDate
    );
    let backup = blocked.list_backups().unwrap().remove(0);
    verify_backup(&fixture.folder().join(backup.name), PASSPHRASE).unwrap();
}

#[test]
fn retry_after_the_owner_exits_protects_and_upgrades_a_schema_six_journal() {
    let fixture = Fixture::remembering();
    execute(
        &fixture.paths().journal,
        include_str!("../../../../../crates/journal-core/tests/common/schema-v6.sql"),
    );
    // Holding the folder, rather than opening it, leaves its actual previous schema intact.
    let owner = crate::single_instance::lock_data_folder(&fixture.paths().data_dir).unwrap();
    let before = fixture.journal_bytes();
    let blocked = fixture.launch();
    assert_eq!(blocked.startup_status().state, StartupState::Failed);
    assert_eq!(fixture.journal_bytes(), before);
    drop(owner);

    assert_eq!(blocked.retry_startup(noon()).state, StartupState::Ready);
    assert_eq!(
        journal_core::schema_version(&fixture.paths().journal).unwrap(),
        Some(13)
    );
    assert_eq!(blocked.lock().list_entries().unwrap().len(), 2);
    let backups = blocked.list_backups().unwrap();
    assert_eq!(backups.len(), 1);
    verify_backup(&fixture.folder().join(&backups[0].name), PASSPHRASE).unwrap();
}

fn retry_keychain_read_preserves_writing_and_the_new_choice(forget: bool) {
    const NEW: &str = "synthetic replacement during startup retry";
    let fixture = Fixture::remembering();
    let owner = fixture.launch();
    let app = Arc::new(fixture.launch());
    assert_eq!(app.startup_status().state, StartupState::Failed);
    drop(owner);
    fixture.keychain.show_read_prompt();
    let retrying = thread::spawn({
        let app = Arc::clone(&app);
        move || app.retry_startup(noon())
    });
    fixture.keychain.wait_for_prompt();
    // Keep the earlier remembered value in Keychain to test that its late read is discarded.
    fixture.keychain.contents().failing = true;
    let (sent, received) = mpsc::channel();
    let changing = thread::spawn({
        let app = Arc::clone(&app);
        move || {
            let startup = app.startup_status();
            let saved = app.lock().save_entry(draft(
                "2026-11-22",
                Slot::Morning,
                "Synthetic writing while the retry waits for Keychain.",
            ));
            let changed = if forget {
                app.forget_backup_passphrase(noon())
            } else {
                app.set_backup_passphrase(secret(NEW), true, noon())
            };
            sent.send((startup, saved, changed)).unwrap();
        }
    });
    let result = received.recv_timeout(Wait::from_secs(5));
    fixture.keychain.contents().failing = false;
    fixture.keychain.answer();
    assert_eq!(retrying.join().unwrap().state, StartupState::Ready);
    changing.join().unwrap();
    let (startup, saved, changed) = result.expect("writing or the new choice waited for Keychain");
    assert_eq!(startup.state, StartupState::Ready);
    assert_eq!(app.lock().list_entries().unwrap(), vec![saved.unwrap()]);
    let changed = changed.unwrap();
    assert!(!changed.remembered && !changed.keychain_pending);
    let status = app.backup_status(noon());
    assert_eq!(status.passphrase_available, !forget);
    assert!(!status.remembered && !status.keychain_pending);
    if forget {
        assert_eq!(status.state, BackupState::NeedsPassphrase);
    } else {
        assert_eq!(
            app.run_daily_backup(noon).unwrap().state,
            BackupState::UpToDate
        );
        let backup = app.list_backups().unwrap().remove(0);
        verify_backup(&fixture.folder().join(backup.name), NEW).unwrap();
    }
}

#[test]
fn retry_keychain_read_allows_writing_and_a_new_passphrase() {
    retry_keychain_read_preserves_writing_and_the_new_choice(false);
}

#[test]
fn retry_keychain_read_allows_writing_and_never_revives_a_forgotten_passphrase() {
    retry_keychain_read_preserves_writing_and_the_new_choice(true);
}

#[test]
fn a_data_folder_owner_survives_erasure_and_separate_folders_are_independent() {
    let fixture = Fixture::new();
    let owner = fixture.launch();
    owner.erase_app_data(ERASE_CONFIRMATION, noon()).unwrap();
    let other = Fixture::new();
    assert_eq!(other.launch().startup_status().state, StartupState::Ready);
    assert_eq!(
        fixture.launch().startup_status().state,
        StartupState::Failed
    );
    drop(owner);
    assert_eq!(fixture.launch().startup_status().state, StartupState::Ready);
}

#[test]
fn concurrent_launches_have_exactly_one_data_folder_owner() {
    let fixture = Fixture::new();
    let barrier = Arc::new(std::sync::Barrier::new(3));
    let (send, receive) = mpsc::channel();
    thread::scope(|scope| {
        for _ in 0..2 {
            let barrier = Arc::clone(&barrier);
            let send = send.clone();
            let fixture = &fixture;
            scope.spawn(move || {
                let state = fixture.state();
                barrier.wait();
                state.launch(noon());
                send.send(state).unwrap();
            });
        }
        barrier.wait();
    });
    let states = [receive.recv().unwrap(), receive.recv().unwrap()];
    assert_eq!(
        states
            .iter()
            .filter(|state| state.startup_status().state == StartupState::Ready)
            .count(),
        1
    );
    assert_eq!(
        states
            .iter()
            .filter(|state| state.startup_status().state == StartupState::Failed)
            .count(),
        1
    );
}

/// desktop-shell — One running copy / Desktop app and terminal journal: the refusal names both
/// programs, since the lock does not tell which one holds the folder.
#[test]
fn a_refused_launch_names_both_programs_that_can_own_the_folder() {
    let fixture = Fixture::new();
    let owner = fixture.launch();
    let refused = fixture.launch();
    let status = refused.startup_status();
    assert_eq!(status.state, StartupState::Failed);
    let message = status.message.unwrap();
    assert!(message.contains("Through the Days"), "{message}");
    assert!(message.contains("diary"), "{message}");
    drop(owner);
}

#[test]
fn a_data_folder_lock_error_never_opens_or_cleans_the_journal() {
    let fixture = Fixture::new();
    let folder = fixture.paths().data_dir;
    fs::create_dir_all(folder.join(crate::single_instance::DATA_LOCK_FILE)).unwrap();
    let temporary = folder.join(".ttd-incomplete-do-not-clean");
    fs::write(&temporary, "Synthetic pending write.").unwrap();
    let state = fixture.launch();
    assert_eq!(state.startup_status().state, StartupState::Failed);
    assert!(!fixture.paths().journal.exists());
    assert!(temporary.is_file());
    assert!(state.erase_app_data(ERASE_CONFIRMATION, noon()).is_err());
    assert!(temporary.is_file());
}

fn ready_with_backups(fixture: &Fixture) -> AppState {
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    app
}

/// A journal with one synthetic Evening entry, backed up once: its fixture, which holds the
/// backup folder, the entry and the backup file.
fn backed_up_evening() -> (Fixture, Entry, PathBuf) {
    let original = Fixture::new();
    let app = ready_with_backups(&original);
    let kept = app
        .lock()
        .save_entry(draft(
            "2026-11-21",
            Slot::Evening,
            "Synthetic evening to recover.",
        ))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = original
        .folder()
        .join(app.list_backups().unwrap().remove(0).name);
    (original, kept, backup)
}

/// Launches `fixture` on another thread, as the app's setup does, so the test can act while the
/// launch waits, for example for a Keychain prompt.
fn launch_in_background(fixture: &Fixture) -> (Arc<AppState>, thread::JoinHandle<()>) {
    let app = Arc::new(fixture.state());
    let launching = {
        let app = Arc::clone(&app);
        thread::spawn(move || app.launch(noon()))
    };
    (app, launching)
}

/// Registers `count` newer stand-in files, so the folder's retention window is full (D-009).
/// They are never decrypted: pruning only checks the digest of files it deletes.
fn register_stand_ins(folder: &Path, after: i64, count: i64) {
    let registry_path = folder.join(".through-the-days-backups.json");
    let mut registry: Value = serde_json::from_slice(&fs::read(&registry_path).unwrap()).unwrap();
    let backups = registry["backups"].as_array_mut().unwrap();
    for index in 1..=count {
        let created_at = after + index;
        let name = format!("ttd-{created_at}-synthetic-stand-in.ttd.age");
        fs::write(folder.join(&name), b"synthetic stand-in").unwrap();
        backups.push(json!({"name": name, "createdAt": created_at, "sha256": "0".repeat(64)}));
    }
    fs::write(registry_path, serde_json::to_vec(&registry).unwrap()).unwrap();
}

#[test]
fn first_launch_opens_an_empty_journal_and_asks_for_a_backup_folder() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let location = fixture.paths().data_dir.display().to_string();
    assert_eq!(
        serde_json::to_value(app.startup_status()).unwrap(),
        json!({"state": "ready", "fromVersion": null, "message": null, "dataLocation": location})
    );
    assert!(fixture.paths().journal.is_file());
    assert_eq!(app.lock().today(noon()).unwrap(), "2026-11-22");
    assert!(app.lock().list_entries().unwrap().is_empty());
    assert!(app.list_backups().unwrap().is_empty());
    assert_eq!(
        serde_json::to_value(app.backup_status(noon())).unwrap(),
        json!({
            "state": "needsFolder", "folderName": null, "folderPath": null,
            "passphraseAvailable": false, "remembered": false, "keychainPending": false,
            "keychainWarning": null, "settingsNotSaved": false, "lastSuccessDate": null,
            "lastSuccessAt": null, "lastError": null, "retentionWarning": false, "backupCount": 0
        })
    );
}

#[test]
fn acknowledged_entries_and_preferences_survive_a_new_session() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    // Multilingual fixture: user-authored text is stored exactly as typed.
    let text = "Synthetic morning note. Multilingual fixture: café, ελληνικά, 日本語.";
    let saved = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, text))
        .unwrap();
    assert_eq!(saved.revision, 1);
    let mut preferences = serde_json::to_value(app.lock().preferences().unwrap()).unwrap();
    preferences["timeZone"] = json!("America/New_York");
    preferences["theme"] = json!("dark");
    preferences["textScale"] = json!(130);
    let stored = app.lock().set_preferences(preferences).unwrap();
    assert_eq!((stored.theme.as_str(), stored.text_scale), ("dark", 130));
    drop(app);

    let app = fixture.launch();
    let core = app.lock();
    let reopened = core.journal().unwrap().get(&saved.id).unwrap();
    assert_eq!(text_of(&reopened), text);
    assert_eq!(core.entries_on("2026-11-22").unwrap(), vec![saved]);
    let preferences = core.preferences().unwrap();
    assert_eq!(
        (preferences.theme.as_str(), preferences.text_scale),
        ("dark", 130)
    );
    // 03:00 UTC on 23 November is still 22 November in the journal's time zone.
    let late = Utc.with_ymd_and_hms(2026, 11, 23, 3, 0, 0).unwrap();
    assert_eq!(core.today(late).unwrap(), "2026-11-22");
}

#[test]
fn malformed_input_is_refused_with_english_errors_and_changes_nothing() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let core = app.lock();
    let saved = core
        .save_entry(draft(
            "2026-11-22",
            Slot::Evening,
            "Synthetic evening note.",
        ))
        .unwrap();
    let entry = serde_json::to_value(&saved).unwrap();
    for (field, value, code) in [
        ("mood", json!(2.5), "score"),
        ("energy", json!("high"), "score"),
        ("pride", json!(11), "score"),
        ("progress", json!(0), "score"),
        ("emotion", json!("synthetic-unknown-emotion"), "emotion"),
        ("date", json!("22/11/2026"), "date"),
        ("unexpected", json!(true), "document"),
    ] {
        let mut attempt = entry.clone();
        attempt[field] = value;
        let error = core.save_entry(attempt).unwrap_err();
        assert_eq!(error.code, code, "{field}");
        assert!(error.message.ends_with('.'), "{field}");
    }
    assert_eq!(core.journal().unwrap().get(&saved.id).unwrap(), saved);
    for (field, value, code) in [
        ("timeZone", json!("Synthetic/Nowhere"), "date"),
        ("theme", json!("synthetic"), "document"),
        ("textScale", json!(120), "document"),
    ] {
        let mut preferences = serde_json::to_value(core.preferences().unwrap()).unwrap();
        preferences[field] = value;
        assert_eq!(
            core.set_preferences(preferences).unwrap_err().code,
            code,
            "{field}"
        );
    }
    assert_eq!(core.entries_on("2026-02-30").unwrap_err().code, "date");

    let mut valid = entry;
    valid["mood"] = json!(0);
    valid["energy"] = json!(10);
    assert_eq!(core.save_entry(valid).unwrap().revision, 2);
}

#[test]
fn trash_restores_free_slots_and_reports_occupied_ones() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let core = app.lock();
    let first = core
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "First synthetic morning.",
        ))
        .unwrap();
    core.trash_entry(&first.id, first.revision, noon()).unwrap();
    let trash = core.list_trash().unwrap();
    assert_eq!(trash.len(), 1);
    assert_eq!(trash[0].deleted_at, noon().timestamp());
    assert_eq!(trash[0].expires_at, noon().timestamp() + 30 * 86_400);

    let replacement = core
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Replacement synthetic morning.",
        ))
        .unwrap();
    assert_eq!(
        core.restore_entry(&first.id, noon()).unwrap_err().code,
        "occupied"
    );
    core.delete_entry_permanently(&first.id).unwrap();
    assert!(core.list_trash().unwrap().is_empty());
    assert_eq!(
        core.delete_entry_permanently(&first.id).unwrap_err().code,
        "notFound"
    );
    assert_eq!(core.list_entries().unwrap(), vec![replacement]);
}

/// local-data-protection — Retention expires: ordinary restoration is unavailable as soon as
/// the 30 days have passed, even while the app is open and before the next purge.
#[test]
fn trash_past_its_thirty_days_cannot_be_restored_even_before_the_purge() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let core = app.lock();
    let morning = core
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic morning."))
        .unwrap();
    let evening = core
        .save_entry(draft("2026-11-22", Slot::Evening, "Synthetic evening."))
        .unwrap();
    core.trash_entry(&morning.id, morning.revision, noon())
        .unwrap();
    core.trash_entry(&evening.id, evening.revision, noon())
        .unwrap();
    let expiry = noon() + Duration::days(30);
    assert_eq!(
        core.restore_entry(&morning.id, expiry).unwrap_err(),
        CommandError::from(Error::NotFound)
    );
    let restored = core
        .restore_entry(&evening.id, expiry - Duration::seconds(1))
        .unwrap();
    assert_eq!(text_of(&restored), "Synthetic evening.");
}

#[test]
fn expired_trash_is_purged_when_the_journal_opens() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let entry = app
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Evening,
            "Synthetic entry to delete.",
        ))
        .unwrap();
    app.lock()
        .trash_entry(&entry.id, entry.revision, noon())
        .unwrap();
    drop(app);
    let app = fixture.launch_at(noon() + Duration::days(30) - Duration::seconds(1));
    assert_eq!(app.lock().list_trash().unwrap().len(), 1);
    drop(app);
    let app = fixture.launch_at(noon() + Duration::days(30));
    assert!(app.lock().list_trash().unwrap().is_empty());
}

#[test]
fn an_older_journal_waits_for_its_protected_upgrade_without_being_changed() {
    let fixture = Fixture::new();
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    let id = previous_journal(&fixture.paths().journal);
    let original = fixture.journal_bytes();
    let app = fixture.launch();
    let startup = app.startup_status();
    assert_eq!(startup.state, StartupState::NeedsMigration);
    assert_eq!(startup.from_version, Some(1));
    assert_eq!(startup.message, None);

    // The journal waits for the upgrade; backup settings stay available. Each guard is released
    // at the end of its own statement, so no statement takes the journal twice.
    let listing = app.lock().list_entries().unwrap_err();
    let saving = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Evening, "Synthetic."))
        .unwrap_err();
    let waiting = [
        listing,
        saving,
        app.run_daily_backup(noon).unwrap_err(),
        app.backup_now(noon).unwrap_err(),
    ];
    assert!(
        waiting
            .iter()
            .all(|error| *error == CommandError::not_ready())
    );
    assert_eq!(app.backup_status(noon()).state, BackupState::NeedsFolder);
    // A restore does not wait for the upgrade: it is a way out, which needs a backup to restore.
    let error = app
        .lock()
        .restore_backup(
            RestoreSource::Registered {
                name: "ttd-1795363200-synthetic.ttd.age".into(),
            },
            PASSPHRASE,
            false,
            noon(),
        )
        .unwrap_err();
    assert_eq!(error, CommandError::needs_folder());
    let error = app
        .migrate_journal(Some(secret(PASSPHRASE)), false, noon())
        .unwrap_err();
    assert_eq!(error.code, "needsFolder");
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    let error = app
        .migrate_journal(Some(secret("too short")), false, noon())
        .unwrap_err();
    assert_eq!(error.code, "passphrase");
    assert_eq!(fixture.journal_bytes(), original);

    let startup = app
        .migrate_journal(Some(secret(PASSPHRASE)), false, noon())
        .unwrap();
    assert_eq!(startup.state, StartupState::Ready);
    assert_eq!(startup.from_version, None);
    let entry = app.lock().journal().unwrap().get(&id).unwrap();
    // The frozen version-1 payload, with perceived progress recorded as missing.
    assert_eq!(entry.progress, None);
    assert_eq!(entry.mood, Some(3));
    assert_eq!(
        (entry.date.as_str(), entry.slot),
        ("2026-11-22", Slot::Morning)
    );
    assert_eq!(text_of(&entry), "Synthetic previous journal.");
    assert_eq!(
        entry.reflection.difficulty,
        "Synthetic difficulty from the previous version."
    );
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
    let status = app.backup_status(noon());
    assert!(status.passphrase_available);
    assert!(!status.remembered);
    assert_eq!(fixture.keychain.contents().item, None);
    // Asking again after the upgrade changes nothing.
    let again = app
        .migrate_journal(Some(secret(PASSPHRASE)), false, noon())
        .unwrap();
    assert_eq!(again, startup);
}

#[test]
fn an_older_journal_upgrades_at_launch_when_its_backup_can_be_made() {
    let fixture = Fixture::remembering();
    let id = previous_journal(&fixture.paths().journal);
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    assert_eq!(
        text_of(&app.lock().journal().unwrap().get(&id).unwrap()),
        "Synthetic previous journal."
    );
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
}

/// local-persistence — Safe migrations / Upgrade fictional database, from a journal exactly as
/// the release before weekly reviews stored it: launch reports version 2 and leaves the journal
/// unchanged while no backup of it can be made, then a launch with a backup folder and the
/// remembered passphrase upgrades it with its entries, trash and preferences.
#[test]
fn a_version_2_journal_reports_its_version_then_upgrades_at_launch() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    version_2_journal(&fixture.paths().journal);
    let original = fixture.journal_bytes();
    let app = fixture.launch();
    let startup = app.startup_status();
    assert_eq!(startup.state, StartupState::NeedsMigration);
    assert_eq!(startup.from_version, Some(2));
    assert_eq!(startup.message, None);
    assert_eq!(fixture.journal_bytes(), original);
    drop(app);

    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.folder()),
        remember: true,
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    let core = app.lock();
    let entries = core.list_entries().unwrap();
    assert_eq!(
        entries,
        [serde_json::from_str::<Entry>(fixtures::V2_ENTRY_PAYLOAD).unwrap()]
    );
    let trash = core.list_trash().unwrap();
    assert_eq!(
        (trash.len(), trash[0].entry.id.as_str(), trash[0].deleted_at),
        (1, fixtures::V2_TRASHED_ENTRY_ID, fixtures::V2_TRASHED_AT)
    );
    assert!(entries[0].include_in_insights && trash[0].entry.include_in_insights);
    let preferences = core.preferences().unwrap();
    assert_eq!(
        (
            preferences.time_zone.as_str(),
            preferences.theme.as_str(),
            preferences.text_scale
        ),
        ("Europe/London", "dark", 130)
    );
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
}

#[test]
fn an_upgrade_that_cannot_back_up_at_launch_waits_with_an_explanation() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.backups.path().join("unplugged synthetic drive")),
        remember: true,
        ..BackupPlan::default()
    });
    previous_journal(&fixture.paths().journal);
    let original = fixture.journal_bytes();
    let app = fixture.launch();
    let startup = app.startup_status();
    assert_eq!(startup.state, StartupState::NeedsMigration);
    assert_eq!(startup.from_version, Some(1));
    assert_eq!(startup.message, Some(Error::BackupFolder.to_string()));
    assert_eq!(fixture.journal_bytes(), original);
}

/// local-data-protection — Recoverable pre-migration backup: once the folder is back, the
/// upgrade runs again with the passphrase already in the session, which stays remembered.
#[test]
fn retrying_an_upgrade_with_the_session_passphrase_keeps_it_remembered() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    let drive = fixture.backups.path().join("unplugged synthetic drive");
    fixture.store_plan(&BackupPlan {
        folder: Some(drive.clone()),
        remember: true,
        ..BackupPlan::default()
    });
    previous_journal(&fixture.paths().journal);
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::NeedsMigration);
    let status = app.backup_status(noon());
    assert!(status.passphrase_available && status.remembered);

    fs::create_dir(&drive).unwrap();
    // `remember` false is not a request to forget: a retry never removes the Keychain item.
    let startup = app.migrate_journal(None, false, noon()).unwrap();
    assert_eq!(startup.state, StartupState::Ready);
    assert_eq!(list_backups(&drive).unwrap().len(), 1);
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
    assert!(fixture.stored_plan().remember);
    assert!(app.backup_status(noon()).remembered);
}

#[test]
fn an_upgrade_without_a_new_passphrase_needs_the_one_in_the_session() {
    let fixture = Fixture::new();
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    previous_journal(&fixture.paths().journal);
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    assert_eq!(
        app.migrate_journal(None, true, noon()).unwrap_err(),
        CommandError::needs_passphrase()
    );
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    // Asked to remember it, the retry stores the session passphrase in Keychain.
    let startup = app.migrate_journal(None, true, noon()).unwrap();
    assert_eq!(startup.state, StartupState::Ready);
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
    assert!(fixture.stored_plan().remember);
}

/// local-data-protection — Backup settings cannot be saved after a passphrase change, on the
/// protected-upgrade screen: they never stop an upgrade whose passphrase the session and Keychain
/// already hold, whether it is typed on the upgrade screen or already in the session.
#[test]
fn an_upgrade_goes_on_when_the_backup_settings_cannot_be_saved() {
    for typed in [true, false] {
        let fixture = Fixture::new();
        fixture.store_plan(&BackupPlan {
            folder: Some(fixture.folder()),
            ..BackupPlan::default()
        });
        previous_journal(&fixture.paths().journal);
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, StartupState::NeedsMigration);
        if !typed {
            app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
                .unwrap();
        }
        // A folder in place of the backup settings, so they cannot be replaced.
        fs::remove_file(&fixture.paths().plan).unwrap();
        fs::create_dir(&fixture.paths().plan).unwrap();

        let startup = app
            .migrate_journal(typed.then(|| secret(PASSPHRASE)), true, noon())
            .unwrap();
        assert_eq!(startup.state, StartupState::Ready, "typed: {typed}");
        assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
        assert_eq!(
            fixture.keychain.contents().item.as_deref(),
            Some(PASSPHRASE)
        );
        let status = app.backup_status(noon());
        assert!(status.passphrase_available && status.remembered);
    }
}

/// local-data-protection — Recoverable pre-migration backup: when the older journal itself stops
/// its pre-migration backup, the failed upgrade leaves it unchanged and waiting, and a backup
/// file then replaces it from the upgrade screen; the older journal is kept aside, never deleted.
#[test]
fn an_older_journal_that_cannot_be_backed_up_is_kept_aside_and_replaced_from_a_backup_file() {
    let (_original, kept, backup) = backed_up_evening();

    for (create, cause) in [
        (
            previous_journal_with_a_damaged_page as fn(&Path),
            Error::Damaged,
        ),
        (
            previous_journal_with_an_invalid_entry,
            Error::BackupValidation,
        ),
    ] {
        let fixture = Fixture::new();
        let data_dir = fixture.paths().data_dir;
        fs::create_dir_all(&data_dir).unwrap();
        create(&fixture.paths().journal);
        let older = fixture.journal_bytes();
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, StartupState::NeedsMigration);
        app.choose_backup_folder(fixture.folder(), noon()).unwrap();
        let error = app
            .migrate_journal(Some(secret(PASSPHRASE)), false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::from(cause));
        assert_eq!(fixture.journal_bytes(), older, "{cause:?}");
        let startup = app.startup_status();
        assert_eq!(
            (startup.state, startup.from_version),
            (StartupState::NeedsMigration, Some(1))
        );
        assert!(list_backups(&fixture.folder()).unwrap().is_empty());

        app.lock().pick_restore_file(Some(backup.clone()));
        // A wrong passphrase moves nothing.
        let error = app
            .lock()
            .restore_backup(RestoreSource::Picked, WRONG_PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::from(Error::Restore));
        assert_eq!(fixture.journal_bytes(), older, "{cause:?}");
        assert_eq!(app.startup_status().state, StartupState::NeedsMigration);

        let outcome = app
            .lock()
            .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
            .unwrap();
        let name = format!("journal.unreadable-{}.sqlite", noon().timestamp());
        assert_eq!(
            outcome,
            RestoreOutcome {
                entries: 1,
                safety_backup: false,
                set_aside: Some(name.clone())
            }
        );
        assert_eq!(fs::read(data_dir.join(&name)).unwrap(), older, "{cause:?}");
        let startup = app.startup_status();
        assert_eq!(
            (startup.state, startup.from_version, startup.message),
            (StartupState::Ready, None, None)
        );
        assert_eq!(app.lock().list_entries().unwrap(), vec![kept.clone()]);
        drop(app);

        // The restored journal opens at the next launch; the older one stays aside, unchanged.
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, StartupState::Ready);
        assert_eq!(app.lock().list_entries().unwrap(), vec![kept.clone()]);
        assert_eq!(fs::read(data_dir.join(&name)).unwrap(), older, "{cause:?}");
    }
}

#[test]
fn newer_or_foreign_databases_are_unsupported_and_left_unchanged_until_erased() {
    for create in [newer_journal as fn(&Path), foreign_database] {
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.paths().data_dir).unwrap();
        create(&fixture.paths().journal);
        let original = fixture.journal_bytes();
        let app = fixture.launch();
        let startup = app.startup_status();
        assert_eq!(startup.state, StartupState::Unsupported);
        assert_eq!(startup.message, Some(Error::Unsupported.to_string()));
        assert_eq!(
            app.lock().today(noon()).unwrap_err(),
            CommandError::not_ready()
        );
        // Trying again leaves it unsupported and unchanged.
        assert_eq!(app.retry_startup(noon()), startup);
        assert_eq!(fixture.journal_bytes(), original);
        // Erasing application data is one way back to a usable, empty journal.
        let startup = app.erase_app_data(ERASE_CONFIRMATION, noon()).unwrap();
        assert_eq!(startup.state, StartupState::Ready);
        assert!(app.lock().list_entries().unwrap().is_empty());
    }
}

/// local-data-protection — Safe restore: a damaged journal file is reported as damage, which a
/// backup can repair, and is never changed by opening it again.
#[test]
fn a_damaged_journal_file_reports_a_failed_start_that_explains_the_damage() {
    for create in [damaged_header as fn(&Path), not_a_database] {
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.paths().data_dir).unwrap();
        create(&fixture.paths().journal);
        let original = fixture.journal_bytes();
        let app = fixture.launch();
        let startup = app.startup_status();
        assert_eq!(startup.state, StartupState::Failed);
        assert_eq!(startup.message, Some(Error::Damaged.to_string()));
        assert_eq!(app.retry_startup(noon()), startup);
        assert_eq!(fixture.journal_bytes(), original);
    }
}

#[test]
fn an_unusable_data_folder_reports_a_failed_start() {
    let fixture = Fixture::new();
    let data_dir = fixture.paths().data_dir;
    fs::create_dir_all(data_dir.parent().unwrap()).unwrap();
    fs::write(&data_dir, b"synthetic file where the data folder belongs").unwrap();
    let app = fixture.launch();
    let startup = app.startup_status();
    assert_eq!(startup.state, StartupState::Failed);
    assert_eq!(startup.message.as_deref(), Some(OPEN_FAILED));
    assert_eq!(
        app.lock().list_entries().unwrap_err(),
        CommandError::not_ready()
    );
}

/// The cause of a failed start, such as another process holding the file, can go away while the
/// app stays open: trying again opens the journal then.
#[test]
fn trying_again_opens_the_journal_once_the_cause_of_a_failed_start_is_gone() {
    let fixture = Fixture::new();
    let data_dir = fixture.paths().data_dir;
    fs::create_dir_all(data_dir.parent().unwrap()).unwrap();
    fs::write(&data_dir, b"synthetic file where the data folder belongs").unwrap();
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Failed);
    assert_eq!(app.retry_startup(noon()).state, StartupState::Failed);

    fs::remove_file(&data_dir).unwrap();
    let startup = app.retry_startup(noon());
    assert_eq!(startup.state, StartupState::Ready);
    assert_eq!(startup.message, None);
    assert_eq!(app.startup_status(), startup);
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic note."))
        .unwrap();
    // Once the journal is open, trying again changes nothing.
    assert_eq!(app.retry_startup(noon()), startup);
    assert_eq!(app.lock().list_entries().unwrap().len(), 1);
}

#[test]
fn backup_status_follows_the_folder_passphrase_and_todays_result() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    assert_eq!(app.backup_now(noon).unwrap_err().code, "needsFolder");
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::NeedsFolder
    );

    let status = app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert_eq!(
        status.folder_path,
        Some(fixture.folder().display().to_string())
    );
    assert_eq!(
        status.folder_name.as_deref(),
        fixture.folder().file_name().and_then(|name| name.to_str())
    );
    assert_eq!(fixture.stored_plan().folder, Some(fixture.folder()));
    assert_eq!(app.backup_now(noon).unwrap_err().code, "needsPassphrase");
    // A due backup without its passphrase is pending, not an error, and writing continues.
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::NeedsPassphrase
    );
    let entry = app
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic entry worth keeping.",
        ))
        .unwrap();
    let error = app
        .set_backup_passphrase(secret("eleven char"), false, noon())
        .unwrap_err();
    assert_eq!(error.code, "passphrase");

    let status = app
        .set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    assert_eq!(status.state, BackupState::Due);
    assert!(status.passphrase_available && !status.remembered);

    let status = app.run_daily_backup(noon).unwrap();
    assert_eq!(status.state, BackupState::UpToDate);
    assert_eq!(status.last_success_date.as_deref(), Some("2026-11-22"));
    assert_eq!(status.last_success_at, Some(noon().timestamp()));
    assert_eq!(status.last_error, None);
    assert_eq!(status.backup_count, 1);
    assert_eq!(
        fixture.stored_plan().last_success_date.as_deref(),
        Some("2026-11-22")
    );
    // Later the same day nothing new is published.
    let later = app
        .run_daily_backup(|| noon() + Duration::hours(3))
        .unwrap();
    assert_eq!(later, status);
    assert_eq!(app.list_backups().unwrap().len(), 1);
    assert_eq!(app.lock().journal().unwrap().get(&entry.id).unwrap(), entry);
}

#[test]
fn a_failed_backup_stays_visible_until_the_settings_change() {
    let fixture = Fixture::new();
    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.backups.path().join("unplugged synthetic drive")),
        last_success_date: Some("2026-11-21".into()),
        last_success_at: Some(noon().timestamp() - 86_400),
        retention_warning: true,
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    let status = app.run_daily_backup(noon).unwrap();
    assert_eq!(status.state, BackupState::Failed);
    assert_eq!(
        status.last_error,
        Some(CommandError::from(Error::BackupFolder))
    );
    assert_eq!(status.last_success_date.as_deref(), Some("2026-11-21"));
    assert_eq!(app.backup_now(noon).unwrap_err().code, "backupFolder");
    // No success is recorded for a failed attempt.
    assert_eq!(
        fixture.stored_plan().last_success_date.as_deref(),
        Some("2026-11-21")
    );

    // Results that described the previous folder are forgotten with it.
    let status = app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    assert_eq!(status.state, BackupState::Due);
    assert_eq!(status.last_error, None);
    assert_eq!(status.last_success_date, None);
    assert_eq!(status.last_success_at, None);
    assert!(!status.retention_warning);
    // Choosing the same folder again changes nothing.
    assert_eq!(
        app.choose_backup_folder(fixture.folder(), noon()).unwrap(),
        status
    );
}

/// A folder that keeps failing does not cost a snapshot, two key derivations and a written file
/// each time the app is focused: automatic attempts pause for an hour after a failure.
#[test]
fn a_failed_daily_backup_pauses_automatic_attempts_for_an_hour() {
    let fixture = Fixture::new();
    let drive = fixture.backups.path().join("unplugged synthetic drive");
    fixture.store_plan(&BackupPlan {
        folder: Some(drive.clone()),
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    let failed = app.run_daily_backup(noon).unwrap();
    assert_eq!(failed.state, BackupState::Failed);
    assert_eq!(
        failed.last_error,
        Some(CommandError::from(Error::BackupFolder))
    );

    // The drive is back, but the next automatic attempt waits for the hour to pass.
    fs::create_dir(&drive).unwrap();
    let paused = app
        .run_daily_backup(|| noon() + Duration::minutes(59))
        .unwrap();
    assert_eq!(paused, failed);
    assert!(list_backups(&drive).unwrap().is_empty());
    let retried = app
        .run_daily_backup(|| noon() + Duration::minutes(60))
        .unwrap();
    assert_eq!(retried.state, BackupState::UpToDate);
    assert_eq!(list_backups(&drive).unwrap().len(), 1);
}

#[test]
fn back_up_now_and_a_new_passphrase_try_again_during_the_pause() {
    let fixture = Fixture::new();
    let drive = fixture.backups.path().join("synthetic drive");
    let unplugged = fixture.backups.path().join("synthetic drive, unplugged");
    fixture.store_plan(&BackupPlan {
        folder: Some(drive.clone()),
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::Failed
    );
    fs::create_dir(&drive).unwrap();
    // "Back up now" always tries.
    let status = app.backup_now(|| noon() + Duration::minutes(1)).unwrap();
    assert_eq!(status.state, BackupState::UpToDate);
    assert_eq!(list_backups(&drive).unwrap().len(), 1);

    // The next day the drive is unplugged again, then reconnected within the hour.
    let next_day = noon() + Duration::days(1);
    fs::rename(&drive, &unplugged).unwrap();
    assert_eq!(
        app.run_daily_backup(|| next_day).unwrap().state,
        BackupState::Failed
    );
    fs::rename(&unplugged, &drive).unwrap();
    let paused = app
        .run_daily_backup(|| next_day + Duration::minutes(1))
        .unwrap();
    assert_eq!(paused.state, BackupState::Failed);
    assert_eq!(list_backups(&drive).unwrap().len(), 1);
    // Entering the passphrase again ends the pause.
    app.set_backup_passphrase(secret(PASSPHRASE), false, next_day)
        .unwrap();
    let status = app
        .run_daily_backup(|| next_day + Duration::minutes(2))
        .unwrap();
    assert_eq!(status.state, BackupState::UpToDate);
    assert_eq!(list_backups(&drive).unwrap().len(), 2);
}

/// The stored display preferences, exactly as the journal at `path` holds them.
fn stored_display(path: &Path) -> Option<String> {
    use rusqlite::OptionalExtension;
    rusqlite::Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT value FROM preferences WHERE key='display'",
            [],
            |row| row.get(0),
        )
        .optional()
        .unwrap()
}

/// D-016; desktop-shell — Backups while preferences cannot be read: display preferences that
/// this version cannot read never stop a backup. Today's date and the daily backup follow the
/// default time zone that the interface shows, and every backup, including the safety backup
/// before a restore, keeps the stored preferences exactly as they are.
#[test]
fn backups_go_on_while_the_display_preferences_cannot_be_read() {
    const UNREADABLE: &str = r#"{"unknownField":true}"#;
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    let kept = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic entry."))
        .unwrap();
    execute(
        &fixture.paths().journal,
        &format!("INSERT INTO preferences(key,value) VALUES('display','{UNREADABLE}')"),
    );
    assert_eq!(
        app.lock().preferences().unwrap_err(),
        CommandError::from(Error::Document)
    );
    // 23:30 UTC is already 23 November in Europe/Paris, the default time zone.
    let late = Utc.with_ymd_and_hms(2026, 11, 22, 23, 30, 0).unwrap();
    let daily = app.run_daily_backup(|| late).unwrap();
    assert_eq!(daily.state, BackupState::UpToDate);
    assert_eq!(daily.last_error, None);
    assert_eq!(daily.last_success_date.as_deref(), Some("2026-11-23"));
    assert_eq!(app.lock().today(late).unwrap(), "2026-11-23");
    let explicit = app.backup_now(|| late).unwrap();
    assert_eq!(explicit.state, BackupState::UpToDate);
    let backups = app.list_backups().unwrap();
    assert_eq!(backups.len(), 2);

    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered {
                name: backups[1].name.clone(),
            },
            PASSPHRASE,
            false,
            late,
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert_eq!(app.list_backups().unwrap().len(), 3);
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
    assert_eq!(
        stored_display(&fixture.paths().journal).as_deref(),
        Some(UNREADABLE)
    );
}

/// local-data-protection — Backup attempt fails: a journal that cannot be backed up, here
/// because its stored display preferences are on a damaged page, is reported as a failed backup
/// with its cause, instead of a backup that stays due without a word.
#[test]
fn a_journal_that_cannot_be_backed_up_reports_the_failure_in_the_backup_status() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    fill(&app);
    app.lock()
        .set_preferences(json!({"theme": "dark"}))
        .unwrap();
    drop(app);
    let (offset, length) = root_page(&fixture.paths().journal, "preferences");
    damage(&fixture.paths().journal, offset, length);

    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    assert_eq!(
        app.lock().preferences().unwrap_err(),
        CommandError::from(Error::Damaged)
    );
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    let failed = app.run_daily_backup(noon).unwrap();
    assert_eq!(failed.state, BackupState::Failed);
    assert_eq!(failed.last_error, Some(CommandError::from(Error::Damaged)));
    assert_eq!(
        app.backup_now(noon).unwrap_err(),
        CommandError::from(Error::Damaged)
    );
    assert_eq!(app.backup_status(noon()).state, BackupState::Failed);
    assert!(list_backups(&fixture.folder()).unwrap().is_empty());
}

/// local-data-protection — Interrupted backup write: a folder that cannot receive backups is
/// refused when it is chosen, and the check leaves nothing in a folder that can.
#[test]
fn a_backup_folder_is_checked_before_it_is_chosen() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let missing = fixture.backups.path().join("unplugged synthetic drive");
    let read_only = fixture.backups.path().join("read-only synthetic folder");
    fs::create_dir(&read_only).unwrap();
    fs::set_permissions(&read_only, fs::Permissions::from_mode(0o500)).unwrap();
    for folder in [missing, read_only.clone()] {
        let error = app.choose_backup_folder(folder, noon()).unwrap_err();
        assert_eq!(error, CommandError::from(Error::BackupFolder));
    }
    fs::set_permissions(&read_only, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(app.backup_status(noon()).state, BackupState::NeedsFolder);
    assert!(!fixture.paths().plan.exists());

    let writable = fixture.backups.path().join("synthetic backups");
    fs::create_dir(&writable).unwrap();
    let status = app.choose_backup_folder(writable.clone(), noon()).unwrap();
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(names_in(&writable).is_empty());
    assert!(names_in(&read_only).is_empty());
}

/// A restore stages its copy in the data folder, and a backup published there would remove it:
/// the data folder, and any folder inside it, cannot be the backup folder.
#[test]
fn the_data_folder_cannot_be_the_backup_folder() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let data_dir = fixture.paths().data_dir;
    let inside = data_dir.join("synthetic backups");
    fs::create_dir(&inside).unwrap();
    for folder in [data_dir, inside] {
        let error = app.choose_backup_folder(folder, noon()).unwrap_err();
        assert_eq!(error.code, "backupFolder");
        assert_eq!(
            error.message,
            "Choose a folder outside the app's own data folder."
        );
    }
    assert_eq!(app.backup_status(noon()).state, BackupState::NeedsFolder);
    assert!(!fixture.paths().plan.exists());
}

#[test]
fn a_restore_still_works_when_earlier_settings_put_backups_in_the_data_folder() {
    let fixture = Fixture::new();
    // Backup settings written before the data folder was refused.
    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.paths().data_dir),
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    let kept = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic kept entry."))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = app.list_backups().unwrap().remove(0);
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Evening, "Synthetic later entry."))
        .unwrap();
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: backup.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(5),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
}

#[test]
fn the_passphrase_is_remembered_only_when_asked() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let status = app
        .set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    assert!(status.remembered && status.passphrase_available);
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
    assert!(fixture.stored_plan().remember);
    drop(app);
    let app = fixture.launch();
    assert!(app.backup_status(noon()).passphrase_available);

    // Declining Keychain storage keeps a new passphrase for this session only.
    let status = app
        .set_backup_passphrase(secret("another synthetic passphrase"), false, noon())
        .unwrap();
    assert!(status.passphrase_available && !status.remembered);
    assert_eq!(fixture.keychain.contents().item, None);
    drop(app);
    let app = fixture.launch();
    let status = app.backup_status(noon());
    assert!(!status.passphrase_available && !status.remembered);
    assert_eq!(app.startup_status().state, StartupState::Ready);

    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    let status = app.forget_backup_passphrase(noon()).unwrap();
    assert!(!status.passphrase_available && !status.remembered);
    assert_eq!(fixture.keychain.contents().item, None);
    assert!(!fixture.stored_plan().remember);
}

/// local-data-protection — Keychain refuses a passphrase change: the change still applies to
/// the session, and its reply says what Keychain did not do, so the due backup can run.
#[test]
fn a_keychain_failure_keeps_the_session_passphrase_and_writing_available() {
    let fixture = Fixture::remembering();
    fixture.keychain.contents().failing = true;
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    let status = app.backup_status(noon());
    // A refused read is over: nothing is pending any more.
    assert!(status.remembered && !status.passphrase_available && !status.keychain_pending);

    // Keychain cannot replace the remembered passphrase, so it may still hold the earlier one.
    let status = app
        .set_backup_passphrase(secret("synthetic replacement passphrase"), true, noon())
        .unwrap();
    assert_eq!(status.keychain_warning, Some(KeychainWarning::NotReplaced));
    assert_eq!(status.state, BackupState::Due);
    assert!(status.passphrase_available && !status.remembered);
    assert!(!fixture.stored_plan().remember);
    // The warning belongs to that reply only.
    assert_eq!(app.backup_status(noon()).keychain_warning, None);

    // Once nothing is remembered, a refused store only leaves the new passphrase unremembered.
    let status = app
        .set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    assert_eq!(
        status.keychain_warning,
        Some(KeychainWarning::NotRemembered)
    );
    assert!(status.passphrase_available && !status.remembered);

    // Neither a passphrase kept for this session only nor forgetting it can remove the item.
    let status = app
        .set_backup_passphrase(secret("another synthetic passphrase"), false, noon())
        .unwrap();
    assert_eq!(status.keychain_warning, Some(KeychainWarning::NotRemoved));
    assert!(status.passphrase_available && !status.remembered);
    let status = app.forget_backup_passphrase(noon()).unwrap();
    assert_eq!(status.keychain_warning, Some(KeychainWarning::NotRemoved));
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(!status.passphrase_available && !status.remembered);
    assert!(!fixture.stored_plan().remember);
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Evening, "Synthetic note."))
        .unwrap();

    // The item Keychain kept is never read again, even once Keychain works.
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
    drop(app);
    fixture.keychain.contents().failing = false;
    let status = fixture.launch().backup_status(noon());
    assert!(!status.passphrase_available && !status.remembered);
}

#[test]
fn a_remembered_passphrase_that_is_gone_is_no_longer_reported_as_remembered() {
    let fixture = Fixture::new();
    fixture.store_plan(&BackupPlan {
        remember: true,
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    let status = app.backup_status(noon());
    assert!(!status.passphrase_available && !status.remembered);
}

/// A Keychain prompt can sit unanswered behind other windows, for example after a rebuild of
/// the app: the journal opens and saves without waiting for it.
#[test]
fn a_keychain_prompt_at_launch_never_keeps_the_journal_from_opening_or_saving() {
    let fixture = Fixture::remembering();
    fixture.keychain.show_prompt();
    let (app, launching) = launch_in_background(&fixture);
    fixture.keychain.wait_for_prompt();

    assert_eq!(app.startup_status().state, StartupState::Ready);
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic note."))
        .unwrap();
    let status = app.backup_status(noon());
    assert!(status.remembered && !status.passphrase_available);
    // The interface can say that the app waits for Keychain.
    assert!(status.keychain_pending);

    fixture.keychain.answer();
    launching.join().unwrap();
    let status = app.backup_status(noon());
    assert!(status.passphrase_available && !status.keychain_pending);
}

#[test]
fn a_keychain_prompt_while_remembering_the_passphrase_never_blocks_saving() {
    let fixture = Fixture::new();
    let app = Arc::new(fixture.launch());
    fixture.keychain.show_prompt();
    let remembering = {
        let app = Arc::clone(&app);
        thread::spawn(move || app.set_backup_passphrase(secret(PASSPHRASE), true, noon()))
    };
    fixture.keychain.wait_for_prompt();

    app.lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic note."))
        .unwrap();
    assert!(!app.backup_status(noon()).passphrase_available);

    fixture.keychain.answer();
    let status = remembering.join().unwrap().unwrap();
    assert!(status.passphrase_available && status.remembered);
}

/// An operation on its own thread whose first access to the backup folder, made without holding
/// the journal, waits until the test lets the drive answer, as a stalled drive or share does.
struct StalledDrive<T> {
    reached: mpsc::Receiver<()>,
    answer: mpsc::Sender<()>,
    operation: thread::JoinHandle<T>,
}

impl<T: Send + 'static> StalledDrive<T> {
    fn start(operation: impl FnOnce() -> T + Send + 'static) -> Self {
        let (reach, reached) = mpsc::channel();
        let (answer, answered) = mpsc::channel::<()>();
        let operation = thread::spawn(move || {
            let mut stalled = true;
            let wait_for_the_drive = move || {
                if std::mem::take(&mut stalled) {
                    let _ = reach.send(());
                    let _ = answered.recv();
                }
            };
            super::backup::drive::observe(wait_for_the_drive, operation)
        });
        Self {
            reached,
            answer,
            operation,
        }
    }

    /// Whether the operation comes to wait for the drive within `wait`.
    fn reaches_the_drive(&self, wait: Wait) -> bool {
        self.reached.recv_timeout(wait).is_ok()
    }

    /// The drive answers: the operation goes on, and its result is returned.
    fn answer(self) -> T {
        let _ = self.answer.send(());
        self.operation.join().unwrap()
    }
}

/// Runs `work` on another thread and returns its result, or `None` while it still waits after
/// five seconds, as journal work held up by the backup drive would.
fn promptly<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (done, result) = mpsc::channel();
    thread::spawn(move || done.send(work()));
    result.recv_timeout(Wait::from_secs(5)).ok()
}

/// local-data-protection — Daily backups with launch catch-up / Writing during a backup: while an
/// explicit or a daily backup waits for its drive, saving and reading go on, and the backup then
/// records its success with the journal as it was when it started.
#[test]
fn saving_and_reading_go_on_while_a_backup_waits_for_its_drive() {
    type BackUp = fn(&AppState) -> Result<super::BackupStatus, CommandError>;
    let back_ups: [BackUp; 2] = [|app| app.backup_now(noon), |app| app.run_daily_backup(noon)];
    for back_up in back_ups {
        let fixture = Fixture::new();
        let app = Arc::new(ready_with_backups(&fixture));
        let morning = app
            .lock()
            .save_entry(draft(
                "2026-11-22",
                Slot::Morning,
                "Synthetic morning before the backup.",
            ))
            .unwrap();
        let backing_up = StalledDrive::start({
            let app = Arc::clone(&app);
            move || back_up(&app)
        });
        assert!(backing_up.reaches_the_drive(Wait::from_secs(30)));

        let saving = {
            let app = Arc::clone(&app);
            move || {
                app.lock().save_entry(draft(
                    "2026-11-22",
                    Slot::Evening,
                    "Synthetic evening saved during the backup.",
                ))
            }
        };
        let evening = promptly(saving)
            .expect("saving does not wait for the backup drive")
            .unwrap();
        let reading = {
            let app = Arc::clone(&app);
            move || app.lock().entries_on("2026-11-22")
        };
        let entries = promptly(reading)
            .expect("reading does not wait for the backup drive")
            .unwrap();
        assert_eq!(entries, vec![morning.clone(), evening]);

        let status = backing_up.answer().unwrap();
        assert_eq!(status.state, BackupState::UpToDate);
        assert_eq!(status.backup_count, 1);
        assert_eq!(
            fixture.stored_plan().last_success_date.as_deref(),
            Some("2026-11-22")
        );
        // The backup holds the journal as it was when the backup started.
        let backup = list_backups(&fixture.folder()).unwrap().remove(0);
        let check = TempDir::new().unwrap();
        let mut restored = Journal::open(&check.path().join("check.sqlite")).unwrap();
        restored
            .restore_from(&fixture.folder().join(&backup.name), PASSPHRASE)
            .unwrap();
        assert_eq!(restored.list().unwrap(), vec![morning]);
    }
}

/// local-data-protection — Daily backups with launch catch-up / Settings changed during a backup:
/// a folder or a passphrase chosen while a backup waits for its drive is kept. That backup's result
/// describes the settings it started with, so it is not recorded for the new ones, and the next
/// daily backup uses them.
#[test]
fn settings_chosen_while_a_backup_waits_for_its_drive_are_kept() {
    let fixture = Fixture::new();
    let app = Arc::new(ready_with_backups(&fixture));
    let second = fixture.backups.path().join("synthetic second drive");
    fs::create_dir(&second).unwrap();

    let backing_up = StalledDrive::start({
        let app = Arc::clone(&app);
        move || app.run_daily_backup(noon)
    });
    assert!(backing_up.reaches_the_drive(Wait::from_secs(30)));
    let choosing = {
        let app = Arc::clone(&app);
        let second = second.clone();
        move || app.choose_backup_folder(second, noon())
    };
    let chosen = promptly(choosing)
        .expect("choosing a folder does not wait for the backup drive")
        .unwrap();
    assert_eq!(chosen.state, BackupState::Due);
    // The backup was published in the first folder; the second one still needs today's backup.
    assert_eq!(backing_up.answer().unwrap(), chosen);
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
    assert_eq!(
        fixture.stored_plan(),
        BackupPlan {
            folder: Some(second.clone()),
            ..BackupPlan::default()
        }
    );

    let backing_up = StalledDrive::start({
        let app = Arc::clone(&app);
        move || app.backup_now(noon)
    });
    assert!(backing_up.reaches_the_drive(Wait::from_secs(30)));
    let renewing = {
        let app = Arc::clone(&app);
        move || app.set_backup_passphrase(secret("another synthetic passphrase"), false, noon())
    };
    let renewed = promptly(renewing)
        .expect("a new passphrase does not wait for the backup drive")
        .unwrap();
    assert_eq!(renewed.state, BackupState::Due);
    // The backup made with the previous passphrase is published but not recorded.
    let status = backing_up.answer().unwrap();
    assert_eq!(
        (status.state, status.last_success_date, status.backup_count),
        (BackupState::Due, None, 1)
    );
    assert_eq!(fixture.stored_plan().last_success_date, None);

    let status = app
        .run_daily_backup(|| noon() + Duration::minutes(1))
        .unwrap();
    assert_eq!(
        (status.state, status.backup_count),
        (BackupState::UpToDate, 2)
    );
    let newest = list_backups(&second).unwrap().remove(0);
    verify_backup(&second.join(newest.name), "another synthetic passphrase").unwrap();
}

/// local-data-protection — Daily backups with launch catch-up / Writing during a backup: when the
/// backup drive stops answering while its backups are counted or listed, as each time the window
/// is focused once today's backup is made, saving goes on.
#[test]
fn counting_backups_on_a_drive_that_stops_answering_never_blocks_saving() {
    let fixture = Fixture::new();
    let app = Arc::new(ready_with_backups(&fixture));
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::UpToDate
    );
    type Listing = fn(&AppState) -> Result<usize, CommandError>;
    let listings: [Listing; 3] = [
        |app| Ok(app.backup_status(noon()).backup_count),
        |app| Ok(app.run_daily_backup(noon)?.backup_count),
        |app| Ok(app.list_backups()?.len()),
    ];
    for (day, listing) in (19..).zip(listings) {
        let listing_backups = StalledDrive::start({
            let app = Arc::clone(&app);
            move || listing(&app)
        });
        assert!(listing_backups.reaches_the_drive(Wait::from_secs(30)));
        let saving = {
            let app = Arc::clone(&app);
            let date = format!("2026-11-{day}");
            move || {
                app.lock().save_entry(draft(
                    &date,
                    Slot::Morning,
                    "Synthetic note saved while the drive does not answer.",
                ))
            }
        };
        promptly(saving)
            .expect("saving does not wait for the backup drive")
            .unwrap();
        assert_eq!(listing_backups.answer().unwrap(), 1);
    }
}

/// Backups wait for each other, so two of them never write in the backup folder and its registry
/// at once, although neither holds the journal while it is published. A restore waits too, since
/// it publishes a safety backup first. Each reads the time once it may start, so what waited is
/// dated after what it waited for, not when it was requested.
#[test]
fn a_backup_or_a_restore_waits_while_a_backup_is_published() {
    let fixture = Fixture::new();
    let app = Arc::new(ready_with_backups(&fixture));
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic morning kept safe.",
        ))
        .unwrap();
    // The time read by the operations that wait, which moves on while they wait.
    let time = Arc::new(Mutex::new(noon()));
    let clock = || {
        let time = Arc::clone(&time);
        move || *time.lock().unwrap()
    };
    let first = StalledDrive::start({
        let app = Arc::clone(&app);
        move || app.backup_now(noon)
    });
    assert!(first.reaches_the_drive(Wait::from_secs(30)));
    let second = StalledDrive::start({
        let app = Arc::clone(&app);
        let clock = clock();
        move || app.backup_now(clock)
    });
    assert!(!second.reaches_the_drive(Wait::from_millis(500)));

    *time.lock().unwrap() = noon() + Duration::minutes(1);
    first.answer().unwrap();
    assert!(second.reaches_the_drive(Wait::from_secs(30)));
    let name = list_backups(&fixture.folder()).unwrap().remove(0).name;
    let (restored, restoring) = mpsc::channel();
    thread::spawn({
        let app = Arc::clone(&app);
        let clock = clock();
        move || {
            let source = RestoreSource::Registered { name };
            restored.send(app.restore_backup(source, PASSPHRASE, false, clock))
        }
    });
    assert!(restoring.recv_timeout(Wait::from_millis(500)).is_err());

    *time.lock().unwrap() = noon() + Duration::minutes(2);
    let status = second.answer().unwrap();
    assert_eq!(
        status.last_success_at,
        Some((noon() + Duration::minutes(1)).timestamp())
    );
    let outcome = restoring
        .recv_timeout(Wait::from_secs(120))
        .expect("the restore goes on once the backup is published")
        .unwrap();
    assert_eq!((outcome.entries, outcome.safety_backup), (1, true));
    // Newest first: the restore's safety backup, the backup that waited, then the first one.
    let created: Vec<i64> = list_backups(&fixture.folder())
        .unwrap()
        .iter()
        .map(|backup| backup.created_at)
        .collect();
    assert_eq!(
        created,
        [2, 1, 0].map(|minutes| (noon() + Duration::minutes(minutes)).timestamp())
    );
}

/// A passphrase entered before the launch has read the remembered one can start a backup that
/// then waits for its drive. The launch adopts what it read for the open journal without waiting
/// for that drive, so it never keeps a passphrase change waiting for it either.
#[test]
fn the_launch_never_waits_for_a_backup_drive_once_the_journal_is_open() {
    let fixture = Fixture::remembering();
    let app = Arc::new(fixture.state());
    let (opened, journal_opened) = mpsc::channel();
    let (answer_keychain, keychain_answered) = mpsc::channel::<()>();
    let (launched, launch_finished) = mpsc::channel();
    let launching = thread::spawn({
        let app = Arc::clone(&app);
        move || {
            let pending = app.open_at_launch(noon(), || {});
            let _ = opened.send(());
            // Keychain answers late, as when its prompt waits behind the window.
            let _ = keychain_answered.recv();
            app.finish_launch(pending, noon());
            let _ = launched.send(());
        }
    });
    journal_opened.recv().unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    let backing_up = StalledDrive::start({
        let app = Arc::clone(&app);
        move || app.backup_now(noon)
    });
    assert!(backing_up.reaches_the_drive(Wait::from_secs(30)));

    answer_keychain.send(()).unwrap();
    let finished = launch_finished.recv_timeout(Wait::from_secs(5)).is_ok();
    let forgetting = {
        let app = Arc::clone(&app);
        move || app.forget_backup_passphrase(noon())
    };
    let forgotten = promptly(forgetting);
    // The drive answers, so a launch that waits for it ends too and the test fails, not hangs.
    backing_up.answer().unwrap();
    launching.join().unwrap();
    assert!(finished, "the launch does not wait for the backup drive");
    forgotten
        .expect("forgetting the passphrase does not wait for the backup drive")
        .unwrap();
}

/// local-data-protection — Keychain prompt unanswered with the journal open: a passphrase
/// entered meanwhile does not wait for the launch's read, even when Keychain refuses to store
/// it, and the late answer to that read never replaces it.
#[test]
fn a_keychain_prompt_at_launch_never_holds_up_a_new_passphrase() {
    const NEW: &str = "synthetic passphrase typed during the prompt";
    let fixture = Fixture::remembering();
    fixture.keychain.show_read_prompt();
    let (app, launching) = launch_in_background(&fixture);
    fixture.keychain.wait_for_prompt();
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(status.keychain_pending);

    // Keychain refuses to store the new passphrase, then lets the launch read the earlier one.
    fixture.keychain.contents().failing = true;
    let (sent, reply) = mpsc::channel();
    let setting = {
        let app = Arc::clone(&app);
        thread::spawn(move || {
            sent.send(app.set_backup_passphrase(secret(NEW), true, noon()))
                .unwrap();
        })
    };
    let changed = reply.recv_timeout(Wait::from_secs(5));
    fixture.keychain.contents().failing = false;
    fixture.keychain.answer();
    launching.join().unwrap();
    setting.join().unwrap();
    let status = changed
        .expect("the new passphrase waited for the launch's Keychain prompt")
        .unwrap();
    assert_eq!(status.state, BackupState::Due);
    // Keychain still holds the passphrase remembered before, and the reply says so.
    assert_eq!(status.keychain_warning, Some(KeychainWarning::NotReplaced));
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
    // The launch's read no longer matters once a passphrase was entered.
    assert!(!status.keychain_pending);

    // The earlier passphrase read late is discarded: the day's backup uses the new one.
    let status = app.run_daily_backup(noon).unwrap();
    assert_eq!(status.state, BackupState::UpToDate);
    assert!(!status.remembered && !status.keychain_pending);
    let backup = app.list_backups().unwrap().remove(0);
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: backup.name },
            NEW,
            false,
            noon(),
        )
        .unwrap();
}

/// Forgetting the passphrase during a Keychain prompt at launch does not wait for that prompt,
/// even when Keychain cannot remove the item, and the late answer never brings it back.
#[test]
fn a_keychain_prompt_at_launch_never_holds_up_forgetting_the_passphrase() {
    let fixture = Fixture::remembering();
    fixture.keychain.show_read_prompt();
    let (app, launching) = launch_in_background(&fixture);
    fixture.keychain.wait_for_prompt();

    fixture.keychain.contents().failing = true;
    let (sent, reply) = mpsc::channel();
    let forgetting = {
        let app = Arc::clone(&app);
        thread::spawn(move || sent.send(app.forget_backup_passphrase(noon())).unwrap())
    };
    let forgotten = reply.recv_timeout(Wait::from_secs(5));
    fixture.keychain.contents().failing = false;
    fixture.keychain.answer();
    launching.join().unwrap();
    forgetting.join().unwrap();
    let status = forgotten
        .expect("forgetting waited for the launch's Keychain prompt")
        .unwrap();
    assert_eq!(status.keychain_warning, Some(KeychainWarning::NotRemoved));
    assert!(!status.passphrase_available && !status.remembered && !status.keychain_pending);

    // Keychain still held the passphrase when the launch read it, but it stays forgotten.
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(!status.passphrase_available && !status.remembered && !status.keychain_pending);
    assert!(!fixture.stored_plan().remember);
}

/// local-data-protection — Keychain prompt unanswered before a protected upgrade: an older
/// journal that the remembered passphrase can upgrade at launch is not reported as waiting for
/// its upgrade while Keychain is still being read, and the journal is unchanged until then.
#[test]
fn an_older_journal_waits_for_the_remembered_passphrase_before_its_status_is_reported() {
    let fixture = Fixture::remembering();
    previous_journal(&fixture.paths().journal);
    let original = fixture.journal_bytes();
    fixture.keychain.show_prompt();
    let (app, launching) = launch_in_background(&fixture);
    fixture.keychain.wait_for_prompt();
    let (reported, startup) = mpsc::channel();
    let asking = {
        let app = Arc::clone(&app);
        thread::spawn(move || reported.send(app.startup_status()).unwrap())
    };
    assert!(startup.recv_timeout(Wait::from_millis(300)).is_err());
    // Backup settings stay available meanwhile, so the opening screen can say what it waits for.
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(status.keychain_pending);
    assert_eq!(fixture.journal_bytes(), original);

    fixture.keychain.answer();
    assert_eq!(startup.recv().unwrap().state, StartupState::Ready);
    launching.join().unwrap();
    asking.join().unwrap();
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
}

/// local-data-protection — Passphrase typed while Keychain answers late: trying a failed start
/// again can reach the protected upgrade while the launch still reads the remembered passphrase.
/// When that read returns while the upgrade stores a newly typed passphrase, the launch waits
/// for the upgrade, so the pre-migration backup uses the typed passphrase and the late read is
/// dropped.
#[test]
fn a_late_keychain_read_at_launch_never_upgrades_with_a_replaced_passphrase() {
    const NEW: &str = "synthetic passphrase typed for the upgrade";
    let fixture = Fixture::remembering();
    let journal = fixture.paths().journal;
    previous_journal(&journal);
    // The first start fails, as when the file cannot be opened for a while.
    fs::set_permissions(&journal, fs::Permissions::from_mode(0o000)).unwrap();
    fixture.keychain.show_read_prompt();
    let (app, launching) = launch_in_background(&fixture);
    fixture.keychain.wait_for_prompt();
    assert_eq!(app.startup_status().state, StartupState::Failed);
    fs::set_permissions(&journal, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        app.retry_startup(noon()).state,
        StartupState::NeedsMigration
    );

    // The person types a new passphrase to remember, and Keychain asks before storing it.
    fixture.keychain.show_prompt();
    let upgrading = {
        let app = Arc::clone(&app);
        thread::spawn(move || app.migrate_journal(Some(secret(NEW)), true, noon()))
    };
    fixture.keychain.wait_for_prompts(2);
    // The launch's read is answered first, with the passphrase the upgrade replaces.
    fixture.keychain.answer_read();
    thread::sleep(Wait::from_millis(300));
    fixture.keychain.answer();
    let startup = upgrading.join().unwrap().unwrap();
    launching.join().unwrap();
    assert_eq!(startup.state, StartupState::Ready);

    // One pre-migration backup, made with the typed passphrase that Keychain now remembers.
    let backups = list_backups(&fixture.folder()).unwrap();
    assert_eq!(backups.len(), 1);
    verify_backup(&fixture.folder().join(&backups[0].name), NEW).unwrap();
    assert_eq!(fixture.keychain.contents().item.as_deref(), Some(NEW));
    let status = app.backup_status(noon());
    assert!(status.passphrase_available && status.remembered && !status.keychain_pending);
}

/// D-10: backup settings that cannot be read are reported, and kept as they are until the person
/// chooses a backup folder again, instead of turning silently into "not set up".
#[test]
fn unreadable_backup_settings_are_reported_and_kept_until_a_folder_is_chosen() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    let unreadable = br#"{"unknownField":true}"#;
    fs::write(&fixture.paths().plan, unreadable).unwrap();
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::SettingsUnreadable);
    assert!(!status.passphrase_available && !status.remembered);
    assert_eq!(status.folder_path, None);

    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::SettingsUnreadable
    );
    assert_eq!(fs::read(&fixture.paths().plan).unwrap(), unreadable);

    // Choosing a backup folder writes the settings again, with the Keychain choice made since.
    let status = app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    assert_eq!(status.state, BackupState::Due);
    assert!(status.remembered);
    let stored = fixture.stored_plan();
    assert_eq!(stored.folder, Some(fixture.folder()));
    assert!(stored.remember);
    drop(app);
    let app = fixture.launch();
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::Due);
    assert!(status.passphrase_available);
}

/// local-data-protection — Backup settings cannot be saved after a passphrase change: a data
/// folder that refuses the backup settings never undoes a passphrase change that Keychain and
/// the session already follow. The reply matches the session and says the settings were not
/// saved.
#[test]
fn a_passphrase_change_applies_to_the_session_when_the_backup_settings_cannot_be_saved() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    let another = fixture.backups.path().join("another synthetic folder");
    fs::create_dir(&another).unwrap();

    // The startup disk refuses new files in the data folder, as when it is full or read-only.
    let data_dir = fixture.paths().data_dir;
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let forgotten = app.forget_backup_passphrase(noon());
    let keychain_after_forgetting = fixture.keychain.contents().item.clone();
    let session_only =
        app.set_backup_passphrase(secret("synthetic replacement passphrase"), false, noon());
    let remembered = app.set_backup_passphrase(secret(PASSPHRASE), true, noon());
    let chosen = app.choose_backup_folder(another, noon());
    let stored_meanwhile = fixture.stored_plan();
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o700)).unwrap();

    // Keychain removed the passphrase and the session forgot it; only the settings were not
    // saved.
    let status = forgotten.unwrap();
    assert!(status.settings_not_saved);
    assert_eq!(keychain_after_forgetting, None);
    assert_eq!(status.keychain_warning, None);
    assert_eq!(status.state, BackupState::NeedsPassphrase);
    assert!(!status.passphrase_available && !status.remembered);

    let status = session_only.unwrap();
    assert!(status.settings_not_saved);
    assert_eq!(status.state, BackupState::Due);
    assert!(status.passphrase_available && !status.remembered);

    let status = remembered.unwrap();
    assert!(status.settings_not_saved);
    assert!(status.passphrase_available && status.remembered);
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );

    // A folder choice that cannot be saved changes nothing, and the cause is this Mac's storage,
    // not the backup folder.
    assert_eq!(chosen.unwrap_err(), CommandError::from(Error::Storage));
    assert_eq!(stored_meanwhile.folder, Some(fixture.folder()));
    assert!(stored_meanwhile.remember);
    let status = app.backup_status(noon());
    assert_eq!(
        status.folder_path,
        Some(fixture.folder().display().to_string())
    );
    // The warning belongs to the replies only.
    assert!(!status.settings_not_saved);

    // Once the data folder takes files again, the next change saves the settings.
    let status = app.forget_backup_passphrase(noon()).unwrap();
    assert!(!status.settings_not_saved);
    assert!(!status.passphrase_available && !status.remembered);
    assert!(!fixture.stored_plan().remember);
}

/// docs/backup-format.md, backup settings that cannot be saved: a backup whose success cannot be
/// recorded in the backup settings is still reported as done, daily or explicit, because it is
/// published and registered. The next launch reads the settings stored before and backs up again.
#[test]
fn a_backup_stays_done_when_its_success_cannot_be_recorded() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();

    let data_dir = fixture.paths().data_dir;
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let daily = app.run_daily_backup(noon);
    let explicit = app.backup_now(noon);
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o700)).unwrap();

    for status in [daily.unwrap(), explicit.unwrap()] {
        assert_eq!(status.state, BackupState::UpToDate);
        assert_eq!(status.last_error, None);
    }
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 2);
    assert_eq!(fixture.stored_plan().last_success_date, None);

    drop(app);
    let app = fixture.launch();
    assert_eq!(app.backup_status(noon()).state, BackupState::Due);
    assert_eq!(
        app.run_daily_backup(noon).unwrap().state,
        BackupState::UpToDate
    );
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 3);
}

#[test]
fn restore_publishes_a_safety_backup_first_and_brings_back_the_backed_up_journal() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    let kept = app
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic entry in the backup.",
        ))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = app.list_backups().unwrap().remove(0);
    app.lock()
        .save_entry(edited(&kept, "Synthetic edit made after the backup."))
        .unwrap();
    let later = app
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Evening,
            "Synthetic entry after the backup.",
        ))
        .unwrap();

    // Only registered backups of the chosen folder, or a picked file, can be restored.
    for source in [
        RestoreSource::Registered {
            name: "../synthetic/journal.sqlite".into(),
        },
        RestoreSource::Registered {
            name: "ttd-1-unregistered.ttd.age".into(),
        },
        RestoreSource::Picked,
    ] {
        let error = app
            .lock()
            .restore_backup(source, PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::backup_unavailable());
    }
    // A wrong passphrase fails before a safety backup could prune an older backup.
    let error = app
        .lock()
        .restore_backup(
            RestoreSource::Registered {
                name: backup.name.clone(),
            },
            WRONG_PASSPHRASE,
            false,
            noon(),
        )
        .unwrap_err();
    assert_eq!(error, CommandError::from(Error::Restore));
    assert_eq!(app.list_backups().unwrap().len(), 1);
    assert_eq!(app.lock().list_entries().unwrap().len(), 2);

    let restored_at = noon() + Duration::minutes(5);
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered {
                name: backup.name.clone(),
            },
            PASSPHRASE,
            false,
            restored_at,
        )
        .unwrap();
    assert_eq!(
        outcome,
        RestoreOutcome {
            entries: 1,
            safety_backup: true,
            set_aside: None
        }
    );
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
    assert_eq!(
        app.lock().journal().unwrap().get(&later.id).unwrap_err(),
        Error::NotFound
    );
    // No private copy of the backup is left in the data folder.
    assert!(
        names_in(&fixture.paths().data_dir)
            .iter()
            .all(|name| !name.starts_with(".ttd-"))
    );

    // The safety backup, listed first, holds the journal as it was before the restore.
    let safety = app.list_backups().unwrap().remove(0);
    assert_eq!(safety.created_at, restored_at.timestamp());
    let check = TempDir::new().unwrap();
    let mut replaced = Journal::open(&check.path().join("check.sqlite")).unwrap();
    replaced
        .restore_from(&fixture.folder().join(&safety.name), PASSPHRASE)
        .unwrap();
    let mut texts: Vec<_> = replaced.list().unwrap().iter().map(text_of).collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "Synthetic edit made after the backup.",
            "Synthetic entry after the backup."
        ]
    );
}

/// local-data-protection — Safe restore; weekly-reviews — Authorship and source freshness;
/// personal-timeline — User-owned milestones: a journal whose only records are weekly notes,
/// or a milestone, gets a safety backup before a restore replaces it, so what was written since
/// the last backup stays recoverable.
#[test]
fn authored_reading_or_cbt_records_alone_get_a_safety_backup_before_a_restore() {
    fn write_notes(journal: &Journal) {
        journal
            .save_weekly_notes("2026-11-16", "Synthetic notes for the week.", 0)
            .unwrap();
    }
    fn add_milestone(journal: &Journal) {
        journal
            .save_milestone(journal_core::Milestone::new(
                "2026-11-22",
                "Synthetic milestone",
            ))
            .unwrap();
    }
    fn add_worksheet(journal: &Journal) {
        journal
            .save_cbt_session(
                journal_core::CbtSession::thought_record("2026-11-22", None),
                noon().timestamp(),
            )
            .unwrap();
    }
    fn add_plan(journal: &Journal) {
        journal
            .save_cbt_action_plan(
                journal_core::CbtActionPlan::new(
                    "2026-11-22",
                    journal_core::CbtPlanKind::Activation,
                    None,
                ),
                noon().timestamp(),
            )
            .unwrap();
    }
    fn add_trashed_worksheet(journal: &Journal) {
        add_worksheet(journal);
        let worksheet = journal.cbt_sessions().unwrap().remove(0);
        journal
            .trash_cbt_session(&worksheet.id, worksheet.revision, noon().timestamp())
            .unwrap();
    }
    fn add_trashed_plan(journal: &Journal) {
        add_plan(journal);
        let plan = journal.cbt_action_plans().unwrap().remove(0);
        journal
            .trash_cbt_action_plan(&plan.id, plan.revision, noon().timestamp())
            .unwrap();
    }
    fn add_path_only(journal: &Journal) {
        let created = journal
            .create_cbt_practice(
                journal_core::CbtPracticeStart {
                    operation_id: "842d670e-8055-4db4-b6fc-c240c865bdc1".into(),
                    target: "Synthetic practice-only target.".into(),
                    date: "2026-11-22".into(),
                    exercise: journal_core::CbtExercise::ThoughtRecord,
                    analysis: None,
                },
                noon().timestamp(),
            )
            .unwrap();
        let worksheet = created.attempt.session.unwrap();
        journal
            .trash_cbt_session(&worksheet.id, worksheet.revision, noon().timestamp())
            .unwrap();
        journal
            .permanently_delete_cbt_session(&worksheet.id)
            .unwrap();
    }
    fn add_trashed_path_only(journal: &Journal) {
        add_path_only(journal);
        let path = journal.cbt_practices().unwrap().remove(0);
        journal
            .trash_cbt_practice(&path.id, path.revision, noon().timestamp())
            .unwrap();
    }
    let written = |journal: &Journal| {
        (
            journal.weekly_review("2026-11-16").unwrap().notes,
            journal.milestones().unwrap(),
            journal.cbt_sessions().unwrap(),
            journal.cbt_action_plans().unwrap(),
            journal.cbt_trash().unwrap(),
            journal.cbt_plan_trash().unwrap(),
            journal.cbt_practices().unwrap(),
            journal.cbt_practice_trash().unwrap(),
        )
    };
    for write in [
        write_notes as fn(&Journal),
        add_milestone,
        add_worksheet,
        add_plan,
        add_trashed_worksheet,
        add_trashed_plan,
        add_path_only,
        add_trashed_path_only,
    ] {
        let fixture = Fixture::new();
        let app = ready_with_backups(&fixture);
        app.backup_now(noon).unwrap();
        let without_them = app.list_backups().unwrap().remove(0);
        write(app.lock().journal().unwrap());
        let before = written(app.lock().journal().unwrap());
        assert!(app.lock().list_entries().unwrap().is_empty());
        assert!(app.lock().list_trash().unwrap().is_empty());

        let restored_at = noon() + Duration::minutes(5);
        let outcome = app
            .lock()
            .restore_backup(
                RestoreSource::Registered {
                    name: without_them.name.clone(),
                },
                PASSPHRASE,
                false,
                restored_at,
            )
            .unwrap();
        assert_eq!(
            outcome,
            RestoreOutcome {
                entries: 0,
                safety_backup: true,
                set_aside: None
            },
            "{before:?}"
        );
        assert_eq!(
            written(app.lock().journal().unwrap()),
            (
                String::new(),
                vec![],
                vec![],
                vec![],
                vec![],
                vec![],
                vec![],
                vec![]
            )
        );

        // The safety backup, listed first, holds the notes or the milestone the restore replaced.
        let safety = app.list_backups().unwrap().remove(0);
        assert_eq!(safety.created_at, restored_at.timestamp());
        let check = TempDir::new().unwrap();
        let mut replaced = Journal::open(&check.path().join("check.sqlite")).unwrap();
        replaced
            .restore_from(&fixture.folder().join(&safety.name), PASSPHRASE)
            .unwrap();
        assert_eq!(written(&replaced), before);
    }
}

#[test]
fn restoring_the_oldest_of_thirty_backups_survives_its_pruning_by_the_safety_backup() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    let kept = app
        .lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic entry in the oldest backup.",
        ))
        .unwrap();
    app.backup_now(noon).unwrap();
    let oldest = app.list_backups().unwrap().remove(0);
    register_stand_ins(&fixture.folder(), noon().timestamp(), 29);
    assert_eq!(app.list_backups().unwrap().len(), 30);
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Evening, "Synthetic later entry."))
        .unwrap();

    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered {
                name: oldest.name.clone(),
            },
            PASSPHRASE,
            false,
            noon() + Duration::hours(1),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
    // Retention removed the restored file only after the restore had copied it.
    assert!(!fixture.folder().join(&oldest.name).exists());
    assert_eq!(app.list_backups().unwrap().len(), 30);
}

/// local-data-protection — Safe restore: a safety backup that fails while the current journal
/// can be read cancels the restore with its cause, even when the person would confirm going
/// ahead without one. Reconnecting the drive is enough to restore with a safety backup.
#[test]
fn a_failed_safety_backup_of_a_readable_journal_cancels_the_restore() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let drive = fixture.backups.path().join("synthetic drive");
    fs::create_dir(&drive).unwrap();
    app.choose_backup_folder(drive.clone(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    let kept = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic kept entry."))
        .unwrap();
    app.backup_now(noon).unwrap();
    let elsewhere = TempDir::new().unwrap();
    let copy = elsewhere.path().join("synthetic copy.ttd.age");
    fs::copy(
        drive.join(app.list_backups().unwrap()[0].name.clone()),
        &copy,
    )
    .unwrap();
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Evening,
            "Synthetic evening note.",
        ))
        .unwrap();
    // The backup drive is unplugged.
    let unplugged = fixture.backups.path().join("unplugged");
    fs::rename(&drive, &unplugged).unwrap();
    app.lock().pick_restore_file(Some(copy));

    // The chosen backup is checked first: a wrong passphrase is reported as such.
    let error = app
        .lock()
        .restore_backup(RestoreSource::Picked, WRONG_PASSPHRASE, false, noon())
        .unwrap_err();
    assert_eq!(error, CommandError::from(Error::Restore));
    for without_safety_backup in [false, true] {
        let error = app
            .lock()
            .restore_backup(
                RestoreSource::Picked,
                PASSPHRASE,
                without_safety_backup,
                noon(),
            )
            .unwrap_err();
        assert_eq!(
            error,
            CommandError::from(Error::BackupFolder),
            "{without_safety_backup}"
        );
        assert_eq!(app.lock().list_entries().unwrap().len(), 2);
    }
    assert_eq!(
        app.backup_status(noon()).last_error,
        Some(CommandError::from(Error::BackupFolder))
    );

    fs::rename(&unplugged, &drive).unwrap();
    let restored_at = noon() + Duration::minutes(5);
    let outcome = app
        .lock()
        .restore_backup(RestoreSource::Picked, PASSPHRASE, false, restored_at)
        .unwrap();
    assert_eq!(
        outcome,
        RestoreOutcome {
            entries: 1,
            safety_backup: true,
            set_aside: None
        }
    );
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
    // The evening note written after the last backup is in the safety backup.
    let safety = app.list_backups().unwrap().remove(0);
    assert_eq!(safety.created_at, restored_at.timestamp());
    let check = TempDir::new().unwrap();
    let mut replaced = Journal::open(&check.path().join("check.sqlite")).unwrap();
    replaced
        .restore_from(&drive.join(&safety.name), PASSPHRASE)
        .unwrap();
    let mut texts: Vec<_> = replaced.list().unwrap().iter().map(text_of).collect();
    texts.sort();
    assert_eq!(texts, ["Synthetic evening note.", "Synthetic kept entry."]);
}

/// local-data-protection — Safe restore: a backup that cannot be reached, on a disconnected
/// drive or behind an unreadable list of backups, is reported as unavailable rather than as a
/// wrong passphrase or an invalid backup, and the journal is unchanged.
#[test]
fn a_backup_that_cannot_be_reached_is_reported_as_unavailable() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    let drive = fixture.backups.path().join("synthetic drive");
    fs::create_dir(&drive).unwrap();
    app.choose_backup_folder(drive.clone(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
        .unwrap();
    app.lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic kept entry."))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = app.list_backups().unwrap().remove(0);
    let registered = || RestoreSource::Registered {
        name: backup.name.clone(),
    };
    let elsewhere = TempDir::new().unwrap();
    let copy = elsewhere.path().join("synthetic copy.ttd.age");
    fs::copy(drive.join(&backup.name), &copy).unwrap();
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Evening,
            "Synthetic evening note.",
        ))
        .unwrap();
    let unavailable = |source: RestoreSource| {
        let error = app
            .lock()
            .restore_backup(source, PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::backup_unavailable());
        assert_eq!(app.lock().list_entries().unwrap().len(), 2);
    };

    // The drive is unplugged while its backups are listed in Settings.
    let unplugged = fixture.backups.path().join("unplugged");
    fs::rename(&drive, &unplugged).unwrap();
    unavailable(registered());
    fs::rename(&unplugged, &drive).unwrap();
    // The folder's list of backups was damaged since it was shown.
    let registry = drive.join(".through-the-days-backups.json");
    let listed = fs::read(&registry).unwrap();
    fs::write(&registry, b"synthetic damaged registry").unwrap();
    unavailable(registered());
    fs::write(&registry, listed).unwrap();
    // A picked file that was removed since it was chosen.
    app.lock().pick_restore_file(Some(copy.clone()));
    fs::remove_file(&copy).unwrap();
    unavailable(RestoreSource::Picked);

    assert_eq!(app.list_backups().unwrap(), vec![backup]);
    assert!(
        names_in(&fixture.paths().data_dir)
            .iter()
            .all(|name| !name.starts_with(".ttd-"))
    );
}

/// local-data-protection — Safe restore: a private copy of the backup that cannot be written in
/// the data folder is a storage failure, not a wrong passphrase, and the journal is unchanged.
#[test]
fn a_restore_that_cannot_copy_its_backup_reports_a_storage_failure() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    let kept = app
        .lock()
        .save_entry(draft("2026-11-22", Slot::Morning, "Synthetic kept entry."))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = app.list_backups().unwrap().remove(0);
    let data_dir = fixture.paths().data_dir;
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let error = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: backup.name },
            PASSPHRASE,
            false,
            noon(),
        )
        .unwrap_err();
    fs::set_permissions(&data_dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(error, CommandError::from(Error::Storage));
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept]);
}

/// local-data-protection — Safe restore: a journal whose pages are damaged can be replaced from
/// a backup once the person confirms that it cannot be backed up first.
#[test]
fn a_damaged_journal_is_replaced_once_the_person_confirms_a_restore_without_a_safety_backup() {
    // Damage that stops the journal from being read, then damage that only stops its backup.
    for table in ["journal_entries", "preferences"] {
        let fixture = Fixture::new();
        let app = ready_with_backups(&fixture);
        fill(&app);
        app.backup_now(noon).unwrap();
        let backup = app.list_backups().unwrap().remove(0);
        drop(app);
        let (offset, length) = root_page(&fixture.paths().journal, table);
        damage(&fixture.paths().journal, offset, length);
        let damaged = fixture.journal_bytes();

        let app = fixture.launch();
        assert_eq!(app.startup_status().state, StartupState::Ready, "{table}");
        app.set_backup_passphrase(secret(PASSPHRASE), false, noon())
            .unwrap();
        let source = || RestoreSource::Registered {
            name: backup.name.clone(),
        };
        let error = app
            .lock()
            .restore_backup(source(), WRONG_PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::from(Error::Restore), "{table}");
        let error = app
            .lock()
            .restore_backup(source(), PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::safety_backup_failed(), "{table}");
        assert_eq!(fixture.journal_bytes(), damaged, "{table}");
        assert_eq!(app.list_backups().unwrap().len(), 1, "{table}");

        let outcome = app
            .lock()
            .restore_backup(source(), PASSPHRASE, true, noon())
            .unwrap();
        assert_eq!(
            outcome,
            RestoreOutcome {
                entries: 40,
                safety_backup: false,
                set_aside: None
            },
            "{table}"
        );
        assert_eq!(app.lock().list_entries().unwrap().len(), 40, "{table}");
        assert!(app.lock().preferences().is_ok(), "{table}");
    }
}

/// local-data-protection — Safe restore: when the journal cannot be opened at all, a backup file
/// replaces it from the startup screen, and the unreadable file is kept aside, never deleted.
#[test]
fn a_journal_that_cannot_be_opened_is_kept_aside_and_replaced_from_a_backup_file() {
    let (original, kept, backup) = backed_up_evening();

    for (create, state) in [
        (damaged_header as fn(&Path), StartupState::Failed),
        (not_a_database, StartupState::Failed),
        (newer_journal, StartupState::Unsupported),
    ] {
        let fixture = Fixture::new();
        let data_dir = fixture.paths().data_dir;
        fs::create_dir_all(&data_dir).unwrap();
        create(&fixture.paths().journal);
        let log = data_dir.join("journal.sqlite-wal");
        fs::write(&log, UNREADABLE_LOG).unwrap();
        let unreadable = fixture.journal_bytes();
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, state);

        // A backup file that cannot be read, or a wrong passphrase, moves nothing.
        let gone = original
            .folder()
            .join("ttd-1-on-an-unplugged-drive.ttd.age");
        app.lock().pick_restore_file(Some(gone));
        let error = app
            .lock()
            .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::backup_unavailable());
        app.lock().pick_restore_file(Some(backup.clone()));
        let error = app
            .lock()
            .restore_backup(RestoreSource::Picked, WRONG_PASSPHRASE, false, noon())
            .unwrap_err();
        assert_eq!(error, CommandError::from(Error::Restore));
        assert_eq!(fixture.journal_bytes(), unreadable);
        assert_eq!(app.startup_status().state, state);

        let outcome = app
            .lock()
            .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
            .unwrap();
        let name = format!("journal.unreadable-{}.sqlite", noon().timestamp());
        assert_eq!(
            outcome,
            RestoreOutcome {
                entries: 1,
                safety_backup: false,
                set_aside: Some(name.clone())
            }
        );
        assert_eq!(fs::read(data_dir.join(&name)).unwrap(), unreadable);
        assert_eq!(
            fs::read(data_dir.join(format!("{name}-wal"))).unwrap(),
            UNREADABLE_LOG
        );
        let startup = app.startup_status();
        assert_eq!(
            (startup.state, startup.message),
            (StartupState::Ready, None)
        );
        assert_eq!(app.lock().list_entries().unwrap(), vec![kept.clone()]);
        drop(app);

        // The restored journal opens normally at the next launch; the unreadable one stays aside.
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, StartupState::Ready);
        assert_eq!(app.lock().list_entries().unwrap(), vec![kept.clone()]);
        assert_eq!(fs::read(data_dir.join(&name)).unwrap(), unreadable);
    }
}

/// A synthetic write-ahead log beside a journal that cannot be opened.
const UNREADABLE_LOG: &[u8] = b"synthetic write-ahead log of the unreadable journal";

/// What a launch after an interrupted restore from the startup screen opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reopened {
    /// The journal that could not be opened, unchanged, with its log.
    Unchanged,
    /// The complete restored journal, with the other one kept aside.
    Restored,
}

/// Checks a launch that followed an interrupted restore from the startup screen: it opened either
/// the journal that could not be opened, unchanged, or the complete restored journal with the
/// other one kept aside, never an empty journal, and no file of the restore remains.
fn reopened_after_interruption(
    fixture: &Fixture,
    app: &AppState,
    unopened: StartupState,
    unreadable: &[u8],
    kept: &Entry,
) -> Reopened {
    let data_dir = fixture.paths().data_dir;
    let names = names_in(&data_dir);
    assert!(
        names
            .iter()
            .all(|name| !name.starts_with(".ttd-") && name != "restore-in-progress.json"),
        "{names:?}"
    );
    let aside: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| name.starts_with("journal.unreadable-"))
        .collect();
    let startup = app.startup_status();
    if startup.state != StartupState::Ready {
        assert_eq!(startup.state, unopened);
        assert_eq!(fixture.journal_bytes(), unreadable);
        assert_eq!(
            fs::read(data_dir.join("journal.sqlite-wal")).unwrap(),
            UNREADABLE_LOG
        );
        assert!(aside.is_empty(), "{names:?}");
        return Reopened::Unchanged;
    }
    assert_eq!(startup.message, None);
    assert_eq!(app.lock().list_entries().unwrap(), vec![kept.clone()]);
    let name = format!("journal.unreadable-{}.sqlite", noon().timestamp());
    assert!(
        aside.iter().all(|aside| aside.starts_with(&name)),
        "{names:?}"
    );
    assert_eq!(fs::read(data_dir.join(&name)).unwrap(), unreadable);
    assert_eq!(
        fs::read(data_dir.join(format!("{name}-wal"))).unwrap(),
        UNREADABLE_LOG
    );
    Reopened::Restored
}

/// local-data-protection — Safe restore / Interrupted restore: a restore from the startup screen
/// can stop at any moment, when the person quits or the Mac crashes or loses power. The next
/// launch opens either the journal that could not be opened, unchanged, or the complete restored
/// journal, never an empty one, and no restore file remains. A launch that stops while it
/// settles an interrupted restore leaves files that the following launch settles the same way.
#[test]
fn a_restore_from_the_startup_screen_that_stops_at_any_moment_never_opens_an_empty_journal() {
    let (_original, kept, backup) = backed_up_evening();

    for (create, state) in [
        (damaged_header as fn(&Path), StartupState::Failed),
        (newer_journal, StartupState::Unsupported),
    ] {
        let fixture = Fixture::new();
        let data_dir = fixture.paths().data_dir;
        fs::create_dir_all(&data_dir).unwrap();
        create(&fixture.paths().journal);
        fs::write(data_dir.join("journal.sqlite-wal"), UNREADABLE_LOG).unwrap();
        let unreadable = fixture.journal_bytes();
        let app = fixture.launch();
        assert_eq!(app.startup_status().state, state);
        app.lock().pick_restore_file(Some(backup.clone()));

        let (outcome, stops) = copies_at_interruptions(&fixture, || {
            app.lock()
                .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
        });
        assert_eq!(outcome.unwrap().entries, 1);
        let mut reopened = Vec::new();
        for stop in &stops {
            let (app, launch_stops) = copies_at_interruptions(stop, || stop.launch());
            let first = reopened_after_interruption(stop, &app, state, &unreadable, &kept);
            for launch_stop in &launch_stops {
                let app = launch_stop.launch();
                let next =
                    reopened_after_interruption(launch_stop, &app, state, &unreadable, &kept);
                assert_eq!(next, first);
            }
            reopened.push(first);
        }
        // Stops before the restored journal takes the journal's place keep the journal as it
        // was; every later stop keeps the restored journal.
        let replaced = reopened
            .iter()
            .position(|outcome| *outcome == Reopened::Restored)
            .unwrap();
        assert!(replaced > 0, "{reopened:?}");
        assert!(
            reopened[replaced..]
                .iter()
                .all(|outcome| *outcome == Reopened::Restored),
            "{reopened:?}"
        );
    }
}

/// local-data-protection — Safe restore / Interrupted restore: when the marker of an interrupted
/// restore cannot be settled, the start fails rather than create an empty journal where one was
/// kept aside. Erasing all app data removes the marker.
#[test]
fn a_restore_marker_that_cannot_be_settled_fails_the_start_until_app_data_is_erased() {
    let fixture = Fixture::new();
    let paths = fixture.paths();
    fs::create_dir_all(&paths.data_dir).unwrap();
    let kept = paths.data_dir.join("journal.unreadable-1795363200.sqlite");
    damaged_header(&kept);
    fs::write(&paths.restore_marker, b"synthetic damaged marker").unwrap();

    let app = fixture.launch();
    let startup = app.startup_status();
    assert_eq!(
        (startup.state, startup.message.as_deref()),
        (StartupState::Failed, Some(OPEN_FAILED))
    );
    assert_eq!(app.retry_startup(noon()).state, StartupState::Failed);
    assert!(!paths.journal.exists());
    assert!(kept.exists());

    let startup = app.erase_app_data(ERASE_CONFIRMATION, noon()).unwrap();
    assert_eq!(startup.state, StartupState::Ready);
    assert!(!paths.restore_marker.exists());
    assert!(!kept.exists());
}

#[test]
fn a_new_mac_restores_with_only_the_backup_file_and_its_passphrase() {
    let original = Fixture::new();
    let app = ready_with_backups(&original);
    let morning = app
        .lock()
        .save_entry(draft(
            "2026-11-21",
            Slot::Morning,
            "Synthetic morning to recover.",
        ))
        .unwrap();
    let evening = app
        .lock()
        .save_entry(draft(
            "2026-11-21",
            Slot::Evening,
            "Synthetic evening to recover.",
        ))
        .unwrap();
    app.backup_now(noon).unwrap();
    let backup = original
        .folder()
        .join(app.list_backups().unwrap().remove(0).name);

    // A clean Mac: no folder, no Keychain item, an empty journal.
    let clean = Fixture::new();
    let app = clean.launch();
    let picked = app.lock().pick_restore_file(Some(backup.clone())).unwrap();
    assert_eq!(
        Some(picked.name.as_str()),
        backup.file_name().and_then(|name| name.to_str())
    );
    let outcome = app
        .lock()
        .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
        .unwrap();
    assert_eq!(
        outcome,
        RestoreOutcome {
            entries: 2,
            safety_backup: false,
            set_aside: None
        }
    );
    assert_eq!(
        app.lock().entries_on("2026-11-21").unwrap(),
        vec![morning, evening]
    );
    // The picked file is used once; the backup folder of the clean Mac was never involved.
    let error = app
        .lock()
        .restore_backup(RestoreSource::Picked, PASSPHRASE, false, noon())
        .unwrap_err();
    assert_eq!(error, CommandError::backup_unavailable());
    assert!(names_in(&clean.folder()).is_empty());
    assert_eq!(app.lock().pick_restore_file(None), None);
}

/// The notes, revision and local summary of the week of 22 November 2026, and the number of
/// private milestones, as the reading commands return them.
fn reading_records(app: &AppState) -> (String, u32, Option<String>, usize) {
    let core = app.lock();
    let journal = core.journal().unwrap();
    let review = journal.weekly_review("2026-11-22").unwrap();
    let milestones = journal.milestones().unwrap().len();
    (review.notes, review.revision, review.summary, milestones)
}

#[test]
fn erasing_removes_app_data_and_secrets_but_never_the_backup_folder() {
    let fixture = Fixture::new();
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic entry to erase.",
        ))
        .unwrap();
    // Weekly notes, a local weekly summary and a private milestone, which Settings lists among
    // what erasing removes.
    {
        let core = app.lock();
        let journal = core.journal().unwrap();
        let review = journal
            .save_weekly_notes("2026-11-22", "Synthetic weekly notes to erase.", 0)
            .unwrap();
        journal.generate_weekly_summary(&review.week_start).unwrap();
        journal
            .save_milestone(journal_core::Milestone::new(
                "2026-11-21",
                "Synthetic milestone to erase",
            ))
            .unwrap();
    }
    let (notes, _, summary, milestones) = reading_records(&app);
    assert_eq!(notes, "Synthetic weekly notes to erase.");
    assert!(summary.is_some());
    assert_eq!(milestones, 1);
    // Synthetic files stand in for earlier backups and other files in the chosen folder.
    fs::write(
        fixture.folder().join("ttd-1-synthetic.ttd.age"),
        b"synthetic",
    )
    .unwrap();
    fs::write(fixture.folder().join("synthetic notes.txt"), b"synthetic").unwrap();
    let folder_before = names_in(&fixture.folder());
    // Leftover temporary copies, journals that a restore kept aside and the marker of an
    // interrupted restore are app data too.
    let leftovers = [
        ".ttd-incomplete-synthetic",
        ".ttd-restore-staging-synthetic",
        "journal.unreadable-1795363200.sqlite",
        "journal.unreadable-1795363200.sqlite-wal",
        "restore-in-progress.json",
    ]
    .map(|name| fixture.paths().data_dir.join(name));
    for leftover in &leftovers {
        fs::write(leftover, b"synthetic").unwrap();
    }

    let error = app.erase_app_data("erase", noon()).unwrap_err();
    assert_eq!(error, CommandError::confirmation());
    assert_eq!(app.lock().list_entries().unwrap().len(), 1);

    let startup = app.erase_app_data(ERASE_CONFIRMATION, noon()).unwrap();
    assert_eq!(startup.state, StartupState::Ready);
    assert!(app.lock().list_entries().unwrap().is_empty());
    assert_eq!(reading_records(&app), (String::new(), 0, None, 0));
    assert!(!fixture.paths().plan.exists());
    assert!(leftovers.iter().all(|leftover| !leftover.exists()));
    assert_eq!(fixture.keychain.contents().item, None);
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::NeedsFolder);
    assert!(!status.passphrase_available && !status.remembered);
    assert_eq!(names_in(&fixture.folder()), folder_before);
    drop(app);
    // The next launch finds the fresh journal and no remembered settings.
    let app = fixture.launch();
    assert!(app.lock().list_entries().unwrap().is_empty());
    assert_eq!(reading_records(&app), (String::new(), 0, None, 0));
    assert_eq!(app.backup_status(noon()).state, BackupState::NeedsFolder);
}

/// D-11: a Keychain error from erasing comes only after the journal and the backup settings were
/// erased and a fresh journal opened, so the interface can reload and name what remains.
#[test]
fn an_incomplete_erasure_is_reported_after_the_journal_and_settings_are_erased() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    let app = fixture.launch();
    app.choose_backup_folder(fixture.folder(), noon()).unwrap();
    app.set_backup_passphrase(secret(PASSPHRASE), true, noon())
        .unwrap();
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Synthetic entry to erase.",
        ))
        .unwrap();
    fixture.keychain.contents().failing = true;
    let error = app.erase_app_data(ERASE_CONFIRMATION, noon()).unwrap_err();
    assert_eq!(error, CommandError::keychain());
    assert_eq!(app.startup_status().state, StartupState::Ready);
    assert!(app.lock().list_entries().unwrap().is_empty());
    assert!(!fixture.paths().plan.exists());
    let status = app.backup_status(noon());
    assert_eq!(status.state, BackupState::NeedsFolder);
    assert!(!status.passphrase_available && !status.remembered);
    // Only the Keychain item remains.
    assert_eq!(
        fixture.keychain.contents().item.as_deref(),
        Some(PASSPHRASE)
    );
}

#[test]
fn the_journal_closes_at_exit_only_when_no_operation_holds_it() {
    let fixture = Fixture::new();
    let state = fixture.launch();
    {
        let core = state.lock();
        state.close_if_idle();
        assert!(core.list_entries().is_ok());
    }
    state.close_if_idle();
    assert_eq!(
        state.lock().list_entries().unwrap_err(),
        CommandError::not_ready()
    );
}

/// The vocabulary reader barrier is a protected startup upgrade even though it adds no SQL
/// columns: schema-5 records are never exposed for editing until their backup is published.
#[test]
fn schema_five_waits_for_backup_then_enables_expanded_emotions_at_launch() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    execute(
        &fixture.paths().journal,
        include_str!("../../../../../crates/journal-core/tests/common/schema-v5.sql"),
    );
    let before = fixture.journal_bytes();
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::NeedsMigration);
    assert_eq!(app.startup_status().from_version, Some(5));
    let mut entry = draft("2026-11-23", Slot::Morning, "A fictional new emotion.");
    entry["emotion"] = json!("overwhelmed");
    assert!(app.lock().save_entry(entry.clone()).is_err());
    assert_eq!(fixture.journal_bytes(), before);
    drop(app);

    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.folder()),
        remember: true,
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    assert_eq!(
        journal_core::schema_version(&fixture.paths().journal).unwrap(),
        Some(13)
    );
    assert_eq!(list_backups(&fixture.folder()).unwrap().len(), 1);
    assert_eq!(app.lock().list_entries().unwrap()[0].emotion, "calm");
    assert_eq!(app.lock().list_trash().unwrap()[0].entry.emotion, "anxious");
    let saved = app.lock().save_entry(entry).unwrap();
    drop(app);
    let reopened = fixture.launch();
    assert_eq!(
        reopened.lock().journal().unwrap().get(&saved.id).unwrap(),
        saved
    );
}

/// Renderer/native save, trash, encrypted restore and restart preserve original/new IDs and
/// authored multilingual custom words without deriving scores or discarding hidden choices.
#[test]
fn original_and_expanded_emotions_recover_through_native_state_and_restart() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    for (date, slot, emotion, trashed) in [
        ("2026-11-20", Slot::Morning, "calm", false),
        ("2026-11-20", Slot::Evening, "anxious", true),
        ("2026-11-21", Slot::Morning, "overwhelmed", false),
        ("2026-11-21", Slot::Evening, "grounded", true),
    ] {
        let mut entry = draft(
            date,
            slot,
            "Fictional preserved writing, avec une phrase française 🌱.",
        );
        entry["emotion"] = json!(emotion);
        entry["anotherEmotion"] = json!("Fixture: ému, 安心 🌱");
        entry["mood"] = json!(0);
        entry["energy"] = json!(10);
        let saved = app.lock().save_entry(entry).unwrap();
        if trashed {
            app.lock()
                .trash_entry(&saved.id, saved.revision, noon())
                .unwrap();
        }
    }
    let active = app.lock().list_entries().unwrap();
    let trash = app.lock().list_trash().unwrap();
    app.backup_now(noon).unwrap();
    let backup = app.list_backups().unwrap().remove(0);
    app.lock()
        .save_entry(draft(
            "2026-11-22",
            Slot::Morning,
            "Later fictional writing.",
        ))
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: backup.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert_eq!(app.lock().list_entries().unwrap(), active);
    assert_eq!(app.lock().list_trash().unwrap(), trash);
    assert_eq!(
        journal_core::schema_version(&fixture.paths().journal).unwrap(),
        Some(13)
    );
    drop(app);
    let reopened = fixture.launch();
    assert_eq!(reopened.lock().list_entries().unwrap(), active);
    assert_eq!(reopened.lock().list_trash().unwrap(), trash);
}

#[test]
fn schema_six_waits_for_a_verified_backup_before_guided_act_writes() {
    let fixture = Fixture::with_keychain(FakeKeychain::holding(PASSPHRASE));
    fs::create_dir_all(&fixture.paths().data_dir).unwrap();
    execute(
        &fixture.paths().journal,
        include_str!("../../../../../crates/journal-core/tests/common/schema-v6.sql"),
    );
    let before = fixture.journal_bytes();
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::NeedsMigration);
    assert_eq!(app.startup_status().from_version, Some(6));
    assert!(app.lock().journal().is_err());
    assert_eq!(fixture.journal_bytes(), before);
    drop(app);
    fixture.store_plan(&BackupPlan {
        folder: Some(fixture.folder()),
        remember: true,
        ..BackupPlan::default()
    });
    let app = fixture.launch();
    assert_eq!(app.startup_status().state, StartupState::Ready);
    assert_eq!(
        journal_core::schema_version(&fixture.paths().journal).unwrap(),
        Some(13)
    );
    let mut draft =
        journal_core::GuidedExercise::new("2026-12-03", "act.defusion.v1", None).unwrap();
    // Deliberate multilingual synthetic fixture.
    draft.answers.insert(
        "thought".into(),
        "Fixture: une pensée, sans conclusion automatique 日本語".into(),
    );
    let saved = app
        .lock()
        .journal()
        .unwrap()
        .save_guided_exercise(draft, noon().timestamp())
        .unwrap();
    assert_eq!(app.lock().journal().unwrap().list().unwrap().len(), 2);
    assert_eq!(
        app.lock().journal().unwrap().trash_items().unwrap().len(),
        2
    );
    drop(app);
    let reopened = fixture.launch();
    assert_eq!(
        reopened
            .lock()
            .journal()
            .unwrap()
            .guided_exercise(&saved.id)
            .unwrap(),
        saved
    );
}

#[test]
fn guided_only_and_trash_only_data_get_native_safety_backup_and_recover_after_restart() {
    for trashed in [false, true] {
        let fixture = Fixture::new();
        let app = ready_with_backups(&fixture);
        app.backup_now(noon).unwrap();
        let empty = app.list_backups().unwrap().remove(0);
        let mut exercise =
            journal_core::GuidedExercise::new("2026-12-03", "act.values-action.v1", None).unwrap();
        // Deliberate multilingual synthetic fixture.
        exercise.answers.insert(
            "value".into(),
            "Fixture: être présent pour les autres 日本語".into(),
        );
        let first = app
            .lock()
            .journal()
            .unwrap()
            .save_guided_exercise(exercise, noon().timestamp())
            .unwrap();
        let mut edited = first.clone();
        edited
            .answers
            .insert("action".into(), "A fictional finite next step.".into());
        let edited = app
            .lock()
            .journal()
            .unwrap()
            .save_guided_exercise(edited, noon().timestamp() + 1)
            .unwrap();
        if trashed {
            app.lock()
                .journal()
                .unwrap()
                .trash_guided_exercise(&edited.id, edited.revision, noon().timestamp() + 2)
                .unwrap();
        }
        assert!(app.lock().journal().unwrap().holds_cbt_records().unwrap());
        let outcome = app
            .lock()
            .restore_backup(
                RestoreSource::Registered { name: empty.name },
                PASSPHRASE,
                false,
                noon() + Duration::minutes(1),
            )
            .unwrap();
        assert!(outcome.safety_backup);
        assert!(
            app.lock()
                .journal()
                .unwrap()
                .guided_exercises()
                .unwrap()
                .is_empty()
        );
        assert!(
            app.lock()
                .journal()
                .unwrap()
                .guided_trash()
                .unwrap()
                .is_empty()
        );
        let safety = app
            .list_backups()
            .unwrap()
            .into_iter()
            .find(|backup| backup.created_at == noon().timestamp() + 60)
            .unwrap();
        app.lock()
            .restore_backup(
                RestoreSource::Registered { name: safety.name },
                PASSPHRASE,
                false,
                noon() + Duration::minutes(2),
            )
            .unwrap();
        drop(app);
        let reopened = fixture.launch();
        let core = reopened.lock();
        let journal = core.journal().unwrap();
        let restored = if trashed {
            journal.guided_trash().unwrap()[0].exercise.clone()
        } else {
            journal.guided_exercise(&edited.id).unwrap()
        };
        assert_eq!(restored, edited);
        assert_eq!(
            journal.guided_exercise_history(&edited.id).unwrap(),
            vec![first, edited]
        );
    }
}

#[test]
fn tag_only_records_get_a_safety_backup_and_recover_after_restart() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    app.backup_now(noon).unwrap();
    let empty = app.list_backups().unwrap().remove(0);
    let tags = app
        .lock()
        .journal()
        .unwrap()
        .change_tags(
            journal_core::TagChange::CreateAndAssign {
                tag: journal_core::Tag::new("Synthetic project"),
                target: journal_core::TagTarget::Date {
                    date: "2026-12-10".into(),
                },
            },
            0,
        )
        .unwrap();
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: empty.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert!(
        app.lock()
            .journal()
            .unwrap()
            .tags()
            .unwrap()
            .tags
            .is_empty()
    );
    let safety = app
        .list_backups()
        .unwrap()
        .into_iter()
        .find(|backup| backup.created_at == noon().timestamp() + 60)
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: safety.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(2),
        )
        .unwrap();
    drop(app);
    assert_eq!(
        fixture.launch().lock().journal().unwrap().tags().unwrap(),
        tags
    );
}

#[test]
fn keyword_only_records_get_a_safety_backup_with_method_versions() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    app.backup_now(noon).unwrap();
    let empty = app.list_backups().unwrap().remove(0);
    let keyword = journal_core::Keyword::new("Synthetic purpose");
    app.lock()
        .journal()
        .unwrap()
        .save_keyword(keyword.clone(), 0)
        .unwrap();
    app.lock()
        .journal()
        .unwrap()
        .analyse_keywords(
            &journal_core::KeywordRequest {
                from: "2026-12-10".into(),
                to: "2026-12-10".into(),
                selection: journal_core::KeywordSelection::Saved {
                    id: keyword.id,
                    method: journal_core::KeywordMethod::Exact,
                },
            },
            noon().timestamp(),
        )
        .unwrap();
    let original = app.lock().journal().unwrap().keyword_library().unwrap();
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: empty.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert!(
        app.lock()
            .journal()
            .unwrap()
            .keyword_library()
            .unwrap()
            .keywords
            .is_empty()
    );
    let safety = app
        .list_backups()
        .unwrap()
        .into_iter()
        .find(|backup| backup.created_at == noon().timestamp() + 60)
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: safety.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(2),
        )
        .unwrap();
    drop(app);
    assert_eq!(
        fixture
            .launch()
            .lock()
            .journal()
            .unwrap()
            .keyword_library()
            .unwrap(),
        original
    );
}

#[test]
fn goal_only_journal_requires_safety_backup_and_recovers_independent_history() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    app.backup_now(noon).unwrap();
    let empty = app.list_backups().unwrap().remove(0);
    let definition =
        journal_core::GoalDefinition::new("Synthetic native goal", "2026-11-01T10:00", "UTC");
    let goal = app
        .lock()
        .journal()
        .unwrap()
        .change_goal(
            journal_core::GoalChange::Save {
                definition,
                revision: 0,
            },
            noon().timestamp(),
        )
        .unwrap();
    app.lock()
        .journal()
        .unwrap()
        .change_goal(
            journal_core::GoalChange::Record {
                goal_id: goal.definition.id,
                revision: goal.revision,
                event: journal_core::GoalEventInput::new(
                    journal_core::GoalEventKind::Urge,
                    "2026-11-20T10:00",
                ),
                confirmed_lapse: false,
            },
            noon().timestamp(),
        )
        .unwrap();
    let original = app.lock().journal().unwrap().goals().unwrap();
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: empty.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert!(app.lock().journal().unwrap().goals().unwrap().is_empty());
    let safety = app
        .list_backups()
        .unwrap()
        .into_iter()
        .find(|b| b.created_at == noon().timestamp() + 60)
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: safety.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(2),
        )
        .unwrap();
    drop(app);
    assert_eq!(
        fixture.launch().lock().journal().unwrap().goals().unwrap(),
        original
    );
}

#[test]
fn semantic_identity_only_journal_still_gets_a_safety_backup_before_replacement() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    app.backup_now(noon).unwrap();
    let empty = app.list_backups().unwrap().remove(0);
    // Content-free deletion/retry identities must receive the same safety protection.
    rusqlite::Connection::open(&fixture.paths().journal)
        .unwrap()
        .execute(
            "INSERT INTO semantic_ids(id) VALUES('550e8400-e29b-41d4-a716-446655440000')",
            [],
        )
        .unwrap();
    assert!(
        app.lock()
            .journal()
            .unwrap()
            .holds_semantic_records()
            .unwrap()
    );
    let outcome = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: empty.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert!(outcome.safety_backup);
    assert!(
        !app.lock()
            .journal()
            .unwrap()
            .holds_semantic_records()
            .unwrap()
    );
    let safety = app
        .list_backups()
        .unwrap()
        .into_iter()
        .find(|b| b.created_at == noon().timestamp() + 60)
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: safety.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(2),
        )
        .unwrap();
    drop(app);
    assert!(
        fixture
            .launch()
            .lock()
            .journal()
            .unwrap()
            .holds_semantic_records()
            .unwrap()
    );
}

#[test]
fn memory_cards_and_creation_identities_get_native_safety_recovery_without_an_entry() {
    for keep_card in [false, true] {
        let fixture = Fixture::new();
        let app = ready_with_backups(&fixture);
        app.backup_now(noon).unwrap();
        let empty = app.list_backups().unwrap().remove(0);
        let id = "550e8400-e29b-41d4-a716-446655440000";
        let connection = rusqlite::Connection::open(&fixture.paths().journal).unwrap();
        connection
            .execute(
                "INSERT INTO memory_ids(id,creation_hash) VALUES(?1,?2)",
                rusqlite::params![id, "0".repeat(64)],
            )
            .unwrap();
        if keep_card {
            // A valid source-linked card after its original entry was permanently removed.
            let card = json!({"id":id,"revision":1,"createdAt":noon().timestamp(),"title":"Synthetic chosen memory",
                "hidden":false,"date":"2026-11-22","slot":"morning","method":"source-linked-memory-v1","offsets":"utf16-code-units-half-open-field-v1",
                "source":{"entryId":"550e8400-e29b-41d4-a716-446655440001","entryRevision":1,"field":"writing","startOffset":0,"endOffset":2,"fingerprint":"1".repeat(64)}});
            connection
                .execute(
                    "INSERT INTO memory_cards(id,payload) VALUES(?1,?2)",
                    rusqlite::params![id, card.to_string()],
                )
                .unwrap();
        }
        drop(connection);
        assert!(
            app.lock()
                .journal()
                .unwrap()
                .holds_memory_records()
                .unwrap()
        );
        let outcome = app
            .lock()
            .restore_backup(
                RestoreSource::Registered { name: empty.name },
                PASSPHRASE,
                false,
                noon() + Duration::minutes(1),
            )
            .unwrap();
        assert!(outcome.safety_backup);
        assert!(
            !app.lock()
                .journal()
                .unwrap()
                .holds_memory_records()
                .unwrap()
        );
        let safety = app
            .list_backups()
            .unwrap()
            .into_iter()
            .find(|b| b.created_at == noon().timestamp() + 60)
            .unwrap();
        app.lock()
            .restore_backup(
                RestoreSource::Registered { name: safety.name },
                PASSPHRASE,
                false,
                noon() + Duration::minutes(2),
            )
            .unwrap();
        drop(app);
        let restarted = fixture.launch();
        assert!(
            restarted
                .lock()
                .journal()
                .unwrap()
                .holds_memory_records()
                .unwrap()
        );
        let cards = restarted
            .lock()
            .journal()
            .unwrap()
            .memory_cards(true)
            .unwrap();
        assert_eq!(cards.len(), usize::from(keep_card));
        if let Some(card) = cards.first() {
            assert!(!card.current);
            assert!(card.excerpt.is_none());
        }
    }
}
#[test]
fn question_identity_only_journal_gets_native_safety_recovery_before_replacement() {
    let fixture = Fixture::new();
    let app = ready_with_backups(&fixture);
    app.backup_now(noon).unwrap();
    let empty = app.list_backups().unwrap().remove(0);
    let connection = rusqlite::Connection::open(&fixture.paths().journal).unwrap();
    connection
        .execute(
            "INSERT INTO question_ids(id,creation_hash) VALUES(?1,?2)",
            rusqlite::params!["550e8400-e29b-41d4-a716-446655440000", "0".repeat(64)],
        )
        .unwrap();
    drop(connection);
    let result = app
        .lock()
        .restore_backup(
            RestoreSource::Registered { name: empty.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(1),
        )
        .unwrap();
    assert!(result.safety_backup);
    assert!(
        !app.lock()
            .journal()
            .unwrap()
            .holds_question_records()
            .unwrap()
    );
    let safety = app
        .list_backups()
        .unwrap()
        .into_iter()
        .find(|b| b.created_at == noon().timestamp() + 60)
        .unwrap();
    app.lock()
        .restore_backup(
            RestoreSource::Registered { name: safety.name },
            PASSPHRASE,
            false,
            noon() + Duration::minutes(2),
        )
        .unwrap();
    drop(app);
    let restarted = fixture.launch();
    assert!(
        restarted
            .lock()
            .journal()
            .unwrap()
            .holds_question_records()
            .unwrap()
    );
}
