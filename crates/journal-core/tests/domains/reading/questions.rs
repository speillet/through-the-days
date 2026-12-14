#![allow(clippy::unwrap_used, reason = "synthetic public journal fixtures")]
#[path = "../../common/mod.rs"]
mod common;
use common::document;
use journal_core::{Entry, Journal, MemoryQuery, Slot};

#[test]
fn question_context_uses_only_chosen_current_original_passages_and_never_changes_the_journal() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    // Multilingual fixture: preserve original-language input.
    let text = "🌱 Synthetic journée paisible in a fictional garden.";
    let mut entry = Entry::draft("2026-12-13", Slot::Morning);
    entry.document = document(text);
    let entry = journal.save(entry).unwrap();
    journal
        .save_weekly_notes(
            "2026-12-07",
            "Synthetic garden review notes are not another observation.",
            0,
        )
        .unwrap();
    let query = MemoryQuery {
        text: "journee".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let found = journal.looking_back(&query).unwrap();
    let manifest = journal
        .question_manifest(
            "What did I record?",
            &query,
            &[found.excerpts[0].source.clone()],
        )
        .unwrap();
    assert_eq!(manifest.passages.len(), 1);
    assert_eq!(manifest.coverage.eligible_entries, 1);
    assert_eq!(manifest.coverage.recorded_dates, 1);
    assert_eq!(manifest.passages[0].id, "passage-1");
    assert_eq!(manifest.passages[0].excerpt.quote, text);
    assert!(journal.question_manifest_is_current(&manifest).unwrap());
    assert!(
        journal
            .question_manifest("What did I record?", &query, &[])
            .is_err()
    );
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
    let mut edited = entry.clone();
    edited.include_in_insights = false;
    journal.save(edited).unwrap();
    assert!(!journal.question_manifest_is_current(&manifest).unwrap());
    assert!(
        journal
            .question_manifest(
                "What did I record?",
                &query,
                &[found.excerpts[0].source.clone()]
            )
            .is_err()
    );
}

#[test]
fn interpretation_protocol_accepts_only_original_passage_ids_and_cannot_supply_dates_or_quotes() {
    use journal_core::QuestionModelReply;
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-13", Slot::Morning);
    entry.document = document("Synthetic report: I chose a walk in the garden.");
    let entry = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let found = journal.looking_back(&query).unwrap();
    let manifest = journal
        .question_manifest(
            "What did I choose?",
            &query,
            &[found.excerpts[0].source.clone()],
        )
        .unwrap();
    let reply: QuestionModelReply = serde_json::from_value(serde_json::json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})).unwrap();
    reply.validate(&manifest).unwrap();
    let invalid: QuestionModelReply = serde_json::from_value(serde_json::json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["invented"]}]})).unwrap();
    assert!(invalid.validate(&manifest).is_err());
    assert!(serde_json::from_value::<QuestionModelReply>(serde_json::json!({"mode":"answer","interpretations":[],"quote":"Invented event","date":"2001-01-01"})).is_err());
    assert!(serde_json::from_value::<QuestionModelReply>(serde_json::json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"],"text":"Invented narrative"}]})).is_err());
    let pause: QuestionModelReply =
        serde_json::from_value(serde_json::json!({"mode":"pause","interpretations":[]})).unwrap();
    pause.validate(&manifest).unwrap();
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
}

#[test]
fn explicitly_retained_answer_keeps_no_question_or_quotes_and_reviews_survive_restart_without_endorsing_them()
 {
    use journal_core::{QuestionMethod, QuestionRetention, QuestionReview};
    let data = tempfile::tempdir().unwrap();
    let path = data.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let mut entry = Entry::draft("2026-12-13", Slot::Morning);
    let text = "Synthetic private garden report.";
    entry.document = document(text);
    let entry = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let found = journal.looking_back(&query).unwrap();
    let question = "Synthetic private question: what did I record?";
    let manifest = journal
        .question_manifest(question, &query, &[found.excerpts[0].source.clone()])
        .unwrap();
    let retention = QuestionRetention {
        method: QuestionMethod { model: "synthetic-model".into(), prompt_version: "journal-questions-1".into(), schema_version: "journal-questions-schema-1".into() },
        output: serde_json::from_value(serde_json::json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})).unwrap(),
        reviews: vec![QuestionReview::Unreviewed],
    };
    let id = uuid::Uuid::new_v4().to_string();
    let saved = journal
        .save_question_answer(
            &id,
            "My chosen answer title",
            &manifest,
            retention.clone(),
            common::NOW,
        )
        .unwrap();
    let encoded = serde_json::to_string(&saved.answer).unwrap();
    assert!(!encoded.contains(question));
    assert!(!encoded.contains(text));
    let rejected = journal
        .review_question_interpretation(&id, saved.answer.revision, 0, QuestionReview::Rejected)
        .unwrap();
    assert_eq!(
        rejected.answer.interpretations[0].review,
        QuestionReview::Rejected
    );
    assert_eq!(
        journal
            .save_question_answer(
                &id,
                "My chosen answer title",
                &manifest,
                retention.clone(),
                common::NOW
            )
            .unwrap()
            .answer
            .revision,
        rejected.answer.revision
    );
    drop(journal);
    let journal = Journal::open(&path).unwrap();
    let restored = journal.question_answers().unwrap().remove(0);
    assert!(restored.current);
    assert_eq!(restored.passages[0].excerpt.quote, text);
    assert_eq!(
        restored.answer.interpretations[0].review,
        QuestionReview::Rejected
    );
    journal
        .delete_question_answer(&id, restored.answer.revision)
        .unwrap();
    assert!(journal.question_answers().unwrap().is_empty());
    assert!(
        journal
            .save_question_answer(
                &id,
                "My chosen answer title",
                &manifest,
                retention,
                common::NOW
            )
            .is_err()
    );
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
}

