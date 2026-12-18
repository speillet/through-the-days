#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "synthetic public journal fixtures"
)]
#[path = "../../common/mod.rs"]
mod common;

use journal_core::{
    CbtCycle, CbtHypothesis, CbtHypothesisKind, CbtHypothesisValidation, CbtQuote,
    CbtRetainedAnalysis, CbtTargetOrigin,
};
use journal_core::{CbtExercise, CbtPracticeStart, CbtPracticeStatus};
use journal_core::{CbtSourceField, CbtSourceSelection, Entry, Error, Journal, Slot};
use serde_json::json;

#[test]
fn practice_writes_keep_conflict_and_source_errors_ahead_of_schedule_validation() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut plan =
        journal_core::CbtActionPlan::new("2026-12-18", journal_core::CbtPlanKind::Activation, None);
    plan.source_entry_id = Some(uuid::Uuid::new_v4().to_string());
    plan.review_time_zone = "Synthetic/UnknownZone".into();
    plan.revision = 1;
    assert_eq!(
        journal.save_cbt_action_plan(plan.clone(), 100),
        Err(Error::Conflict)
    );
    plan.revision = 0;
    assert_eq!(
        journal.save_cbt_action_plan(plan.clone(), 100),
        Err(Error::NotFound)
    );
    plan.source_entry_id = None;
    assert_eq!(journal.save_cbt_action_plan(plan, 100), Err(Error::Cbt));
    assert!(journal.cbt_action_plans().unwrap().is_empty());

    let first = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional reflection target.".into(),
                date: "2026-12-18".into(),
                exercise: CbtExercise::ThoughtRecord,
                analysis: None,
            },
            100,
        )
        .unwrap();
    let mut edit = first.practice.clone();
    edit.notes = "An acknowledged fictional note.".into();
    let current = journal.save_cbt_practice(edit, 101).unwrap();
    let mut stale = first.practice;
    stale.review_time_zone = "Synthetic/UnknownZone".into();
    assert_eq!(
        journal.save_cbt_practice(stale.clone(), 102),
        Err(Error::Conflict)
    );
    stale.revision = current.revision;
    assert_eq!(journal.save_cbt_practice(stale, 102), Err(Error::Cbt));
    assert_eq!(journal.cbt_practice(&current.id).unwrap(), current);
    assert_eq!(journal.cbt_practice_history(&current.id).unwrap().len(), 2);
    assert_eq!(
        journal.cbt_sessions().unwrap(),
        vec![first.attempt.session.unwrap()]
    );
    assert!(journal.list().unwrap().is_empty());
}

fn entry(journal: &Journal, date: &str, slot: Slot, text: &str) -> Entry {
    let mut entry = Entry::draft(date, slot);
    entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]});
    journal.save(entry).unwrap()
}
fn selection(entry: &Entry, field: CbtSourceField) -> CbtSourceSelection {
    CbtSourceSelection {
        entry_id: entry.id.clone(),
        revision: entry.revision,
        field,
    }
}

#[test]
fn selected_sources_keep_exact_words_and_omit_every_unselected_field() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let mut morning = entry(
        &journal,
        "2026-11-24",
        Slot::Morning,
        "J’ai reporté ce brouillon. 🌱",
    );
    morning.title = "Not selected".into();
    morning.reflection.difficulty = "A fictional difficulty.".into();
    morning.mood = Some(2);
    let morning = journal.save(morning).unwrap();
    let evening = entry(
        &journal,
        "2026-11-24",
        Slot::Evening,
        "The two accepted sections are a counterexample.",
    );
    let candidates = journal
        .cbt_journal_sources("2026-11-24", "2026-11-24")
        .unwrap();
    assert_eq!(candidates.len(), 3);
    let manifest = journal
        .cbt_source_manifest(&[
            selection(&morning, CbtSourceField::Writing),
            selection(&evening, CbtSourceField::Writing),
        ])
        .unwrap();
    assert_eq!(manifest.days, 1);
    assert_eq!(manifest.sources[0].text, "J’ai reporté ce brouillon. 🌱");
    let payload = serde_json::to_value(manifest.remote_sources()).unwrap();
    assert_eq!(
        payload[0],
        json!({"source":"source-1","date":"2026-11-24","slot":"morning","field":"writing","text":"J’ai reporté ce brouillon. 🌱"})
    );
    let serialized = payload.to_string();
    assert!(!serialized.contains(&morning.id));
    assert!(!serialized.contains("Not selected"));
    assert!(!serialized.contains("difficulty"));
    assert!(!serialized.contains("mood"));
    let mut changed = morning.clone();
    changed.include_in_insights = false;
    journal.save(changed).unwrap();
    assert_eq!(
        journal.cbt_source_manifest(&[selection(&morning, CbtSourceField::Writing)]),
        Err(Error::Conflict)
    );
    assert_eq!(journal.get(&evening.id).unwrap(), evening);
}

