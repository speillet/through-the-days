#![allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
use journal_core::{Entry, Journal, Keyword, SemanticFieldSelection, SemanticSelection, Slot};
use serde_json::json;
fn writing(text: &str) -> Entry {
    let mut e = Entry::draft("2026-12-11", Slot::Morning);
    e.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]});
    e
}
#[test]
fn semantic_preview_uses_only_chosen_current_permitted_fields_and_exact_original_offsets() {
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let keyword = Keyword::new("work");
    let library = j.save_keyword(keyword, 0).unwrap();
    let keyword = &library.keywords[0];
    let e = j
        .save(writing(
            "🌿 I kept replaying the meeting.\nSynthetic context.",
        ))
        .unwrap();
    let selection = SemanticSelection {
        keyword_id: keyword.id.clone(),
        keyword_revision: keyword.revision,
        from: e.date.clone(),
        to: e.date.clone(),
        fields: vec![SemanticFieldSelection {
            entry_id: e.id.clone(),
            revision: e.revision,
            field: "writing".into(),
        }],
    };
    let manifest = j.semantic_sources(&selection).unwrap();
    assert_eq!(manifest.sources.len(), 1);
    assert!(!manifest.passages.is_empty());
    let original = journal_core::document_text(&e.document);
    let utf16: Vec<_> = original.encode_utf16().collect();
    for passage in &manifest.passages {
        assert_eq!(
            String::from_utf16(&utf16[passage.start_offset..passage.end_offset]).unwrap(),
            passage.quote
        );
    }
    assert!(j.semantic_manifest_is_current(&manifest).unwrap());
    let mut e = e;
    e.include_in_insights = false;
    j.save(e).unwrap();
    assert!(!j.semantic_manifest_is_current(&manifest).unwrap());
    assert!(j.semantic_sources(&selection).is_err());
}

fn fixture(text: &str) -> (tempfile::TempDir, Journal, SemanticSelection) {
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let library = j.save_keyword(Keyword::new("work"), 0).unwrap();
    let k = &library.keywords[0];
    let e = j.save(writing(text)).unwrap();
    let selection = SemanticSelection {
        keyword_id: k.id.clone(),
        keyword_revision: k.revision,
        from: e.date.clone(),
        to: e.date.clone(),
        fields: vec![SemanticFieldSelection {
            entry_id: e.id,
            revision: e.revision,
            field: "writing".into(),
        }],
    };
    (folder, j, selection)
}
#[test]
fn oversized_duplicate_hidden_and_stale_selections_never_produce_a_send_manifest() {
    let (_folder, j, selection) = fixture("Synthetic work context.");
    let original = j.semantic_sources(&selection).unwrap();
    let mut duplicate = selection.clone();
    duplicate.fields.push(duplicate.fields[0].clone());
    assert!(j.semantic_sources(&duplicate).is_err());
    let mut stale = selection.clone();
    stale.fields[0].revision += 1;
    assert!(j.semantic_sources(&stale).is_err());
    let library = j.keyword_library().unwrap();
    let mut keyword = library.keywords[0].clone();
    keyword.hidden = true;
    j.save_keyword(keyword, library.revision).unwrap();
    assert!(j.semantic_sources(&selection).is_err());
    assert!(!j.semantic_manifest_is_current(&original).unwrap());
    let (_folder, j, selection) = fixture(&"x".repeat(8001));
    assert!(j.semantic_sources(&selection).is_err());
    let (_folder, j, selection) = fixture(&"x".repeat(8000));
    assert!(j.semantic_sources(&selection).is_ok());
    let mut too_many = selection.clone();
    too_many.fields = vec![too_many.fields[0].clone(); 13];
    assert!(j.semantic_sources(&too_many).is_err());
}
#[test]
fn response_validation_rejects_fabricated_repeated_or_unbounded_evidence_and_never_promotes_negation_to_an_event()
 {
    use journal_core::{SemanticModelReply, SemanticRelation, SemanticReview};
    let (_folder, j, selection) = fixture("I ruminated less. Synthetic chosen context.");
    let manifest = j.semantic_sources(&selection).unwrap();
    let reply:SemanticModelReply=serde_json::from_value(json!({"mode":"topics","matches":[{"passageId":"passage-1","relation":"qualified","confidence":"supported"}]})).unwrap();
    reply.validate(&manifest).unwrap();
    assert_eq!(reply.matches[0].relation, SemanticRelation::Qualified);
    let mut forged = reply.clone();
    forged.matches[0].passage_id = "invented".into();
    assert!(forged.validate(&manifest).is_err());
    let mut duplicate = reply.clone();
    duplicate.matches.push(duplicate.matches[0].clone());
    assert!(duplicate.validate(&manifest).is_err());
    assert!(
        serde_json::from_value::<SemanticModelReply>(
            json!({"mode":"topics","matches":[],"diagnosis":"invented"})
        )
        .is_err()
    );
    let review = SemanticReview::Accepted;
    assert_eq!(serde_json::to_value(review).unwrap(), "accepted");
    assert!(j.goals().unwrap().is_empty());
    assert_eq!(j.list().unwrap().len(), 1);
}
#[test]
fn candidate_fields_follow_shared_permissions_and_source_budget_dates() {
    let (_folder, j, mut selection) = fixture("Synthetic work context.");
    let mut entry = j.get(&selection.fields[0].entry_id).unwrap();
    entry.wins.push(journal_core::Win {
        id: uuid::Uuid::new_v4().to_string(),
        text: "Synthetic private win".into(),
        origin: "manual".into(),
        include_in_insights: false,
    });
    let entry = j.save(entry).unwrap();
    selection.fields[0].revision = entry.revision;
    assert!(
        j.semantic_source_choices(&selection.from, &selection.to)
            .unwrap()
            .iter()
            .all(|c| !c.selection.field.starts_with("win:"))
    );
    selection.from = "2026-12-01".into();
    for day in 1..=7 {
        let mut e = writing("Synthetic dated context.");
        e.date = format!("2026-12-{day:02}");
        let e = j.save(e).unwrap();
        selection.fields.push(SemanticFieldSelection {
            entry_id: e.id,
            revision: e.revision,
            field: "writing".into(),
        });
    }
    assert!(j.semantic_sources(&selection).is_err());
    selection.fields.pop();
    let manifest = j.semantic_sources(&selection).unwrap();
    assert_eq!(manifest.recorded_dates, 7);
}