fn retained_fixture() -> (
    tempfile::TempDir,
    Journal,
    Entry,
    journal_core::QuestionManifest,
    journal_core::QuestionRetention,
) {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-13", Slot::Morning);
    entry.document = document("Synthetic private garden report.");
    let entry = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "garden".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let found = journal.looking_back(&query).unwrap();
    let manifest = journal
        .question_manifest(
            "Synthetic private question?",
            &query,
            &[found.excerpts[0].source.clone()],
        )
        .unwrap();
    let retention=journal_core::QuestionRetention{
        method:journal_core::QuestionMethod{model:"synthetic-model".into(),prompt_version:"journal-questions-1".into(),schema_version:"journal-questions-schema-1".into()},
        output:serde_json::from_value(serde_json::json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})).unwrap(),
        reviews:vec![journal_core::QuestionReview::Unreviewed],
    };
    (data, journal, entry, manifest, retention)
}

#[test]
fn any_scope_revision_or_addition_invalidates_saved_evidence_without_rewriting_original_records() {
    let (_data, journal, entry, manifest, retention) = retained_fixture();
    let id = uuid::Uuid::new_v4().to_string();
    journal
        .save_question_answer(&id, "A chosen answer", &manifest, retention, common::NOW)
        .unwrap();
    let extra = journal
        .save(Entry::draft("2026-12-13", Slot::Evening))
        .unwrap();
    let stale = journal.question_answers().unwrap().remove(0);
    assert!(!stale.current);
    assert!(stale.passages.is_empty());
    assert!(stale.answer.interpretations.is_empty());
    assert_eq!(stale.answer.title, "A chosen answer");
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
    assert_eq!(journal.get(&extra.id).unwrap(), extra);
    assert!(!journal.question_manifest_is_current(&manifest).unwrap());
}

#[test]
fn saved_question_choices_and_deleted_retry_identities_recover_encrypted_without_private_prompt_copies()
 {
    let (data, journal, entry, manifest, retention) = retained_fixture();
    let kept = uuid::Uuid::new_v4().to_string();
    journal
        .save_question_answer(
            &kept,
            "A retained answer",
            &manifest,
            retention.clone(),
            common::NOW,
        )
        .unwrap();
    let deleted = uuid::Uuid::new_v4().to_string();
    journal
        .save_question_answer(
            &deleted,
            "A removed answer",
            &manifest,
            retention.clone(),
            common::NOW,
        )
        .unwrap();
    journal.delete_question_answer(&deleted, 1).unwrap();
    let backup = journal
        .backup_to(data.path(), common::PASSPHRASE, common::NOW)
        .unwrap();
    let mut restored = Journal::open(&data.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, common::PASSPHRASE)
        .unwrap();
    let answer = restored.question_answers().unwrap().remove(0);
    assert!(answer.current);
    assert_eq!(answer.answer.id, kept);
    assert!(
        restored
            .save_question_answer(
                &deleted,
                "A removed answer",
                &manifest,
                retention,
                common::NOW
            )
            .is_err()
    );
    let mut excluded = restored.get(&entry.id).unwrap();
    excluded.include_in_insights = false;
    restored.save(excluded).unwrap();
    let stale = restored.question_answers().unwrap().remove(0);
    assert!(!stale.current);
    assert!(stale.passages.is_empty());
}

#[test]
fn schema_twelve_is_upgraded_only_after_a_verified_backup_and_corrupt_question_metadata_never_blocks_writing()
 {
    let (data, journal, mut entry, manifest, retention) = retained_fixture();
    journal
        .save_question_answer(
            &uuid::Uuid::new_v4().to_string(),
            "A chosen answer",
            &manifest,
            retention,
            common::NOW,
        )
        .unwrap();
    common::execute(
        &data.path().join("journal.sqlite"),
        "UPDATE question_answers SET payload=json_set(payload,'$.contextVersion','unsupported');",
    );
    entry.document = document("Synthetic newer writing remains independent.");
    assert_eq!(journal.save(entry).unwrap().revision, 2);
    assert!(journal.question_answers().is_err());
    let path = data.path().join("frozen.sqlite");
    common::execute(&path, include_str!("../../common/schema-v12.sql"));
    let before = std::fs::read(&path).unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(12));
    assert_eq!(
        Journal::open(&path).err(),
        Some(journal_core::Error::MigrationRequired)
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let migrated =
        Journal::migrate_with_backup(&path, data.path(), common::PASSPHRASE, common::NOW + 1)
            .unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(13));
    assert!(migrated.question_answers().unwrap().is_empty());
}

#[test]
fn malformed_question_backup_is_refused_without_replacing_existing_writing() {
    let (data, journal, _, manifest, retention) = retained_fixture();
    let path = data.path().join("journal.sqlite");
    journal
        .save_question_answer(
            &uuid::Uuid::new_v4().to_string(),
            "Synthetic retained answer",
            &manifest,
            retention,
            common::NOW,
        )
        .unwrap();
    drop(journal);
    common::execute(
        &path,
        "UPDATE question_answers SET payload=json_set(payload,'$.interpretations[0].interpretation.passageIds[0]','invented'); PRAGMA journal_mode=DELETE;",
    );
    let image = std::fs::read(&path).unwrap();
    let bad = data.path().join("malformed-question.age");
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