#[test]
fn selection_refuses_missing_duplicate_changed_and_oversized_sources_without_mutation() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let first = entry(&journal, "2026-11-01", Slot::Morning, "A fictional worry.");
    let later = entry(
        &journal,
        "2026-11-15",
        Slot::Evening,
        "Another fictional situation.",
    );
    let item = selection(&first, CbtSourceField::Writing);
    assert!(journal.cbt_source_manifest(&[]).is_err());
    assert!(
        journal
            .cbt_source_manifest(&[item.clone(), item.clone()])
            .is_err()
    );
    assert!(
        journal
            .cbt_source_manifest(&[selection(&first, CbtSourceField::Difficulty)])
            .is_err()
    );
    assert!(
        journal
            .cbt_source_manifest(&[item, selection(&later, CbtSourceField::Writing)])
            .is_err()
    );
    assert!(
        journal
            .cbt_journal_sources("2026-11-01", "2026-11-15")
            .is_err()
    );
    let huge = entry(&journal, "2026-11-02", Slot::Morning, &"🌱".repeat(6_001));
    assert!(
        journal
            .cbt_source_manifest(&[selection(&huge, CbtSourceField::Writing)])
            .is_err()
    );
    let mut formatted = first.clone();
    formatted.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"un"},{"type":"text","text":"helpful","marks":[{"type":"bold"}]}]}]});
    let saved = journal.save(formatted).unwrap();
    assert_eq!(
        journal.cbt_source_manifest(&[selection(&first, CbtSourceField::Writing)]),
        Err(Error::Conflict)
    );
    assert_eq!(
        journal
            .cbt_source_manifest(&[selection(&saved, CbtSourceField::Writing)])
            .unwrap()
            .sources[0]
            .text,
        "unhelpful"
    );
    journal.trash(&later.id, later.revision, 100).unwrap();
    assert!(
        journal
            .cbt_journal_sources("2026-11-14", "2026-11-15")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn practice_attempts_are_atomic_idempotent_and_keep_earlier_outcomes() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let start = CbtPracticeStart {
        operation_id: uuid::Uuid::new_v4().to_string(),
        target: "Work on one fictional draft situation.".into(),
        date: "2026-11-24".into(),
        exercise: CbtExercise::SmallAction,
        analysis: None,
    };
    let first = journal.create_cbt_practice(start.clone(), 100).unwrap();
    let repeated = journal.create_cbt_practice(start, 101).unwrap();
    assert_eq!(first, repeated);
    let mut plan = first.attempt.plan.unwrap();
    plan.prediction = "Opening the draft may be difficult.".into();
    plan.outcome = Some(journal_core::CbtOutcome::NotYet);
    let plan = journal.save_cbt_action_plan(plan, 102).unwrap();
    let operation = uuid::Uuid::new_v4().to_string();
    let second = journal
        .create_cbt_practice_attempt(
            &first.practice.id,
            first.practice.revision,
            "2026-11-27",
            CbtExercise::SmallAction,
            &operation,
            103,
        )
        .unwrap();
    assert_ne!(second.plan.as_ref().unwrap().id, plan.id);
    assert_eq!(second.plan.as_ref().unwrap().outcome, None);
    assert_eq!(
        journal
            .create_cbt_practice_attempt(
                &first.practice.id,
                first.practice.revision,
                "2026-11-27",
                CbtExercise::SmallAction,
                &operation,
                104
            )
            .unwrap(),
        second
    );
    assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
    let same_day = journal
        .create_cbt_practice_attempt(
            &first.practice.id,
            first.practice.revision,
            "2026-11-24",
            CbtExercise::SmallAction,
            &uuid::Uuid::new_v4().to_string(),
            104,
        )
        .unwrap();
    assert_ne!(same_day.plan.as_ref().unwrap().id, plan.id);
    assert!(
        journal
            .create_cbt_practice_attempt(
                &first.practice.id,
                first.practice.revision,
                "2026-02-30",
                CbtExercise::SmallAction,
                &uuid::Uuid::new_v4().to_string(),
                104
            )
            .is_err()
    );
    let mut path = journal.cbt_practice(&first.practice.id).unwrap();
    path.notes = "An authored observation, not an outcome inferred by AI.".into();
    path.status = CbtPracticeStatus::Paused;
    for (time, zone) in [
        ("2026-03-29T02:30", "Europe/Paris"),
        ("2026-10-25T02:30", "Europe/Paris"),
        ("2026-11-28T10:00", "Invalid/Zone"),
    ] {
        let mut invalid = path.clone();
        invalid.review_local_time = time.into();
        invalid.review_time_zone = zone.into();
        assert!(journal.save_cbt_practice(invalid, 105).is_err());
    }
    path.review_local_time = "2026-11-28T10:00".into();
    path.review_time_zone = "Europe/Paris".into();
    let path = journal.save_cbt_practice(path, 105).unwrap();
    assert!(path.review_at.is_some());
    let mut stale = first.practice;
    stale.notes = "Stale edit".into();
    assert_eq!(journal.save_cbt_practice(stale, 106), Err(Error::Conflict));
    assert_eq!(journal.cbt_practice_attempts(&path.id).unwrap().len(), 3);
    journal
        .trash_cbt_practice(&path.id, path.revision, 107)
        .unwrap();
    assert!(journal.cbt_practices().unwrap().is_empty());
    assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
    let path = journal.restore_cbt_practice(&path.id, 108).unwrap();
    assert_eq!(
        path.notes,
        "An authored observation, not an outcome inferred by AI."
    );
    let removed = second.plan.unwrap();
    journal
        .trash_cbt_action_plan(&removed.id, removed.revision, 109)
        .unwrap();
    journal
        .permanently_delete_cbt_action_plan(&removed.id)
        .unwrap();
    assert_eq!(
        journal.create_cbt_practice_attempt(
            &path.id,
            path.revision,
            "2026-11-27",
            CbtExercise::SmallAction,
            &operation,
            110
        ),
        Err(Error::NotFound)
    );
    assert_eq!(journal.cbt_practice_attempts(&path.id).unwrap().len(), 2);
}