fn method(version: &str) -> journal_core::SemanticMethod {
    journal_core::SemanticMethod {
        model: "synthetic-small-model".into(),
        prompt_version: version.into(),
        schema_version: "semantic-test-1".into(),
    }
}
fn reply() -> journal_core::SemanticModelReply {
    serde_json::from_value(json!({"mode":"topics","matches":[{"passageId":"passage-1","relation":"qualified","confidence":"supported"}]})).unwrap()
}
#[test]
fn saved_runs_preserve_versioned_review_metadata_and_retry_ids_without_copying_source_text() {
    use journal_core::{Error, SemanticReview};
    let (folder, j, selection) =
        fixture("A uniquely synthetic original passage about a fictional meeting.");
    let manifest = j.semantic_sources(&selection).unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let first = j
        .save_semantic_run(&id, &manifest, method("prompt-1"), reply(), 100)
        .unwrap();
    assert!(first.current);
    assert_eq!(first.counts.unwrap().proposed_passages, 1);
    let reviewed = j
        .review_semantic_match(&id, 1, "passage-1", SemanticReview::Accepted)
        .unwrap();
    assert_eq!(reviewed.counts.unwrap().accepted_associations, 1);
    assert_eq!(
        j.review_semantic_match(&id, 1, "passage-1", SemanticReview::Rejected)
            .unwrap_err(),
        Error::Conflict
    );
    assert_eq!(
        j.save_semantic_run(&id, &manifest, method("prompt-1"), reply(), 200)
            .unwrap()
            .run
            .revision,
        2
    );
    assert_eq!(
        j.save_semantic_run(&id, &manifest, method("prompt-2"), reply(), 200)
            .unwrap_err(),
        Error::Conflict
    );
    let second = j
        .save_semantic_run(
            &uuid::Uuid::new_v4().to_string(),
            &manifest,
            method("prompt-2"),
            reply(),
            200,
        )
        .unwrap();
    assert_ne!(second.run.id, id);
    assert_eq!(j.semantic_runs(&selection.keyword_id).unwrap().len(), 2);
    let sql = rusqlite::Connection::open(folder.path().join("journal.sqlite")).unwrap();
    let retained: String = sql
        .query_row(
            "SELECT payload FROM semantic_runs WHERE id=?1",
            [&id],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!retained.contains("uniquely synthetic"));
    assert!(!retained.contains("quote"));
    j.delete_semantic_run(&id, 2).unwrap();
    assert_eq!(
        j.save_semantic_run(&id, &manifest, method("prompt-1"), reply(), 200)
            .unwrap_err(),
        Error::NotFound
    );
    assert!(j.holds_semantic_records().unwrap());
}
#[test]
fn changed_excluded_hidden_and_deleted_sources_suppress_every_published_passage_and_metric() {
    let (_folder, j, selection) = fixture("A fictional meeting went better today.");
    let manifest = j.semantic_sources(&selection).unwrap();
    j.save_semantic_run(
        &uuid::Uuid::new_v4().to_string(),
        &manifest,
        method("p1"),
        reply(),
        100,
    )
    .unwrap();
    let mut entry = j.get(&selection.fields[0].entry_id).unwrap();
    entry.include_in_insights = false;
    j.save(entry).unwrap();
    let stale = j.semantic_runs(&selection.keyword_id).unwrap().remove(0);
    assert!(!stale.current);
    assert!(stale.counts.is_none() && stale.sources.is_empty() && stale.passages.is_empty());
    assert!(
        j.save_semantic_run(
            &uuid::Uuid::new_v4().to_string(),
            &manifest,
            method("p1"),
            reply(),
            100
        )
        .is_err()
    );
    let mut library = j.keyword_library().unwrap();
    let mut keyword = library.keywords.remove(0);
    keyword.hidden = true;
    j.save_keyword(keyword, library.revision).unwrap();
    assert!(!j.semantic_runs(&selection.keyword_id).unwrap()[0].current);
    let library = j.keyword_library().unwrap();
    j.delete_keyword(&selection.keyword_id, library.revision)
        .unwrap();
    assert!(j.semantic_runs(&selection.keyword_id).unwrap().is_empty());
    assert!(j.holds_semantic_records().unwrap());
    assert_eq!(j.list().unwrap().len(), 1);
    assert!(j.goals().unwrap().is_empty());
}
#[test]
fn semantic_metadata_recovers_canonically_and_journal_writing_never_reads_it() {
    let (folder, j, selection) = fixture("A synthetic meeting was less difficult.");
    let manifest = j.semantic_sources(&selection).unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    j.save_semantic_run(&id, &manifest, method("p1"), reply(), 100)
        .unwrap();
    let backups = folder.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let backup = j
        .backup_to(&backups, "synthetic recovery passphrase", 200)
        .unwrap();
    let restored_path = folder.path().join("restored.sqlite");
    let mut restored = Journal::open(&restored_path).unwrap();
    restored
        .restore_from(&backup.path, "synthetic recovery passphrase")
        .unwrap();
    assert_eq!(
        restored.semantic_runs(&selection.keyword_id).unwrap(),
        j.semantic_runs(&selection.keyword_id).unwrap()
    );
    let sql = rusqlite::Connection::open(folder.path().join("journal.sqlite")).unwrap();
    sql.execute("UPDATE semantic_runs SET payload='{}'", [])
        .unwrap();
    let mut entry = j.get(&selection.fields[0].entry_id).unwrap();
    entry.title = "Independent writing".into();
    j.save(entry).unwrap();
    assert!(j.semantic_runs(&selection.keyword_id).is_err());
    let before = restored.list().unwrap();
    assert_eq!(
        j.backup_to(&backups, "synthetic recovery passphrase", 300)
            .unwrap_err(),
        journal_core::Error::BackupValidation
    );
    assert_eq!(restored.list().unwrap(), before);
}
#[test]
fn frozen_schema_ten_requires_protected_upgrade_and_keeps_its_original_recovery_copy() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("previous.sqlite");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute_batch(include_str!("../../common/schema-v10.sql"))
        .unwrap();
    drop(connection);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        Journal::open(&path).err(),
        Some(journal_core::Error::MigrationRequired)
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let backups = folder.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let _journal =
        Journal::migrate_with_backup(&path, &backups, "synthetic recovery passphrase", 100)
            .unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(11));
    assert_eq!(
        std::fs::read_dir(backups)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.path().extension().is_some_and(|s| s == "age"))
            .count(),
        1
    );
}

#[test]
fn permanently_deleted_original_sources_never_reappear_in_retained_semantic_views() {
    let (_folder, j, selection) = fixture("A uniquely synthetic original meeting reference.");
    let manifest = j.semantic_sources(&selection).unwrap();
    j.save_semantic_run(
        &uuid::Uuid::new_v4().to_string(),
        &manifest,
        method("p1"),
        reply(),
        100,
    )
    .unwrap();
    let id = &selection.fields[0].entry_id;
    j.trash(id, selection.fields[0].revision, 200).unwrap();
    let trashed = j.semantic_runs(&selection.keyword_id).unwrap().remove(0);
    assert!(!trashed.current && trashed.counts.is_none() && trashed.passages.is_empty());
    j.permanently_delete(id).unwrap();
    let deleted = j.semantic_runs(&selection.keyword_id).unwrap().remove(0);
    assert!(
        !deleted.current
            && deleted.counts.is_none()
            && deleted.passages.is_empty()
            && deleted.sources.is_empty()
    );
    assert!(j.semantic_sources(&selection).is_err());
}
