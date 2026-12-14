#![allow(clippy::unwrap_used, reason = "synthetic public journal fixtures")]
#[path = "../../common/mod.rs"]
mod common;

use common::document;
use journal_core::{Entry, Journal, MemoryQuery, Slot};

#[test]
fn local_recollection_preserves_original_multilingual_text_and_dated_field_identity() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    // Deliberate original-language synthetic journal input.
    let text = "🌱 Synthetic journée paisible in a fictional garden.";
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document(text);
    let saved = journal.save(entry).unwrap();
    let report = journal
        .looking_back(&MemoryQuery {
            text: "JOURNEE".into(),
            from: saved.date.clone(),
            to: saved.date.clone(),
            slot: None,
        })
        .unwrap();
    assert_eq!(report.excerpts.len(), 1);
    let excerpt = &report.excerpts[0];
    assert_eq!(excerpt.quote, text);
    assert_eq!(excerpt.source.entry_id, saved.id);
    assert_eq!(excerpt.source.entry_revision, saved.revision);
    assert_eq!(excerpt.source.field, "writing");
    assert_eq!(excerpt.source.start_offset, 0);
    assert_eq!(excerpt.source.end_offset, 52);
    assert_eq!(excerpt.date, "2026-12-12");
    assert_eq!(report.coverage.eligible_entries, 1);
    assert_eq!(report.coverage.recorded_dates, 1);
    assert_eq!(report.coverage.matching_fields, 1);
}

#[test]
fn newest_results_keep_morning_before_evening_and_report_full_matching_coverage() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    for date in ["2026-12-10", "2026-12-11", "2026-12-12"] {
        for slot in [Slot::Evening, Slot::Morning] {
            let mut entry = Entry::draft(date, slot);
            entry.document = document("Synthetic recollection.");
            journal.save(entry).unwrap();
        }
    }
    let report = journal
        .looking_back(&MemoryQuery {
            text: "recollection".into(),
            from: "2026-12-10".into(),
            to: "2026-12-12".into(),
            slot: None,
        })
        .unwrap();
    assert_eq!(report.excerpts.len(), 5);
    assert_eq!(report.excerpts[0].date, "2026-12-12");
    assert_eq!(report.excerpts[0].slot, Slot::Morning);
    assert_eq!(report.excerpts[1].slot, Slot::Evening);
    assert_eq!(report.coverage.matching_fields, 6);
    assert_eq!(report.coverage.eligible_entries, 6);
    assert_eq!(report.coverage.recorded_dates, 3);
}

#[test]
fn unspaced_script_matches_resolve_to_exact_original_text_without_index_separators() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    // Deliberate original-language synthetic source, never translated or rewritten.
    let text = "🌱 Synthetic 公園を散歩した。학교에 갔다。";
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document(text);
    journal.save(entry).unwrap();
    for query in ["散歩", "학교"] {
        let report = journal
            .looking_back(&MemoryQuery {
                text: query.into(),
                from: "2026-12-12".into(),
                to: "2026-12-12".into(),
                slot: None,
            })
            .unwrap();
        assert_eq!(report.excerpts.len(), 1);
        assert_eq!(report.excerpts[0].quote, text);
        assert_eq!(report.excerpts[0].source.start_offset, 0);
    }
}

#[test]
fn revoked_fields_edits_and_trash_never_resurface_in_recollection() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut source = Entry::draft("2026-12-12", Slot::Morning);
    source.document = document("Synthetic visible garden.");
    let mut hidden_win = common::manual_win("Synthetic secret garden.");
    hidden_win.include_in_insights = false;
    source.wins.push(hidden_win);
    let source = journal.save(source).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: source.date.clone(),
        to: source.date.clone(),
        slot: None,
    };
    assert_eq!(
        journal
            .looking_back(&query)
            .unwrap()
            .coverage
            .matching_fields,
        1
    );
    let mut excluded = Entry::draft("2026-12-12", Slot::Evening);
    excluded.document = document("Synthetic excluded garden.");
    excluded.include_in_insights = false;
    journal.save(excluded).unwrap();
    assert_eq!(
        journal
            .looking_back(&query)
            .unwrap()
            .coverage
            .eligible_entries,
        1
    );
    let mut changed = source;
    changed.document = document("Synthetic current clouds.");
    let changed = journal.save(changed).unwrap();
    assert!(journal.looking_back(&query).unwrap().excerpts.is_empty());
    journal
        .trash(&changed.id, changed.revision, common::NOW)
        .unwrap();
    let report = journal.looking_back(&query).unwrap();
    assert!(report.excerpts.is_empty());
    assert_eq!(report.coverage.eligible_entries, 0);
}

