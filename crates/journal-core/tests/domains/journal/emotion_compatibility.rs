#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../common/mod.rs"]
mod common;

use common::{
    BACKUP_MAGIC, NOW, PASSPHRASE, REGISTRY_FILE, age_files, backup_plaintext, decrypt,
    encrypt_quickly, image_user_version, previous_journal, version_2_journal,
};
use journal_core::{Entry, Error, Journal, Slot, emotion_vocabulary, list_backups, schema_version};
use rusqlite::{Connection, types::Value};
use std::{collections::BTreeMap, fs, path::Path};

// Captured before changing schema.rs from 5 to 6. Neither definitions nor row payloads are
// generated from the current schema or current domain types by these compatibility checks.
const FROZEN_V5: &str = include_str!("../../common/schema-v5.sql");

fn frozen_journal(path: &Path, version: u32) {
    match version {
        1 => {
            previous_journal(path);
        }
        2 => version_2_journal(path),
        3..=5 => {
            let connection = Connection::open(path).unwrap();
            connection.execute_batch(FROZEN_V5).unwrap();
            // Schemas 3/4 used these same entry/reading/worksheet payloads, with no practice
            // tables before 5 and no worksheet tables before 4.
            if version < 5 {
                connection.execute_batch("DROP TABLE cbt_practice_links; DROP TABLE cbt_practice_operations; DROP TABLE cbt_practice_history; DROP TABLE cbt_practice_paths;").unwrap();
            }
            if version < 4 {
                connection.execute_batch("DROP TABLE cbt_session_history; DROP TABLE cbt_sessions; DROP TABLE cbt_plan_history; DROP TABLE cbt_action_plans;").unwrap();
            }
            connection
                .pragma_update(None, "user_version", version)
                .unwrap();
        }
        _ => panic!("unsupported synthetic fixture"),
    }
}

fn rows(path: &Path) -> BTreeMap<String, Vec<Vec<Value>>> {
    let connection = Connection::open(path).unwrap();
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    tables
        .into_iter()
        .map(|table| {
            let columns = if table == "cbt_practice_links" {
                "operation_id,practice_id,session_id,plan_id"
            } else {
                "*"
            };
            let mut query = connection
                .prepare(&format!("SELECT {columns} FROM {table} ORDER BY 1"))
                .unwrap();
            let count = query.column_count();
            let rows = query
                .query_map([], |row| {
                    (0..count)
                        .map(|i| row.get(i))
                        .collect::<Result<Vec<Value>, _>>()
                })
                .unwrap()
                .map(Result::unwrap)
                .collect();
            (table, rows)
        })
        .collect()
}

/// Safe migrations: every supported version waits for a verified encrypted backup, retains
/// its own exact row values (apart from the historical 1→2 progress addition), then accepts
/// expanded IDs only in a journal that declares the newer-reader barrier.
#[test]
fn schemas_one_through_five_require_protection_before_accepting_expanded_ids() {
    for version in 1..=5 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("previous.sqlite");
        let folder = directory.path().join("backups");
        fs::create_dir(&folder).unwrap();
        frozen_journal(&path, version);
        let before = fs::read(&path).unwrap();
        let records = rows(&path);
        assert_eq!(schema_version(&path).unwrap(), Some(version));
        assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(
            Journal::migrate_with_backup(&path, &directory.path().join("missing"), PASSPHRASE, NOW)
                .err(),
            Some(Error::BackupFolder)
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(schema_version(&path).unwrap(), Some(version));
        let journal = Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).unwrap();
        assert_eq!(schema_version(&path).unwrap(), Some(11));
        let backups = list_backups(&folder).unwrap();
        assert_eq!(backups.len(), 1);
        let plaintext = decrypt(&folder.join(&backups[0].name), PASSPHRASE);
        assert_eq!(
            image_user_version(&plaintext[BACKUP_MAGIC.len() + 1..]),
            version
        );
        let protected = directory.path().join("protected.sqlite");
        fs::write(&protected, &plaintext[BACKUP_MAGIC.len() + 1..]).unwrap();
        // Normalise the snapshot image's WAL header before opening it independently.
        let mut image = fs::read(&protected).unwrap();
        image[18..20].copy_from_slice(&[1, 1]);
        fs::write(&protected, image).unwrap();
        assert_eq!(
            rows(&protected),
            records,
            "backup retains schema {version} rows"
        );
        if version > 1 {
            let upgraded = rows(&path);
            for (table, original) in records {
                assert_eq!(upgraded[&table], original, "schema {version}, {table}");
            }
        }
        let mut entry = Entry::draft("2026-12-01", Slot::Morning);
        entry.emotion = "overwhelmed".into();
        entry.another_emotion = "Fixture: débordé, 安心 🌱".into();
        entry.mood = Some(0);
        entry.energy = Some(10);
        let saved = journal.save(entry).unwrap();
        drop(journal);
        assert_eq!(Journal::open(&path).unwrap().get(&saved.id).unwrap(), saved);
    }
}