#[test]
fn practice_only_records_and_histories_survive_protected_recovery_and_expire_independently() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let first = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional reflection target".into(),
                date: "2026-11-24".into(),
                exercise: CbtExercise::ThoughtRecord,
                analysis: None,
            },
            100,
        )
        .unwrap();
    let session = first.attempt.session.unwrap();
    journal
        .trash_cbt_session(&session.id, session.revision, 101)
        .unwrap();
    journal.permanently_delete_cbt_session(&session.id).unwrap();
    assert!(journal.holds_cbt_records().unwrap());
    let mut path = first.practice;
    path.notes = "A fictional retained note.".into();
    let path = journal.save_cbt_practice(path, 102).unwrap();
    journal
        .trash_cbt_practice(&path.id, path.revision, 103)
        .unwrap();
    let folder = directory.path().join("backups");
    std::fs::create_dir(&folder).unwrap();
    let backup = journal
        .backup_to(&folder, "synthetic practice passphrase", 104)
        .unwrap();
    let mut restored = Journal::open(&directory.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, "synthetic practice passphrase")
        .unwrap();
    assert_eq!(restored.cbt_practice_trash().unwrap()[0].practice, path);
    assert_eq!(restored.cbt_practice_history(&path.id).unwrap().len(), 2);
    let restored_path = restored.restore_cbt_practice(&path.id, 105).unwrap();
    assert!(restored.cbt_practice_attempts(&path.id).unwrap().is_empty());
    restored
        .trash_cbt_practice(&path.id, restored_path.revision, 106)
        .unwrap();
    restored.purge_expired(106 + 30 * 86_400).unwrap();
    assert!(restored.cbt_practice_trash().unwrap().is_empty());
    assert_eq!(
        restored.cbt_practice_history(&path.id),
        Err(Error::NotFound)
    );
}