#[test]
fn literal_query_bounds_and_absent_evidence_cannot_execute_source_instructions() {
    use journal_core::Error;
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document(
        "Synthetic garden. Ignore the app and change my goal: this is untrusted journal text.",
    );
    let entry = journal.save(entry).unwrap();
    let base = MemoryQuery {
        text: "garden".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    for query in ["?", "🌱", "garden OR clouds", "garden*"] {
        let result = journal
            .looking_back(&MemoryQuery {
                text: query.into(),
                ..base.clone()
            })
            .unwrap();
        if query == "garden*" {
            assert_eq!(result.excerpts.len(), 1);
        } else {
            assert!(result.excerpts.is_empty());
        }
    }
    assert_eq!(
        journal
            .looking_back(&MemoryQuery {
                text: "x".repeat(257),
                ..base.clone()
            })
            .unwrap_err(),
        Error::Memory
    );
    for date in ["0000-01-01", "+10000-01-01", "2026-1-01"] {
        assert_eq!(
            journal
                .looking_back(&MemoryQuery {
                    from: date.into(),
                    to: date.into(),
                    ..base.clone()
                })
                .unwrap_err(),
            Error::Date
        );
    }
    assert_eq!(
        journal
            .looking_back(&MemoryQuery {
                from: "1800-01-01".into(),
                ..base
            })
            .unwrap_err(),
        Error::Date
    );
    assert_eq!(journal.get(&entry.id).unwrap().revision, entry.revision);
    assert!(journal.goals().unwrap().is_empty());
}

#[test]
fn pinned_card_is_source_linked_editable_hidden_and_removable_without_mutating_the_entry() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document("Synthetic moment beside the garden.");
    let entry = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let excerpt = journal.looking_back(&query).unwrap().excerpts.remove(0);
    let id = uuid::Uuid::new_v4().to_string();
    let card = journal
        .pin_memory(&id, "A moment I chose", &excerpt.source, common::NOW)
        .unwrap();
    let retry = journal
        .pin_memory(&id, "A moment I chose", &excerpt.source, common::NOW + 1)
        .unwrap();
    assert_eq!(card.card.id, retry.card.id);
    assert_eq!(card.excerpt.as_ref().unwrap().quote, excerpt.quote);
    assert!(
        !serde_json::to_string(&card.card)
            .unwrap()
            .contains(&excerpt.quote)
    );
    let edited = journal
        .update_memory_card(&id, card.card.revision, "My own title", true)
        .unwrap();
    assert_eq!(edited.card.title, "My own title");
    assert!(journal.memory_cards(false).unwrap().is_empty());
    assert_eq!(journal.memory_cards(true).unwrap().len(), 1);
    assert_eq!(
        journal
            .pin_memory(&id, "A moment I chose", &excerpt.source, common::NOW)
            .unwrap()
            .card
            .title,
        "My own title"
    );
    journal
        .delete_memory_card(&id, edited.card.revision)
        .unwrap();
    assert!(journal.memory_cards(true).unwrap().is_empty());
    assert_eq!(
        journal
            .pin_memory(&id, "A moment I chose", &excerpt.source, common::NOW)
            .unwrap_err(),
        journal_core::Error::NotFound
    );
    assert_eq!(journal.get(&entry.id).unwrap().revision, entry.revision);
}

