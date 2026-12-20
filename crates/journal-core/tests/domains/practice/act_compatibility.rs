#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../../common/mod.rs"]
mod common;

use common::{BACKUP_MAGIC, NOW, PASSPHRASE, REGISTRY_FILE, decrypt, image_user_version};
use journal_core::{Error, GuidedExercise, Journal, list_backups, schema_version, verify_backup};
use rusqlite::{Connection, types::Value};
use std::{collections::BTreeMap, fs, path::Path};

fn frozen(path: &Path) {
    Connection::open(path)
        .unwrap()
        .execute_batch(include_str!("../../common/schema-v6.sql"))
        .unwrap();
}

#[test]
fn schema13_cbt_library_upgrade_preserves_every_record_and_verified_old_backup() {
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join("schema13.sqlite");
    let folder = data.path().join("backups");
    fs::create_dir(&folder).unwrap();
    common::execute(&path, include_str!("../../common/schema-v13.sql"));
    let original = rows(&path);
    let before = fs::read(&path).unwrap();
    assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
    assert_eq!(
        Journal::migrate_with_backup(&path, &folder, "short", NOW).err(),
        Some(Error::Passphrase)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    let journal = Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).unwrap();
    assert_eq!(schema_version(&path).unwrap(), Some(14));
    assert_eq!(rows(&path), original);
    let older = journal.guided_exercises().unwrap().remove(0);
    assert_eq!(older.template_id, "act.values-action.v1");
    for template in ["cbt.coping-estimate.v1", "cbt.positive-evidence.v1"] {
        let exercise = journal_core::guided_catalog()
            .template(template)
            .unwrap()
            .exercise;
        let request = journal_core::CbtPracticeStart {
            operation_id: uuid::Uuid::new_v4().to_string(),
            target: "A fictional concern to return to.".into(),
            date: "2026-12-17".into(),
            exercise,
            analysis: None,
        };
        let created = journal
            .create_cbt_practice(request.clone(), NOW + 1)
            .unwrap();
        assert_eq!(
            created.attempt.guided.as_ref().unwrap().template_id,
            template
        );
        assert_eq!(
            journal.create_cbt_practice(request, NOW + 2).unwrap(),
            created
        );
        let later = journal
            .create_cbt_practice_attempt(
                &created.practice.id,
                created.practice.revision,
                "2026-12-18",
                exercise,
                &uuid::Uuid::new_v4().to_string(),
                NOW + 3,
            )
            .unwrap();
        assert_ne!(later.guided.unwrap().id, created.attempt.guided.unwrap().id);
    }
    assert_eq!(journal.guided_exercise(&older.id).unwrap(), older);
    let backup = folder.join(&list_backups(&folder).unwrap()[0].name);
    verify_backup(&backup, PASSPHRASE).unwrap();
    let plain = decrypt(&backup, PASSPHRASE);
    assert_eq!(image_user_version(&plain[BACKUP_MAGIC.len() + 1..]), 13);
    let restored_path = data.path().join("restored.sqlite");
    let mut restored = Journal::open(&restored_path).unwrap();
    restored.restore_from(&backup, PASSPHRASE).unwrap();
    assert_eq!(schema_version(&restored_path).unwrap(), Some(14));
    assert_eq!(rows(&restored_path), original);
    assert_eq!(restored.guided_exercise(&older.id).unwrap(), older);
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
            let values = query
                .query_map([], |row| {
                    (0..count)
                        .map(|i| row.get(i))
                        .collect::<Result<Vec<Value>, _>>()
                })
                .unwrap()
                .map(Result::unwrap)
                .collect();
            (table, values)
        })
        .collect()
}

