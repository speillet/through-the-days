#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "assertions over synthetic temporary journals"
)]
use journal_core::{CbtSession, CbtStatus, Entry, Journal, Slot};

#[path = "../../common/mod.rs"]
mod common;

const NOW: i64 = 1_795_603_200;

#[test]
fn plans_history_and_trash_survive_encrypted_restore_and_expire_together() {
    use journal_core::{CbtActionPlan, CbtPlanKind};
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("backups");
    std::fs::create_dir(&folder).unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut plan = CbtActionPlan::new("2026-11-25", CbtPlanKind::Activation, None);
    plan.step = "A fictional small action.".into();
    let first = journal.save_cbt_action_plan(plan, NOW).unwrap();
    assert!(journal.holds_cbt_records().unwrap());
    let mut plan = first.clone();
    plan.step = "A corrected, smaller fictional action.".into();
    let plan = journal.save_cbt_action_plan(plan, NOW + 1).unwrap();
    journal
        .trash_cbt_action_plan(&plan.id, plan.revision, NOW + 2)
        .unwrap();
    assert!(journal.cbt_action_plans().unwrap().is_empty());
    let backup = journal
        .backup_to(&folder, "synthetic backup passphrase", NOW + 3)
        .unwrap();
    let mut restored = Journal::open(&directory.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, "synthetic backup passphrase")
        .unwrap();
    assert_eq!(restored.cbt_plan_trash().unwrap()[0].plan, plan);
    assert_eq!(
        restored.cbt_action_plan_history(&plan.id).unwrap(),
        vec![first, plan.clone()]
    );
    let active = restored.restore_cbt_action_plan(&plan.id, NOW + 4).unwrap();
    assert_eq!(active.step, plan.step);
    restored
        .trash_cbt_action_plan(&active.id, active.revision, NOW + 5)
        .unwrap();
    restored.purge_expired(NOW + 5 + 30 * 86_400).unwrap();
    assert!(restored.cbt_plan_trash().unwrap().is_empty());
    assert_eq!(
        restored.cbt_action_plan_history(&plan.id),
        Err(journal_core::Error::NotFound)
    );
}