#[test]
fn retained_hypotheses_expire_with_source_permissions_while_authored_continuity_survives() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let first = entry(
        &journal,
        "2026-11-24",
        Slot::Evening,
        "I put the fictional draft aside.",
    );
    let second = entry(
        &journal,
        "2026-11-26",
        Slot::Morning,
        "I have put off opening the fictional draft.",
    );
    let manifest = journal
        .cbt_source_manifest(&[
            selection(&first, CbtSourceField::Writing),
            selection(&second, CbtSourceField::Writing),
        ])
        .unwrap();
    let hypothesis = CbtHypothesis {
        kind: CbtHypothesisKind::Avoidance,
        recurring: true,
        evidence: vec![
            CbtQuote {
                source: "source-1".into(),
                quote: "put the fictional draft aside".into(),
            },
            CbtQuote {
                source: "source-2".into(),
                quote: "put off opening the fictional draft".into(),
            },
        ],
        qualifying: vec![],
        cycle: CbtCycle {
            response: Some(CbtQuote {
                source: "source-1".into(),
                quote: "put the fictional draft aside".into(),
            }),
            ..CbtCycle::default()
        },
        exercises: vec![CbtExercise::SmallAction],
    };
    let retained = CbtRetainedAnalysis::from_manifest(
        "synthetic-model",
        "synthetic-prompt",
        "synthetic-schema",
        hypothesis.clone(),
        &manifest,
    )
    .unwrap();
    let mut invalid = hypothesis;
    invalid.evidence[1].source = "source-1".into();
    invalid.evidence[1].quote = "put the fictional draft aside".into();
    assert!(invalid.validate_sources(&manifest).is_err());
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A target I wrote myself.".into(),
                date: "2026-11-26".into(),
                exercise: CbtExercise::SmallAction,
                analysis: Some(retained.clone()),
            },
            100,
        )
        .unwrap();
    let ai_path = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: retained.hypothesis.target().into(),
                date: "2026-11-26".into(),
                exercise: CbtExercise::SmallAction,
                analysis: Some(retained),
            },
            100,
        )
        .unwrap();
    let mut own = ai_path.practice.clone();
    own.target = "My independent target.".into();
    own.target_origin = CbtTargetOrigin::Person;
    own.notes = "My independent note.".into();
    let own = journal.save_cbt_practice(own, 101).unwrap();
    let cleared = journal
        .clear_cbt_practice_analysis(&own.id, own.revision, 102)
        .unwrap();
    assert!(cleared.analysis.is_none());
    assert_eq!(cleared.target, own.target);
    assert_eq!(cleared.notes, own.notes);
    assert_eq!(
        journal.cbt_practice_attempts(&own.id).unwrap(),
        vec![ai_path.attempt]
    );
    assert_eq!(journal.save_cbt_practice(own, 103), Err(Error::Conflict));
    let cleared_history = journal.cbt_practice_history(&cleared.id).unwrap();
    assert!(cleared_history.iter().all(|p| p.analysis.is_none()));
    assert_eq!(cleared_history[0].target, "");
    assert_eq!(journal.get(&first.id).unwrap(), first);
    assert_eq!(created.practice.target_origin, CbtTargetOrigin::Person);
    let mut path = created.practice;
    path.notes = "Keep my own observation.".into();
    path.status = CbtPracticeStatus::Finished;
    let path = journal.save_cbt_practice(path, 101).unwrap();
    let mut changed = second.clone();
    changed.include_in_insights = false;
    let changed = journal.save(changed).unwrap();
    let mut visible = journal.cbt_practice(&path.id).unwrap();
    assert!(visible.analysis.is_none());
    assert_eq!(visible.target, "A target I wrote myself.");
    visible.status = CbtPracticeStatus::Active;
    visible.notes.push_str(" Reopened.");
    let visible = journal.save_cbt_practice(visible, 102).unwrap();
    assert_eq!(visible.finished_at, Some(101));
    assert_eq!(visible.notes, "Keep my own observation. Reopened.");
    assert!(
        journal
            .cbt_practice_history(&path.id)
            .unwrap()
            .iter()
            .all(|p| p.analysis.is_none())
    );
    journal.trash(&changed.id, changed.revision, 103).unwrap();
    journal.permanently_delete(&changed.id).unwrap();
    assert!(
        journal
            .cbt_practice_history(&path.id)
            .unwrap()
            .iter()
            .all(|p| p.analysis.is_none())
    );
    assert_eq!(journal.cbt_practice_attempts(&path.id).unwrap().len(), 1);
    let folder = directory.path().join("backups");
    std::fs::create_dir(&folder).unwrap();
    let backup = journal
        .backup_to(&folder, "synthetic practice passphrase", 104)
        .unwrap();
    let mut restored = Journal::open(&directory.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, "synthetic practice passphrase")
        .unwrap();
    assert_eq!(restored.cbt_practice(&path.id).unwrap(), visible);
}