/// The newest prior reader's barrier may advance only after every protection step succeeds.
#[test]
fn schema_five_backup_failures_leave_the_original_journal_unmodified() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("previous.sqlite");
    frozen_journal(&path, 5);
    let before = fs::read(&path).unwrap();
    let folder = directory.path().join("backups");
    fs::create_dir(&folder).unwrap();
    for (passphrase, registry, expected) in [
        ("short", None, Error::Passphrase),
        (
            PASSPHRASE,
            Some("damaged synthetic registry"),
            Error::BackupRegistry,
        ),
    ] {
        if let Some(registry) = registry {
            fs::write(folder.join(REGISTRY_FILE), registry).unwrap();
        }
        assert_eq!(
            Journal::migrate_with_backup(&path, &folder, passphrase, NOW).err(),
            Some(expected)
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(schema_version(&path).unwrap(), Some(5));
        assert!(age_files(&folder).is_empty());
        assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
    }
    fs::remove_file(folder.join(REGISTRY_FILE)).unwrap();
    Connection::open(&path).unwrap().execute("UPDATE journal_entries SET payload=json_set(payload,'$.mood',11) WHERE trashed_at IS NULL", []).unwrap();
    let invalid_before = fs::read(&path).unwrap();
    assert_eq!(
        Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).err(),
        Some(Error::BackupValidation)
    );
    assert_eq!(fs::read(&path).unwrap(), invalid_before);
    assert_eq!(schema_version(&path).unwrap(), Some(5));
    assert!(age_files(&folder).is_empty());
}

/// All 72 original/expanded IDs, independent answers, multilingual custom words, deletion
/// instants and pre-existing reading/CBT/practice records survive one encrypted recovery.
#[test]
fn expanded_ids_and_existing_records_survive_encrypted_recovery_together() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("previous.sqlite");
    let folder = directory.path().join("backups");
    fs::create_dir(&folder).unwrap();
    frozen_journal(&path, 5);
    let journal = Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).unwrap();
    let expanded_fixture: Vec<Entry> =
        serde_json::from_str(include_str!("../../fixtures/emotion-v2-entries.json")).unwrap();
    for (index, expected) in expanded_fixture.into_iter().enumerate() {
        let saved = journal
            .save(Entry {
                revision: 0,
                ..expected.clone()
            })
            .unwrap();
        assert_eq!(saved, expected);
        if index == 1 {
            journal.trash(&saved.id, saved.revision, NOW + 80).unwrap();
        }
    }
    for (index, emotion) in emotion_vocabulary().emotions.iter().enumerate() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()
            + chrono::Duration::days(index as i64);
        let mut entry = Entry::draft(
            &date.to_string(),
            if index % 2 == 0 {
                Slot::Morning
            } else {
                Slot::Evening
            },
        );
        entry.document =
            common::document("Fictional preserved writing, avec une phrase française 🌱.");
        entry.emotion = emotion.id.clone();
        entry.another_emotion = format!("Fixture {}: ému, 安心 🌱", emotion.id);
        entry.mood = Some(0);
        entry.energy = if index % 2 == 0 { None } else { Some(10) };
        let saved = journal.save(entry).unwrap();
        if index % 3 == 0 {
            journal
                .trash(&saved.id, saved.revision, NOW + index as i64)
                .unwrap();
        }
    }
    let active = journal.list().unwrap();
    let trash = journal.trash_items().unwrap();
    let records = rows(&path);
    let backup = journal.backup_to(&folder, PASSPHRASE, NOW + 100).unwrap();
    let restored_path = directory.path().join("restored.sqlite");
    let mut restored = Journal::open(&restored_path).unwrap();
    restored
        .save(Entry::draft("2026-12-02", Slot::Evening))
        .unwrap();
    restored.restore_from(&backup.path, PASSPHRASE).unwrap();
    assert_eq!(restored.list().unwrap(), active);
    assert_eq!(restored.trash_items().unwrap(), trash);
    assert_eq!(rows(&restored_path), records);
    drop(restored);
    assert_eq!(schema_version(&restored_path).unwrap(), Some(11));
    assert_eq!(
        Journal::open(&restored_path).unwrap().list().unwrap(),
        active
    );
}

/// Unknown active or trashed identifiers are validation errors, never a request to drop or
/// relabel a record, and failure does not alter even the acknowledged journal's file bytes.
#[test]
fn unknown_active_or_trashed_ids_cannot_replace_the_live_journal() {
    let directory = tempfile::tempdir().unwrap();
    let live_path = directory.path().join("live.sqlite");
    let mut live = Journal::open(&live_path).unwrap();
    let mut current = Entry::draft("2026-12-01", Slot::Morning);
    current.emotion = "grounded".into();
    let current = live.save(current).unwrap();
    for trashed in [false, true] {
        let source_path = directory.path().join(format!("source-{trashed}.sqlite"));
        let source = Journal::open(&source_path).unwrap();
        let entry = source
            .save(Entry::draft("2026-11-22", Slot::Evening))
            .unwrap();
        if trashed {
            source.trash(&entry.id, entry.revision, NOW).unwrap();
        }
        drop(source);
        Connection::open(&source_path).unwrap().execute("UPDATE journal_entries SET payload=json_set(payload,'$.emotion','unknown-future-word')", []).unwrap();
        let backup = directory.path().join(format!("unknown-{trashed}.age"));
        fs::write(
            &backup,
            encrypt_quickly(
                &backup_plaintext(&fs::read(&source_path).unwrap()),
                PASSPHRASE,
            ),
        )
        .unwrap();
        let before = fs::read(&live_path).unwrap();
        assert_eq!(live.restore_from(&backup, PASSPHRASE), Err(Error::Restore));
        assert_eq!(live.list().unwrap(), vec![current.clone()]);
        assert_eq!(fs::read(&live_path).unwrap(), before);
    }
}
