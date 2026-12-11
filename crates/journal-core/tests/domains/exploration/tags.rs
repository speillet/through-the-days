#![allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
use journal_core::{Entry, Journal, SearchRequest, Slot, Tag, TagChange, TagTarget};

#[test]
fn entry_and_date_tags_survive_rename_and_merge_with_source_identity() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let morning = journal
        .save(Entry::draft("2026-12-10", Slot::Morning))
        .unwrap();
    let evening = journal
        .save(Entry::draft("2026-12-10", Slot::Evening))
        .unwrap();
    let next = journal
        .save(Entry::draft("2026-12-11", Slot::Morning))
        .unwrap();
    let mut work = Tag::new("Work");
    let other = Tag::new("Project");
    let mut library = journal
        .change_tags(TagChange::Save { tag: work.clone() }, 0)
        .unwrap();
    library = journal
        .change_tags(TagChange::Save { tag: other.clone() }, library.revision)
        .unwrap();
    library = journal
        .change_tags(
            TagChange::Assign {
                tag_id: work.id.clone(),
                target: TagTarget::Entry {
                    id: morning.id.clone(),
                },
                assigned: true,
            },
            library.revision,
        )
        .unwrap();
    library = journal
        .change_tags(
            TagChange::Assign {
                tag_id: other.id.clone(),
                target: TagTarget::Date {
                    date: next.date.clone(),
                },
                assigned: true,
            },
            library.revision,
        )
        .unwrap();
    work.name = "Meaningful work".into();
    library = journal
        .change_tags(TagChange::Save { tag: work.clone() }, library.revision)
        .unwrap();
    assert!(library.tags[0].aliases.contains(&"Work".into()));
    library = journal
        .change_tags(
            TagChange::Merge {
                from_id: other.id.clone(),
                into_id: work.id.clone(),
            },
            library.revision,
        )
        .unwrap();
    let matches = journal
        .search(&SearchRequest {
            tag_id: Some(work.id.clone()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        matches.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        vec![next.id.as_str(), morning.id.as_str()]
    );
    assert!(!matches.iter().any(|e| e.id == evening.id));
    assert_eq!(library.annotations[1].tag_id, other.id);
    assert_eq!(journal.tags().unwrap(), library);
}

#[test]
fn tag_edits_are_atomic_and_optimistic_and_never_change_entry_revisions() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let entry = journal
        .save(Entry::draft("2026-12-10", Slot::Morning))
        .unwrap();
    let work = Tag::new("Work");
    let library = journal
        .change_tags(TagChange::Save { tag: work.clone() }, 0)
        .unwrap();
    assert_eq!(
        journal.change_tags(
            TagChange::Save {
                tag: Tag::new("Other")
            },
            0
        ),
        Err(journal_core::Error::Conflict)
    );
    assert_eq!(
        journal.change_tags(
            TagChange::Save {
                tag: Tag::new("work")
            },
            1
        ),
        Err(journal_core::Error::Document)
    );
    let invalid = TagChange::Assign {
        tag_id: work.id.clone(),
        target: TagTarget::Entry {
            id: uuid::Uuid::new_v4().to_string(),
        },
        assigned: true,
    };
    assert_eq!(
        journal.change_tags(invalid, 1),
        Err(journal_core::Error::NotFound)
    );
    assert_eq!(journal.tags().unwrap(), library);
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
    drop(journal);
    assert_eq!(Journal::open(&path).unwrap().tags().unwrap(), library);
}

#[test]
fn annotations_follow_entry_identity_and_trash_without_leaking_deleted_sources() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut entry = journal
        .save(Entry::draft("2026-12-10", Slot::Morning))
        .unwrap();
    let tag = Tag::new("Reading");
    let mut library = journal
        .change_tags(TagChange::Save { tag: tag.clone() }, 0)
        .unwrap();
    for target in [
        TagTarget::Entry {
            id: entry.id.clone(),
        },
        TagTarget::Date {
            date: "2026-12-10".into(),
        },
    ] {
        library = journal
            .change_tags(
                TagChange::Assign {
                    tag_id: tag.id.clone(),
                    target,
                    assigned: true,
                },
                library.revision,
            )
            .unwrap();
    }
    let request = SearchRequest {
        tag_id: Some(tag.id.clone()),
        ..Default::default()
    };
    entry.date = "2026-12-11".into();
    entry = journal.save(entry).unwrap();
    assert_eq!(journal.search(&request).unwrap()[0].date, "2026-12-11");
    journal.trash(&entry.id, entry.revision, 100).unwrap();
    assert!(journal.search(&request).unwrap().is_empty());
    journal.restore(&entry.id, 100).unwrap();
    let entry = journal.get(&entry.id).unwrap();
    assert_eq!(journal.search(&request).unwrap().len(), 1);
    journal.trash(&entry.id, entry.revision, 101).unwrap();
    journal.permanently_delete(&entry.id).unwrap();
    assert_eq!(journal.tags().unwrap().annotations.len(), 1);
    assert_eq!(
        journal.tags().unwrap().annotations[0].target,
        TagTarget::Date {
            date: "2026-12-10".into()
        }
    );
    assert!(
        journal
            .search(&SearchRequest {
                tag_id: Some("missing".into()),
                ..Default::default()
            })
            .unwrap()
            .is_empty()
    );
}