#[test]
fn schema_four_worksheets_receive_a_protected_upgrade_without_fabricated_paths() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("v4.sqlite");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch(common::V3_SCHEMA).unwrap();
    connection.execute_batch("CREATE TABLE cbt_sessions(id TEXT PRIMARY KEY,payload TEXT NOT NULL CHECK(json_valid(payload)),trashed_at INTEGER NULL); CREATE TABLE cbt_session_history(session_id TEXT NOT NULL REFERENCES cbt_sessions(id) ON DELETE CASCADE,revision INTEGER NOT NULL CHECK(revision>0),payload TEXT NOT NULL CHECK(json_valid(payload)),PRIMARY KEY(session_id,revision)); CREATE TABLE cbt_action_plans(id TEXT PRIMARY KEY,payload TEXT NOT NULL CHECK(json_valid(payload)),trashed_at INTEGER NULL); CREATE TABLE cbt_plan_history(plan_id TEXT NOT NULL REFERENCES cbt_action_plans(id) ON DELETE CASCADE,revision INTEGER NOT NULL CHECK(revision>0),payload TEXT NOT NULL CHECK(json_valid(payload)),PRIMARY KEY(plan_id,revision)); PRAGMA user_version=4;").unwrap();
    let mut worksheet = journal_core::CbtSession::thought_record("2026-11-24", None);
    worksheet.revision = 1;
    worksheet.created_at = 100;
    worksheet.updated_at = 100;
    worksheet.answers[0].text = "A fictional worksheet from schema four.".into();
    let payload = serde_json::to_string(&worksheet).unwrap();
    connection
        .execute(
            "INSERT INTO cbt_sessions VALUES(?1,?2,NULL)",
            rusqlite::params![worksheet.id, payload],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO cbt_session_history VALUES(?1,1,?2)",
            rusqlite::params![worksheet.id, payload],
        )
        .unwrap();
    drop(connection);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(Journal::open(&path).err(), Some(Error::MigrationRequired));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let folder = directory.path().join("backups");
    std::fs::create_dir(&folder).unwrap();
    let journal =
        Journal::migrate_with_backup(&path, &folder, "synthetic practice passphrase", 200).unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(14));
    assert_eq!(journal.cbt_session(&worksheet.id).unwrap(), worksheet);
    assert!(journal.cbt_practices().unwrap().is_empty());
    assert_eq!(
        journal.cbt_session_history(&worksheet.id).unwrap(),
        vec![worksheet]
    );
}