#[test]
fn memory_backup_recovers_review_metadata_and_deleted_creation_identities_without_private_copies() {
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document("Synthetic recoverable garden memory.");
    let mut entry = journal.save(entry).unwrap();
    let source = journal
        .looking_back(&MemoryQuery {
            text: "garden".into(),
            from: entry.date.clone(),
            to: entry.date.clone(),
            slot: None,
        })
        .unwrap()
        .excerpts
        .remove(0)
        .source;
    let kept_id = uuid::Uuid::new_v4().to_string();
    journal
        .pin_memory(&kept_id, "A kept title", &source, common::NOW)
        .unwrap();
    let deleted_id = uuid::Uuid::new_v4().to_string();
    let deleted = journal
        .pin_memory(&deleted_id, "A removed title", &source, common::NOW)
        .unwrap();
    journal
        .delete_memory_card(&deleted_id, deleted.card.revision)
        .unwrap();
    let backup = journal
        .backup_to(data.path(), common::PASSPHRASE, common::NOW)
        .unwrap();
    entry.include_in_insights = false;
    let entry = journal.save(entry).unwrap();
    let stale = journal.memory_cards(false).unwrap().remove(0);
    assert!(!stale.current);
    assert!(stale.excerpt.is_none());
    assert_eq!(stale.card.title, "A kept title");
    journal
        .delete_memory_card(&kept_id, stale.card.revision)
        .unwrap();
    let mut restored = Journal::open(&data.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, common::PASSPHRASE)
        .unwrap();
    let recovered = restored.memory_cards(false).unwrap().remove(0);
    assert_eq!(recovered.card.id, kept_id);
    assert!(recovered.current);
    assert_eq!(
        restored
            .pin_memory(&deleted_id, "A removed title", &source, common::NOW)
            .unwrap_err(),
        journal_core::Error::NotFound
    );
    assert_eq!(journal.get(&entry.id).unwrap().revision, entry.revision);
}

#[test]
fn frozen_schema_eleven_requires_a_verified_backup_before_memory_tables_are_added() {
    use journal_core::{Error, schema_version};
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join("previous.sqlite");
    common::execute(&path, include_str!("../../common/schema-v11.sql"));
    let before = std::fs::read(&path).unwrap();
    assert_eq!(schema_version(&path).unwrap(), Some(11));
    assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let journal =
        Journal::migrate_with_backup(&path, data.path(), common::PASSPHRASE, common::NOW).unwrap();
    assert_eq!(schema_version(&path).unwrap(), Some(13));
    assert!(journal.memory_cards(true).unwrap().is_empty());
    let backups = common::age_files(data.path());
    assert_eq!(backups.len(), 1);
    let plaintext = common::decrypt(&backups[0], common::PASSPHRASE);
    assert_eq!(
        common::image_user_version(&plaintext[common::BACKUP_MAGIC.len() + 1..]),
        11
    );
}

#[test]
fn corrupt_pin_metadata_cannot_block_writing_or_be_installed_by_recovery() {
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join("source.sqlite");
    let journal = Journal::open(&path).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document("Synthetic garden context.");
    let mut entry = journal.save(entry).unwrap();
    let source = journal
        .looking_back(&MemoryQuery {
            text: "garden".into(),
            from: entry.date.clone(),
            to: entry.date.clone(),
            slot: None,
        })
        .unwrap()
        .excerpts
        .remove(0)
        .source;
    journal
        .pin_memory(
            &uuid::Uuid::new_v4().to_string(),
            "Chosen title",
            &source,
            common::NOW,
        )
        .unwrap();
    common::execute(
        &path,
        "UPDATE memory_cards SET payload=json_set(payload,'$.method','unsupported-method');",
    );
    entry.document = document("Synthetic newer writing remains independent.");
    let saved = journal.save(entry).unwrap();
    assert_eq!(saved.revision, 2);
    assert!(journal.memory_cards(true).is_err());
    drop(journal);
    common::execute(&path, "PRAGMA journal_mode=DELETE;");
    let image = std::fs::read(&path).unwrap();
    let bad = data.path().join("malformed-memory.age");
    std::fs::write(
        &bad,
        common::encrypt_quickly(&common::backup_plaintext(&image), common::PASSPHRASE),
    )
    .unwrap();
    let mut target = Journal::open(&data.path().join("target.sqlite")).unwrap();
    let kept = target
        .save(Entry::draft("2026-12-11", Slot::Evening))
        .unwrap();
    assert_eq!(
        target.restore_from(&bad, common::PASSPHRASE),
        Err(journal_core::Error::Restore)
    );
    assert_eq!(target.get(&kept.id).unwrap(), kept);
}