#[test]
fn a_review_reminder_is_opt_in_once_and_skip_does_not_invent_an_outcome() {
    use journal_core::{CbtActionPlan, CbtPlanKind};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let mut plan = CbtActionPlan::new("2026-11-25", CbtPlanKind::ProblemSolving, None);
    plan.review_local_time = "2026-11-26T09:00".into();
    plan.review_time_zone = "Europe/Paris".into();
    let due = chrono::DateTime::parse_from_rfc3339("2026-11-26T08:00:00Z")
        .unwrap()
        .timestamp();
    let mut saved = journal.save_cbt_action_plan(plan, NOW).unwrap();
    assert_eq!(saved.review_at, Some(due));
    assert!(journal.cbt_review_reminders(due + 1).unwrap().is_empty());
    saved.reminder_enabled = true;
    let saved = journal.save_cbt_action_plan(saved, NOW + 1).unwrap();
    assert!(journal.cbt_review_reminders(due - 1).unwrap().is_empty());
    assert_eq!(
        journal.cbt_review_reminders(due).unwrap(),
        vec![saved.clone()]
    );
    let skipped = journal
        .dismiss_cbt_review_reminder(&saved.id, saved.revision, due)
        .unwrap();
    assert_eq!(skipped.outcome, None);
    assert_eq!(skipped.outcome_at, None);
    assert_eq!(skipped.reminder_consumed_at, Some(due));
    drop(journal);
    let journal = Journal::open(&path).unwrap();
    assert!(
        journal
            .cbt_review_reminders(due + 86_400)
            .unwrap()
            .is_empty()
    );
    let mut changed = skipped;
    changed.reminder_consumed_at = None;
    journal.save_cbt_action_plan(changed, due + 1).unwrap();
    assert!(
        journal
            .cbt_review_reminders(due + 86_400)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_small_action_stays_planned_until_an_explicit_review_and_keeps_its_history() {
    use journal_core::{CbtActionPlan, CbtOutcome, CbtPlanKind};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let session = journal
        .save_cbt_session(CbtSession::thought_record("2026-11-25", None), NOW)
        .unwrap();
    let mut plan = CbtActionPlan::new("2026-11-25", CbtPlanKind::Activation, Some(&session.id));
    plan.step = "Take a short walk around the fictional garden.".into();
    plan.prediction = "I may still feel worried, and I could notice one thing outside.".into();
    let planned = journal.save_cbt_action_plan(plan, NOW).unwrap();
    assert_eq!(planned.outcome, None);
    assert_eq!(planned.outcome_at, None);
    assert!(!planned.reminder_enabled);
    drop(journal);
    let journal = Journal::open(&path).unwrap();
    assert_eq!(journal.cbt_action_plan(&planned.id).unwrap(), planned);
    let mut reviewed = planned.clone();
    reviewed.outcome = Some(CbtOutcome::NotYet);
    reviewed.observation = "The fictional day was busier than expected.".into();
    reviewed.lesson = "A smaller step may fit tomorrow.".into();
    let reviewed = journal
        .save_cbt_action_plan(reviewed, NOW + 86_400)
        .unwrap();
    assert_eq!(reviewed.outcome, Some(CbtOutcome::NotYet));
    assert_eq!(reviewed.outcome_at, Some(NOW + 86_400));
    let mut corrected = reviewed.clone();
    corrected.outcome = Some(CbtOutcome::Partly);
    corrected.created_at = NOW + 999;
    corrected.outcome_at = Some(NOW + 999);
    let corrected = journal
        .save_cbt_action_plan(corrected, NOW + 2 * 86_400)
        .unwrap();
    assert_eq!(corrected.created_at, NOW);
    assert_eq!(corrected.outcome_at, Some(NOW + 86_400));
    assert_eq!(
        journal.cbt_action_plan_history(&planned.id).unwrap(),
        vec![planned.clone(), reviewed, corrected]
    );
    assert_eq!(
        journal.save_cbt_action_plan(planned, NOW + 3 * 86_400),
        Err(journal_core::Error::Conflict)
    );
}

/// cbt-worksheets — Interrupted exercise: a step is acknowledged independently of the entry,
/// and a fresh process can resume its exact answers and position without any model.
#[test]
fn a_paused_thought_record_resumes_without_changing_its_journal_entry() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let entry = journal
        .save(Entry::draft("2026-11-25", Slot::Evening))
        .unwrap();
    let mut session = CbtSession::thought_record("2026-11-25", Some(&entry.id));
    session.answers[0].text = "A fictional presentation ran over its planned time.".into();
    session.step = 1;
    session.status = CbtStatus::Paused;
    let saved = journal.save_cbt_session(session, NOW).unwrap();
    drop(journal);

    let reopened = Journal::open(&path).unwrap();
    assert_eq!(reopened.cbt_session(&saved.id).unwrap(), saved);
    assert_eq!(reopened.cbt_sessions().unwrap(), vec![saved]);
    assert_eq!(reopened.get(&entry.id).unwrap(), entry);
}

/// cbt-worksheets — Correct an answer / No emotional improvement: completed answers can be
/// corrected without rewriting their recording times, and unchanged feelings are accepted.
#[test]
fn corrections_keep_acknowledged_history_and_completion_times() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut session = CbtSession::thought_record("2026-11-25", None);
    session.answers[1].intensity = Some(6);
    session.answers[6].intensity = Some(6);
    session.status = CbtStatus::Completed;
    let original = journal.save_cbt_session(session, NOW).unwrap();
    let mut changed = original.clone();
    changed.answers[2].text = "A corrected fictional thought.".into();
    changed.created_at = NOW + 100;
    changed.completed_at = Some(NOW + 100);
    let changed = journal.save_cbt_session(changed, NOW + 60).unwrap();
    assert_eq!(changed.created_at, NOW);
    assert_eq!(changed.completed_at, Some(NOW));
    assert_eq!(changed.updated_at, NOW + 60);
    assert_eq!(
        journal.cbt_session_history(&original.id).unwrap(),
        vec![original.clone(), changed.clone()]
    );
    assert_eq!(
        journal.save_cbt_session(original, NOW + 120),
        Err(journal_core::Error::Conflict)
    );
    let mut invalid = changed.clone();
    invalid.answers[6].intensity = Some(11);
    assert_eq!(
        journal.save_cbt_session(invalid, NOW + 180),
        Err(journal_core::Error::Cbt)
    );
    assert_eq!(journal.cbt_session(&changed.id).unwrap(), changed);
    assert_eq!(journal.cbt_session_history(&changed.id).unwrap().len(), 2);
}