/// The exact schema-6 definitions and synthetic payloads were verified with the previous core
/// before its schema constant changed. They include old/new emotion IDs and legacy records.
#[test]
fn frozen_schema_six_requires_protected_upgrade_and_keeps_all_existing_rows() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.sqlite");
    let folder = directory.path().join("backups");
    fs::create_dir(&folder).unwrap();
    frozen(&path);
    let before = fs::read(&path).unwrap();
    let original = rows(&path);
    assert_eq!(schema_version(&path).unwrap(), Some(6));
    assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(
        Journal::migrate_with_backup(&path, &directory.path().join("missing"), PASSPHRASE, NOW)
            .err(),
        Some(Error::BackupFolder)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(
        Journal::migrate_with_backup(&path, &folder, "short", NOW).err(),
        Some(Error::Passphrase)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::write(folder.join(REGISTRY_FILE), "not a registry").unwrap();
    assert_eq!(
        Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).err(),
        Some(Error::BackupRegistry)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::remove_file(folder.join(REGISTRY_FILE)).unwrap();
    let journal = Journal::migrate_with_backup(&path, &folder, PASSPHRASE, NOW).unwrap();
    assert_eq!(schema_version(&path).unwrap(), Some(14));
    let upgraded = rows(&path);
    for (table, values) in &original {
        assert_eq!(upgraded.get(table), Some(values), "legacy table {table}");
    }
    let migrated_ids = &upgraded["cbt_practice_creation_ids"];
    assert_eq!(migrated_ids.len(), original["cbt_practice_paths"].len());
    for path in &original["cbt_practice_paths"] {
        assert!(migrated_ids.contains(&vec![path[1].clone()]));
    }
    assert!(journal.guided_exercises().unwrap().is_empty());
    assert!(journal.guided_trash().unwrap().is_empty());
    let backup = folder.join(&list_backups(&folder).unwrap()[0].name);
    let plaintext = decrypt(&backup, PASSPHRASE);
    assert_eq!(image_user_version(&plaintext[BACKUP_MAGIC.len() + 1..]), 6);
    verify_backup(&backup, PASSPHRASE).unwrap();
    assert_eq!(journal.list().unwrap().len(), 2);
    assert_eq!(journal.trash_items().unwrap().len(), 2);
    assert_eq!(journal.cbt_sessions().unwrap().len(), 1);
    assert_eq!(journal.cbt_action_plans().unwrap().len(), 1);
    assert_eq!(journal.cbt_practices().unwrap().len(), 2);
    journal
        .save_guided_exercise(
            GuidedExercise::new("2026-12-03", "act.defusion.v1", None).unwrap(),
            NOW + 1,
        )
        .unwrap();
    let mut restored = Journal::open(&directory.path().join("restored.sqlite")).unwrap();
    restored.restore_from(&backup, PASSPHRASE).unwrap();
    assert_eq!(
        schema_version(&directory.path().join("restored.sqlite")).unwrap(),
        Some(14)
    );
    let after_restore = rows(&directory.path().join("restored.sqlite"));
    for (table, values) in &original {
        assert_eq!(
            after_restore.get(table),
            Some(values),
            "restored legacy table {table}"
        );
    }
    assert!(restored.guided_exercises().unwrap().is_empty());
    assert_eq!(after_restore["cbt_practice_creation_ids"], *migrated_ids);
    // Legacy path creation IDs are reserved by migration/restoration before later deletion.
    let old = restored.cbt_practices().unwrap().remove(0);
    let row = original["cbt_practice_paths"]
        .iter()
        .find(|row| row[0] == Value::Text(old.id.clone()))
        .unwrap();
    let operation = match &row[1] {
        Value::Text(value) => value.clone(),
        _ => panic!("fixture operation ID"),
    };
    restored
        .trash_cbt_practice(&old.id, old.revision, NOW + 2)
        .unwrap();
    restored.permanently_delete_cbt_practice(&old.id).unwrap();
    assert!(matches!(
        restored.create_cbt_practice(
            journal_core::CbtPracticeStart {
                operation_id: operation,
                target: "A delayed changed legacy request.".into(),
                date: "2026-12-03".into(),
                exercise: journal_core::CbtExercise::ActDefusion,
                analysis: None
            },
            NOW + 3
        ),
        Err(Error::NotFound)
    ));
}