#[test]
fn protected_schema_7_upgrade_and_encrypted_restore_preserve_tag_only_records() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(include_str!("../../common/schema-v7.sql"))
        .unwrap();
    assert!(matches!(
        Journal::open(&path),
        Err(journal_core::Error::MigrationRequired)
    ));
    let backups = folder.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let phrase = "synthetic portable backup passphrase";
    let journal = Journal::migrate_with_backup(&path, &backups, phrase, 1000).unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(10));
    assert!(journal.tags().unwrap().tags.is_empty());
    let tag = Tag::new("Fictional project");
    let mut library = journal
        .change_tags(TagChange::Save { tag: tag.clone() }, 0)
        .unwrap();
    library = journal
        .change_tags(
            TagChange::Assign {
                tag_id: tag.id,
                target: TagTarget::Date {
                    date: "2026-12-10".into(),
                },
                assigned: true,
            },
            library.revision,
        )
        .unwrap();
    assert!(journal.holds_tag_records().unwrap());
    let backup = journal.backup_to(&backups, phrase, 1001).unwrap();
    let mut restored = Journal::open(&folder.path().join("restored.sqlite")).unwrap();
    restored.restore_from(&backup.path, phrase).unwrap();
    assert_eq!(restored.tags().unwrap(), library);
}

#[test]
fn creation_with_annotation_is_atomic_and_aliases_favourites_and_types_round_trip() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut tag = Tag::new("Synthetic reading 📖");
    tag.kind = Some(journal_core::TagKind::Activity);
    tag.favourite = true;
    tag.aliases = vec!["Lecture".into()];
    let invalid = TagChange::CreateAndAssign {
        tag: tag.clone(),
        target: TagTarget::Date {
            date: "2026-02-30".into(),
        },
    };
    assert_eq!(
        journal.change_tags(invalid, 0),
        Err(journal_core::Error::Date)
    );
    assert_eq!(journal.tags().unwrap().revision, 0);
    assert!(journal.tags().unwrap().tags.is_empty());
    let library = journal
        .change_tags(
            TagChange::CreateAndAssign {
                tag: tag.clone(),
                target: TagTarget::Date {
                    date: "2026-12-10".into(),
                },
            },
            0,
        )
        .unwrap();
    assert_eq!(library.tags[0], tag);
    assert_eq!(library.annotations.len(), 1);
    assert_eq!(library.revision, 1);
}

#[test]
fn invalid_redirects_and_missing_sources_cannot_enter_a_verified_backup() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let tag = Tag::new("Synthetic context");
    let library = journal
        .change_tags(
            TagChange::CreateAndAssign {
                tag: tag.clone(),
                target: TagTarget::Date {
                    date: "2026-12-10".into(),
                },
            },
            0,
        )
        .unwrap();
    let phrase = "synthetic portable backup passphrase";
    journal.backup_to(folder.path(), phrase, 1000).unwrap();
    let original = serde_json::to_value(&library).unwrap();
    let mut cycle = original.clone();
    cycle["tags"][0]["mergedInto"] = serde_json::json!(tag.id);
    let mut dangling = original;
    dangling["annotations"][0]["target"] =
        serde_json::json!({"kind":"entry", "id":uuid::Uuid::new_v4().to_string()});
    for (index, invalid) in [cycle, dangling].iter().enumerate() {
        // A crafted external image, not an application mutation, violates the restore contract.
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute(
                "UPDATE tag_library SET payload=?1 WHERE id=1",
                [invalid.to_string()],
            )
            .unwrap();
        assert!(matches!(
            journal.backup_to(folder.path(), phrase, 1001 + index as i64),
            Err(journal_core::Error::BackupValidation)
        ));
    }
}