/// cbt-worksheets — Restore a worksheet / Expired exercise: deletion is independent of prose,
/// and its audit history follows the same thirty-day lifecycle as the authored answers.
#[test]
fn exercise_trash_restores_then_expires_with_its_history() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let entry = journal
        .save(Entry::draft("2026-11-25", Slot::Morning))
        .unwrap();
    let session = journal
        .save_cbt_session(
            CbtSession::thought_record("2026-11-25", Some(&entry.id)),
            NOW,
        )
        .unwrap();
    journal
        .trash_cbt_session(&session.id, session.revision, NOW + 1)
        .unwrap();
    assert!(journal.cbt_sessions().unwrap().is_empty());
    assert_eq!(
        journal.cbt_session(&session.id),
        Err(journal_core::Error::NotFound)
    );
    let trash = journal.cbt_trash().unwrap();
    assert_eq!(trash[0].session, session);
    assert_eq!(trash[0].expires_at, NOW + 1 + 30 * 86_400);
    let restored = journal.restore_cbt_session(&session.id, NOW + 2).unwrap();
    assert_eq!(restored.answers, session.answers);
    assert_eq!(
        journal.cbt_session_history(&session.id).unwrap()[0],
        session
    );
    journal
        .trash_cbt_session(&restored.id, restored.revision, NOW + 3)
        .unwrap();
    assert_eq!(
        journal.restore_cbt_session(&session.id, NOW + 3 + 30 * 86_400),
        Err(journal_core::Error::NotFound)
    );
    journal.purge_expired(NOW + 3 + 30 * 86_400).unwrap();
    assert!(journal.cbt_trash().unwrap().is_empty());
    assert_eq!(
        journal.cbt_session_history(&session.id),
        Err(journal_core::Error::NotFound)
    );
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
}

/// cbt-worksheets — Recover authored exercise records: backups carry active answers, history
/// and trash rather than only the preceding journal and reading tables.
#[test]
fn encrypted_restore_recovers_exercise_answers_history_and_trash() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("backups");
    std::fs::create_dir(&folder).unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut session = CbtSession::thought_record("2026-11-25", None);
    session.answers[0].text = "A fictional situation before its correction.".into();
    let mut session = journal.save_cbt_session(session, NOW).unwrap();
    session.answers[0].text = "A corrected fictional situation.".into();
    let session = journal.save_cbt_session(session, NOW + 1).unwrap();
    let trashed = journal
        .save_cbt_session(CbtSession::thought_record("2026-11-24", None), NOW)
        .unwrap();
    journal
        .trash_cbt_session(&trashed.id, trashed.revision, NOW + 2)
        .unwrap();
    let backup = journal
        .backup_to(&folder, "synthetic backup passphrase", NOW + 3)
        .unwrap();
    let mut recovered = Journal::open(&directory.path().join("recovered.sqlite")).unwrap();
    recovered
        .restore_from(&backup.path, "synthetic backup passphrase")
        .unwrap();
    assert_eq!(recovered.cbt_session(&session.id).unwrap(), session);
    assert_eq!(
        recovered.cbt_session_history(&session.id).unwrap(),
        journal.cbt_session_history(&session.id).unwrap()
    );
    assert_eq!(recovered.cbt_trash().unwrap(), journal.cbt_trash().unwrap());
    assert_eq!(
        recovered
            .restore_cbt_session(&trashed.id, NOW + 4)
            .unwrap()
            .answers,
        trashed.answers
    );
}

