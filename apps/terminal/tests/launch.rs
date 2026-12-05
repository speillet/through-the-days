//! terminal-journal — Exclusive ownership at launch and Refusal instead of repair, through the
//! public launch API on temporary data folders with synthetic journals.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use journal_core::{Entry, Journal, Slot};
use journal_host::{
    ownership::{DATA_LOCK_FILE, lock_data_folder},
    paths::DataPaths,
};
use serde_json::json;
use std::{collections::BTreeMap, fs, io, path::Path};
use through_the_days_terminal::launch::{self, Refusal, Session};

/// Every file directly in `folder`, by name, with its bytes.
fn snapshot(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeMap::new();
    };
    entries
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().unwrap().is_file())
        .map(|entry| {
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
            )
        })
        .collect()
}

/// A data folder holding a current journal with one synthetic Morning entry.
fn journal_in(folder: &Path) -> DataPaths {
    let paths = DataPaths::new(folder.to_path_buf());
    let journal = Journal::open(&paths.journal).unwrap();
    let mut entry = Entry::draft("2026-12-03", Slot::Morning);
    entry.document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Fictional morning: une journée paisible 🌿"}
    ]}]});
    journal.save(entry).unwrap();
    drop(journal);
    paths
}

fn refusal(paths: &DataPaths) -> Refusal {
    match launch::open(paths) {
        Ok(_) => panic!("the journal opened"),
        Err(refusal) => refusal,
    }
}

fn opened(paths: &DataPaths) -> Session {
    match launch::open(paths) {
        Ok(session) => session,
        Err(refusal) => panic!("refused: {refusal:?}"),
    }
}

/// Runs `sql` on the journal through a separate connection, as a crafted fixture.
fn execute(paths: &DataPaths, sql: &str) {
    rusqlite::Connection::open(&paths.journal)
        .unwrap()
        .execute_batch(sql)
        .unwrap();
}

/// terminal-journal — Refusal instead of repair / No journal yet.
#[test]
fn a_missing_data_folder_or_journal_creates_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let missing = DataPaths::new(directory.path().join("missing"));
    assert_eq!(refusal(&missing), Refusal::NoDataFolder);
    assert!(!missing.data_dir.exists());

    let empty = DataPaths::new(directory.path().to_path_buf());
    assert_eq!(refusal(&empty), Refusal::NoJournal);
    assert!(snapshot(directory.path()).is_empty());

    fs::write(&empty.journal, b"").unwrap();
    let before = snapshot(directory.path());
    assert_eq!(refusal(&empty), Refusal::NoJournal);
    assert_eq!(snapshot(directory.path()), before);
    assert!(!directory.path().join(DATA_LOCK_FILE).exists());
}

/// terminal-journal — Exclusive ownership at launch / Desktop app is open.
#[test]
fn a_folder_held_by_another_program_is_refused_and_left_byte_identical() {
    let directory = tempfile::tempdir().unwrap();
    let paths = journal_in(directory.path());
    let _owner = lock_data_folder(&paths.data_dir).unwrap();
    let before = snapshot(directory.path());
    assert_eq!(refusal(&paths), Refusal::AlreadyOpen);
    assert_eq!(snapshot(directory.path()), before);
}

/// terminal-journal — Refusal instead of repair / Unfinished restore.
#[test]
fn an_unfinished_restore_is_refused_without_touching_its_files() {
    let directory = tempfile::tempdir().unwrap();
    let paths = journal_in(directory.path());
    fs::write(
        &paths.restore_marker,
        br#"{"setAside":"journal.unreadable-1.sqlite","restored":".ttd-restore-staging-x"}"#,
    )
    .unwrap();
    let before = snapshot(directory.path());
    assert_eq!(refusal(&paths), Refusal::UnfinishedRestore);
    assert_eq!(snapshot(directory.path()), before);
    assert!(!directory.path().join(DATA_LOCK_FILE).exists());
}

/// Asserts that refusing left the journal database byte-identical and created nothing beyond
/// the ownership lock and SQLite's read companions: reading a write-ahead-log journal, even
/// through the read-only inspection the desktop also uses, adds an empty log and its index.
fn assert_journal_unchanged(before: &BTreeMap<String, Vec<u8>>, after: &BTreeMap<String, Vec<u8>>) {
    assert_eq!(after.get("journal.sqlite"), before.get("journal.sqlite"));
    for (name, bytes) in after {
        match name.as_str() {
            "journal.sqlite" | DATA_LOCK_FILE | "journal.sqlite-shm" => {}
            "journal.sqlite-wal" => assert!(bytes.is_empty(), "the log holds no change"),
            other => panic!("unexpected file {other}"),
        }
    }
}

/// terminal-journal — Refusal instead of repair / Journal needs an upgrade or is newer, and a
/// damaged journal.
#[test]
fn older_newer_and_damaged_journals_are_refused_and_stay_byte_identical() {
    // Version 5 is older than the current schema; 99 stands for a future one.
    for (version, expected) in [(5, Refusal::NeedsUpgrade), (99, Refusal::Unsupported)] {
        let directory = tempfile::tempdir().unwrap();
        let paths = journal_in(directory.path());
        execute(&paths, &format!("PRAGMA user_version={version};"));
        let before = snapshot(directory.path());
        assert_eq!(refusal(&paths), expected, "version {version}");
        assert_journal_unchanged(&before, &snapshot(directory.path()));
    }
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().to_path_buf());
    fs::write(
        &paths.journal,
        b"A synthetic file that is not a database at all, long enough to have a header.",
    )
    .unwrap();
    let before = snapshot(directory.path());
    assert_eq!(refusal(&paths), Refusal::Damaged);
    assert_journal_unchanged(&before, &snapshot(directory.path()));
}

/// terminal-journal — Exclusive ownership at launch / Ownership released on quit.
#[test]
fn a_current_journal_opens_and_is_owned_until_the_session_ends() {
    let directory = tempfile::tempdir().unwrap();
    let paths = journal_in(directory.path());
    let session = opened(&paths);
    let entries = session.journal().entries_on("2026-12-03").unwrap();
    assert_eq!(entries.len(), 1);
    assert!(!session.preferences_unreadable());
    assert_eq!(
        lock_data_folder(&paths.data_dir).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    drop(session);
    assert!(lock_data_folder(&paths.data_dir).is_ok());
}

/// D-016: preferences that cannot be read fall back to the defaults and are never rewritten.
#[test]
fn unreadable_preferences_fall_back_to_the_defaults_and_are_left_as_stored() {
    let directory = tempfile::tempdir().unwrap();
    let paths = journal_in(directory.path());
    execute(
        &paths,
        "INSERT OR REPLACE INTO preferences(key, value) VALUES('display', 'synthetic unreadable value');",
    );
    let session = opened(&paths);
    assert!(session.preferences_unreadable());
    assert_eq!(session.preferences(), &journal_core::Preferences::default());
    drop(session);
    let stored: String = rusqlite::Connection::open(&paths.journal)
        .unwrap()
        .query_row(
            "SELECT value FROM preferences WHERE key='display'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, "synthetic unreadable value");
}