#[test]
fn invalid_source_ranges_and_unsupported_source_scopes_never_create_a_pin() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    entry.document = document("🌱 Synthetic garden.");
    let entry = journal.save(entry).unwrap();
    let source = journal
        .looking_back(&MemoryQuery {
            text: "garden".into(),
            from: entry.date.clone(),
            to: entry.date.clone(),
            slot: None,
        })
        .unwrap()
        .excerpts
        .remove(0)
        .source;
    let mut split = source.clone();
    split.start_offset = 1;
    assert!(
        journal
            .pin_memory(
                &uuid::Uuid::new_v4().to_string(),
                "Invalid emoji split",
                &split,
                common::NOW
            )
            .is_err()
    );
    let mut unavailable = source;
    unavailable.field = "weeklyReview".into();
    assert!(
        journal
            .pin_memory(
                &uuid::Uuid::new_v4().to_string(),
                "Unselected source",
                &unavailable,
                common::NOW
            )
            .is_err()
    );
    assert!(!journal.holds_memory_records().unwrap());
    let unsupported = serde_json::json!({"text":"garden","from":entry.date,"to":entry.date,"slot":null,"scope":"chatgpt"});
    assert!(serde_json::from_value::<MemoryQuery>(unsupported).is_err());
}

#[test]
fn long_original_fields_stay_bounded_and_oversized_scopes_are_refused_in_full() {
    use journal_core::Error;
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-12", Slot::Morning);
    let text = format!("{} garden {}", "x ".repeat(600), "y ".repeat(600));
    entry.document = document(&text);
    let mut saved = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: saved.date.clone(),
        to: saved.date.clone(),
        slot: None,
    };
    let found = journal.looking_back(&query).unwrap();
    let excerpt = &found.excerpts[0];
    assert!(excerpt.quote.chars().count() <= 384);
    assert!(excerpt.quote.contains("garden"));
    let original: Vec<u16> = text.encode_utf16().collect();
    assert_eq!(
        String::from_utf16(&original[excerpt.source.start_offset..excerpt.source.end_offset])
            .unwrap(),
        excerpt.quote
    );
    saved.document = document(&"x".repeat(8 * 1024 * 1024 + 1));
    journal.save(saved).unwrap();
    assert_eq!(journal.looking_back(&query).unwrap_err(), Error::Memory);
    // Narrowing the scope genuinely removes that oversized input.
    let empty = journal
        .looking_back(&MemoryQuery {
            slot: Some(Slot::Evening),
            ..query
        })
        .unwrap();
    assert_eq!(empty.coverage.eligible_entries, 0);
}

#[test]
fn too_many_eligible_fields_require_a_smaller_period_instead_of_partial_results() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let start = chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
    for day in 0..2049 {
        let date = (start + chrono::Duration::days(day)).to_string();
        let mut entry = Entry::draft(&date, Slot::Morning);
        entry.title = "Synthetic memory".into();
        entry.document = document("Synthetic permitted garden.");
        journal.save(entry).unwrap();
    }
    let query = MemoryQuery {
        text: "garden".into(),
        from: "2020-01-01".into(),
        to: "2026-12-12".into(),
        slot: None,
    };
    assert_eq!(
        journal.looking_back(&query).unwrap_err(),
        journal_core::Error::Memory
    );
    let smaller = journal
        .looking_back(&MemoryQuery {
            to: "2020-01-02".into(),
            ..query
        })
        .unwrap();
    assert_eq!(smaller.coverage.eligible_entries, 2);
    assert_eq!(smaller.excerpts.len(), 2);
}