/// local-persistence — Safe migrations: the preceding reading journal stays untouched until
/// its encrypted recovery snapshot is available; reading notes and entry payloads survive.
#[test]
fn a_frozen_reading_journal_requires_backup_then_migrates_without_changing_authored_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("previous.sqlite");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch(common::V3_SCHEMA).unwrap();
    connection
        .execute(
            "INSERT INTO journal_entries VALUES(?1,'2026-11-21','evening',3,?2,NULL)",
            rusqlite::params![common::V2_ENTRY_ID, common::V2_ENTRY_PAYLOAD],
        )
        .unwrap();
    connection.execute("INSERT INTO weekly_reviews VALUES('2026-11-23',?1)", [r#"{"weekStart":"2026-11-23","notes":"Fictional notes from the reading build.","revision":2,"summary":null,"fingerprint":null}"#]).unwrap();
    drop(connection);
    let original = std::fs::read(&path).unwrap();
    assert_eq!(
        Journal::open(&path).err(),
        Some(journal_core::Error::MigrationRequired)
    );
    assert!(
        Journal::migrate_with_backup(
            &path,
            &directory.path().join("missing"),
            "synthetic backup passphrase",
            NOW
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let journal =
        Journal::migrate_with_backup(&path, directory.path(), "synthetic backup passphrase", NOW)
            .unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(10));
    assert!(journal.cbt_sessions().unwrap().is_empty());
    assert_eq!(
        journal.get(common::V2_ENTRY_ID).unwrap(),
        serde_json::from_str::<Entry>(common::V2_ENTRY_PAYLOAD).unwrap()
    );
    assert_eq!(
        journal.weekly_review("2026-11-25").unwrap().notes,
        "Fictional notes from the reading build."
    );
    let backups = journal_core::list_backups(directory.path()).unwrap();
    assert_eq!(backups.len(), 1);
    let mut restored = Journal::open(&directory.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(
            &directory.path().join(&backups[0].name),
            "synthetic backup passphrase",
        )
        .unwrap();
    assert_eq!(
        restored.get(common::V2_ENTRY_ID).unwrap(),
        journal.get(common::V2_ENTRY_ID).unwrap()
    );
    assert_eq!(
        restored.weekly_review("2026-11-25").unwrap().notes,
        "Fictional notes from the reading build."
    );
}

#[test]
fn approved_ai_annotations_are_separate_editable_and_keep_original_provenance() {
    use journal_core::RetainedCbtPrompt;
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut record = CbtSession::thought_record("2026-11-25", None);
    record.answers[2].text = "A synthetic original thought.".into();
    let mut record = journal.save_cbt_session(record, NOW).unwrap();
    assert!(record.retained_prompts.is_empty());
    record.retained_prompts.push(RetainedCbtPrompt {
        id: "63bd917b-069a-491a-884e-e3700f645dc2".into(),
        step: 2,
        text: "What context would help?".into(),
        source_quote: "synthetic original thought".into(),
        model: "synthetic-model".into(),
        prompt_version: "synthetic-prompt".into(),
        saved_at: 0,
    });
    let mut record = journal.save_cbt_session(record, NOW + 1).unwrap();
    record.retained_prompts[0].text = "My edited prompt.".into();
    record.retained_prompts[0].model = "caller tried to change provenance".into();
    record.retained_prompts[0].saved_at = NOW + 50;
    let record = journal.save_cbt_session(record, NOW + 2).unwrap();
    assert_eq!(record.retained_prompts[0].saved_at, NOW + 1);
    assert_eq!(record.retained_prompts[0].model, "synthetic-model");
    assert_eq!(record.answers[2].text, "A synthetic original thought.");
    let history = journal.cbt_session_history(&record.id).unwrap();
    assert_eq!(
        history[1].retained_prompts[0].text,
        "What context would help?"
    );
    assert_eq!(history[2].retained_prompts[0].text, "My edited prompt.");
    let backups = directory.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let backup = journal
        .backup_to(&backups, "synthetic backup passphrase", NOW + 3)
        .unwrap();
    let mut recovered = Journal::open(&directory.path().join("recovered.sqlite")).unwrap();
    recovered
        .restore_from(&backup.path, "synthetic backup passphrase")
        .unwrap();
    assert_eq!(recovered.cbt_session(&record.id).unwrap(), record);
    assert_eq!(recovered.cbt_session_history(&record.id).unwrap(), history);
    assert!(journal.list().unwrap().is_empty());
}

#[test]
fn weekly_cbt_evidence_keeps_worksheets_and_explicit_outcomes_separate() {
    use journal_core::{CbtActionPlan, CbtOutcome, CbtPlanKind};
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-11-25", Slot::Morning);
    entry.actions.push(journal_core::Action {
        id: "5f1eea2e-8dfa-4751-b8d2-dafc55fc4528".into(),
        text: "One synthetic reported action.".into(),
        category: String::new(),
    });
    entry.wins.push(journal_core::Win {
        id: "1a106cdc-a1af-4bb5-b8e8-bf487bd116fb".into(),
        text: "One synthetic approved win.".into(),
        origin: "manual".into(),
        include_in_insights: true,
    });
    journal.save(entry).unwrap();
    let mut first = CbtSession::thought_record("2026-11-25", None);
    first.answers[0].text = "A fictional situation for weekly reflection.".into();
    journal.save_cbt_session(first, NOW).unwrap();
    let mut completed = CbtSession::thought_record("2026-11-26", None);
    completed.status = CbtStatus::Completed;
    journal.save_cbt_session(completed, NOW + 1).unwrap();
    let mut plan = CbtActionPlan::new("2026-11-25", CbtPlanKind::Activation, None);
    plan.step = "Try one fictional small step.".into();
    plan.outcome = Some(CbtOutcome::NotYet);
    journal.save_cbt_action_plan(plan, NOW + 2).unwrap();
    journal
        .save_cbt_action_plan(
            CbtActionPlan::new("2026-11-26", CbtPlanKind::Activation, None),
            NOW + 3,
        )
        .unwrap();
    let mut done = CbtActionPlan::new("2026-11-27", CbtPlanKind::Activation, None);
    done.outcome = Some(CbtOutcome::Done);
    journal.save_cbt_action_plan(done, NOW + 4).unwrap();
    let review = serde_json::to_value(journal.weekly_review("2026-11-25").unwrap()).unwrap();
    assert_eq!(review["cbt"]["started"], 2);
    assert_eq!(review["cbt"]["completed"], 1);
    assert_eq!(review["cbt"]["plans"].as_array().unwrap().len(), 3);
    assert_eq!(review["cbt"]["plans"][0]["outcome"], "notYet");
    assert_eq!(
        review["cbt"]["plans"][1]["outcome"],
        serde_json::Value::Null
    );
    assert_eq!(review["report"]["entries"], 1);
    assert_eq!(review["report"]["actions"], 1);
    assert_eq!(review["report"]["wins"], 1);
}

#[test]
fn cbt_edits_and_source_permissions_invalidate_generated_reviews_without_changing_notes() {
    use journal_core::{CbtActionPlan, CbtPlanKind};
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let source = journal
        .save(Entry::draft("2026-11-15", Slot::Morning))
        .unwrap();
    let worksheet = journal
        .save_cbt_session(
            CbtSession::thought_record("2026-11-25", Some(&source.id)),
            NOW,
        )
        .unwrap();
    let mut plan = CbtActionPlan::new("2026-11-26", CbtPlanKind::Activation, Some(&worksheet.id));
    plan.step = "A synthetic action for review.".into();
    let mut plan = journal.save_cbt_action_plan(plan, NOW + 1).unwrap();
    let notes = journal
        .save_weekly_notes(
            "2026-11-25",
            "Synthetic notes that must remain unchanged.",
            0,
        )
        .unwrap();
    let generated = journal.generate_weekly_summary("2026-11-25").unwrap();
    assert!(
        generated
            .summary
            .as_ref()
            .unwrap()
            .contains("1 worksheet started")
    );
    assert!(!generated.stale);
    plan.lesson = "A corrected synthetic lesson.".into();
    journal.save_cbt_action_plan(plan, NOW + 2).unwrap();
    let stale = journal.weekly_review("2026-11-25").unwrap();
    assert!(stale.stale);
    assert!(stale.summary.is_none());
    assert_eq!(stale.notes, notes.notes);
    assert_eq!(stale.revision, notes.revision);
    journal.generate_weekly_summary("2026-11-25").unwrap();
    let mut hidden = source.clone();
    hidden.include_in_insights = false;
    let hidden = journal.save(hidden).unwrap();
    let omitted = journal.weekly_review("2026-11-25").unwrap();
    assert_eq!(omitted.cbt.started, 0);
    assert!(omitted.cbt.plans.is_empty());
    assert!(omitted.stale);
    assert_eq!(omitted.notes, notes.notes);
    let mut visible = hidden;
    visible.include_in_insights = true;
    journal.save(visible).unwrap();
    assert_eq!(
        journal
            .cbt_evidence("2026-11-23", "2026-11-29")
            .unwrap()
            .plans
            .len(),
        1
    );
    journal
        .trash_cbt_session(&worksheet.id, worksheet.revision, NOW + 3)
        .unwrap();
    let omitted = journal.cbt_evidence("2026-11-23", "2026-11-29").unwrap();
    assert!(omitted.worksheets.is_empty());
    assert!(omitted.plans.is_empty());
    assert_eq!(journal.cbt_action_plans().unwrap().len(), 1);
    journal.restore_cbt_session(&worksheet.id, NOW + 4).unwrap();
    assert_eq!(
        journal
            .cbt_evidence("2026-11-23", "2026-11-29")
            .unwrap()
            .plans
            .len(),
        1
    );
}