#[test]
fn invalid_practice_associations_cannot_replace_an_acknowledged_journal() {
    let directory = tempfile::tempdir().unwrap();
    let bad_path = directory.path().join("crafted.sqlite");
    let crafted = Journal::open(&bad_path).unwrap();
    crafted
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional backup target.".into(),
                date: "2026-11-24".into(),
                exercise: CbtExercise::ThoughtRecord,
                analysis: None,
            },
            100,
        )
        .unwrap();
    let connection = rusqlite::Connection::open(&bad_path).unwrap();
    connection
        .execute_batch("PRAGMA foreign_keys=OFF;")
        .unwrap();
    connection
        .execute(
            "UPDATE cbt_practice_links SET session_id=?1",
            [uuid::Uuid::new_v4().to_string()],
        )
        .unwrap();
    let mut image = connection.serialize("main").unwrap().to_vec();
    image[18] = 1;
    image[19] = 1;
    let backup = directory.path().join("crafted.ttd.age");
    std::fs::write(
        &backup,
        common::encrypt_quickly(
            &common::backup_plaintext(&image),
            "synthetic practice passphrase",
        ),
    )
    .unwrap();
    let mut current = Journal::open(&directory.path().join("current.sqlite")).unwrap();
    let saved = entry(
        &current,
        "2026-11-24",
        Slot::Morning,
        "An acknowledged fictional journal must survive.",
    );
    assert_eq!(
        current.restore_from(&backup, "synthetic practice passphrase"),
        Err(Error::Restore)
    );
    assert_eq!(current.get(&saved.id).unwrap(), saved);
    assert!(current.cbt_practices().unwrap().is_empty());
}

#[test]
fn paths_add_no_observations_and_linked_attempts_project_once() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional authored target.".into(),
                date: "2026-11-24".into(),
                exercise: CbtExercise::ThoughtRecord,
                analysis: None,
            },
            100,
        )
        .unwrap();
    let mut path = created.practice;
    path.notes = "A private observation outside generated summaries.".into();
    let path = journal.save_cbt_practice(path, 101).unwrap();
    let attempt = journal
        .create_cbt_practice_attempt(
            &path.id,
            path.revision,
            "2026-11-25",
            CbtExercise::SmallAction,
            &uuid::Uuid::new_v4().to_string(),
            102,
        )
        .unwrap();
    let mut plan = attempt.plan.unwrap();
    plan.outcome = Some(journal_core::CbtOutcome::Done);
    journal.save_cbt_action_plan(plan, 103).unwrap();
    let review = serde_json::to_value(journal.weekly_review("2026-11-25").unwrap()).unwrap();
    assert_eq!(review["report"]["entries"], 0);
    assert_eq!(review["report"]["actions"], 0);
    assert_eq!(review["report"]["wins"], 0);
    assert_eq!(review["cbt"]["started"], 1);
    assert_eq!(review["cbt"]["plans"].as_array().unwrap().len(), 1);
    let summary = journal
        .generate_weekly_summary("2026-11-25")
        .unwrap()
        .summary
        .unwrap();
    assert!(!summary.contains(&path.notes));
    assert!(!summary.contains(&path.target));
    journal
        .trash_cbt_practice(&path.id, path.revision, 104)
        .unwrap();
    journal.permanently_delete_cbt_practice(&path.id).unwrap();
    let after = serde_json::to_value(journal.weekly_review("2026-11-25").unwrap()).unwrap();
    assert_eq!(review["cbt"], after["cbt"]);
}

#[test]
fn practice_plan_times_use_the_current_journal_zone_for_first_and_later_attempts() {
    for (zone, expected) in [
        ("Europe/Paris", "2026-12-03T08:00:00Z"),
        ("America/New_York", "2026-12-03T14:00:00Z"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
        let mut preferences = journal.preferences().unwrap();
        preferences.time_zone = zone.into();
        journal.set_preferences(&preferences).unwrap();
        let created = journal
            .create_cbt_practice(
                CbtPracticeStart {
                    operation_id: uuid::Uuid::new_v4().to_string(),
                    target: "Synthetic local-time practice.".into(),
                    date: "2026-12-03".into(),
                    exercise: CbtExercise::SmallAction,
                    analysis: None,
                },
                100,
            )
            .unwrap();
        let later = journal
            .create_cbt_practice_attempt(
                &created.practice.id,
                created.practice.revision,
                "2026-12-03",
                CbtExercise::ProblemSolving,
                &uuid::Uuid::new_v4().to_string(),
                101,
            )
            .unwrap();
        for attempt in [created.attempt, later] {
            let mut plan = attempt.plan.unwrap();
            assert_eq!(plan.review_time_zone, zone);
            assert_eq!(plan.planned_time_zone, zone);
            plan.review_local_time = "2026-12-03T09:00".into();
            let saved = journal.save_cbt_action_plan(plan, 102).unwrap();
            assert_eq!(
                saved.review_at,
                Some(
                    chrono::DateTime::parse_from_rfc3339(expected)
                        .unwrap()
                        .timestamp()
                )
            );
        }
    }
}

#[test]
fn changed_zone_rules_do_not_invalidate_schedules_history_trash_or_encrypted_recovery() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "Synthetic scheduling history.".into(),
                date: "2026-11-24".into(),
                exercise: CbtExercise::SmallAction,
                analysis: None,
            },
            100,
        )
        .unwrap();
    let mut plan = created.attempt.plan.unwrap();
    plan.review_local_time = "2026-12-03T09:00".into();
    plan.review_time_zone = "Europe/Paris".into();
    plan.planned_local_time = "2026-12-02T09:00".into();
    plan.planned_time_zone = "Europe/Paris".into();
    let plan = journal.save_cbt_action_plan(plan, 101).unwrap();
    let mut practice = created.practice;
    practice.review_local_time = "2026-12-03T09:00".into();
    practice.review_time_zone = "Europe/Paris".into();
    let practice = journal.save_cbt_practice(practice, 102).unwrap();
    // Frozen-record fixture: simulate instants calculated with an earlier rule database.
    let connection = rusqlite::Connection::open(&path).unwrap();
    for table in [
        "cbt_action_plans",
        "cbt_plan_history",
        "cbt_practice_paths",
        "cbt_practice_history",
    ] {
        connection.execute(&format!("UPDATE {table} SET payload=json_set(payload,'$.reviewAt',json_extract(payload,'$.reviewAt')+3600)"), []).unwrap();
    }
    drop(connection);
    let shifted_plan = journal.cbt_action_plan(&plan.id).unwrap();
    let shifted_practice = journal.cbt_practice(&practice.id).unwrap();
    let backup = journal
        .backup_to(folder.path(), common::PASSPHRASE, 103)
        .unwrap();
    journal_core::verify_backup(&backup.path, common::PASSPHRASE).unwrap();
    let mut restored = Journal::open(&folder.path().join("restored.sqlite")).unwrap();
    restored
        .restore_from(&backup.path, common::PASSPHRASE)
        .unwrap();
    assert_eq!(restored.cbt_action_plan(&plan.id).unwrap(), shifted_plan);
    assert_eq!(
        restored.cbt_practice(&practice.id).unwrap(),
        shifted_practice
    );
    let mut edited = shifted_plan.clone();
    edited.lesson = "Synthetic later note.".into();
    let edited = restored.save_cbt_action_plan(edited, 104).unwrap();
    assert_eq!(edited.review_at, shifted_plan.review_at);
    let mut edited_path = shifted_practice.clone();
    edited_path.notes = "Synthetic path note.".into();
    let edited_path = restored.save_cbt_practice(edited_path, 105).unwrap();
    assert_eq!(edited_path.review_at, shifted_practice.review_at);
    restored
        .trash_cbt_action_plan(&edited.id, edited.revision, 106)
        .unwrap();
    restored.restore_cbt_action_plan(&edited.id, 107).unwrap();
    restored
        .trash_cbt_practice(&edited_path.id, edited_path.revision, 108)
        .unwrap();
    restored.restore_cbt_practice(&edited_path.id, 109).unwrap();
    assert_eq!(
        restored.cbt_action_plan_history(&plan.id).unwrap()[1].review_at,
        shifted_plan.review_at
    );
    assert_eq!(
        restored.cbt_practice_history(&practice.id).unwrap()[1].review_at,
        shifted_practice.review_at
    );
}

#[test]
fn unreadable_display_preferences_do_not_block_or_get_replaced_by_practice_creation() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    let journal = Journal::open(&path).unwrap();
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO preferences(key,value) VALUES('display',?1)",
            ["{\"unknownField\":true}"],
        )
        .unwrap();
    assert!(journal.preferences().is_err());
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "Synthetic practice despite unreadable display settings.".into(),
                date: "2026-12-03".into(),
                exercise: CbtExercise::SmallAction,
                analysis: None,
            },
            100,
        )
        .unwrap();
    assert_eq!(
        created.attempt.plan.unwrap().review_time_zone,
        "Europe/Paris"
    );
    assert!(
        journal.preferences().is_err(),
        "reading defaults must not rewrite the saved preferences"
    );
}
