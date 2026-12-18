#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../../common/mod.rs"]
mod common;

use common::{NOW, PASSPHRASE};
use journal_core::{
    CbtExercise, CbtOutcome, CbtPracticeStart, CbtSession, CbtStatus, Entry, Error, GuidedExercise,
    Journal, Slot, guided_catalog,
};
use serde_json::json;
use std::{collections::HashSet, fs};

fn journal() -> (tempfile::TempDir, Journal) {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    (folder, journal)
}
fn new(date: &str, template: &str) -> GuidedExercise {
    GuidedExercise::new(date, template, None).unwrap()
}

#[test]
fn reflection_admission_keeps_error_precedence_failed_source_rollback_and_deleted_identity() {
    let (_folder, journal) = journal();
    let missing = uuid::Uuid::new_v4().to_string();
    let mut legacy = CbtSession::thought_record("2026-12-18", Some(&missing));
    legacy.step = 7;
    legacy.revision = 1;
    assert_eq!(
        journal.save_cbt_session(legacy.clone(), NOW),
        Err(Error::Conflict)
    );
    legacy.revision = 0;
    assert_eq!(
        journal.save_cbt_session(legacy.clone(), NOW),
        Err(Error::NotFound)
    );
    legacy.source_entry_id = None;
    assert_eq!(journal.save_cbt_session(legacy, NOW), Err(Error::Cbt));
    assert!(journal.cbt_sessions().unwrap().is_empty());

    let mut draft = GuidedExercise::new("2026-12-18", "act.defusion.v1", Some(&missing)).unwrap();
    let mut invalid = draft.clone();
    invalid.step = "unknown".into();
    invalid.revision = 1;
    assert_eq!(
        journal.save_guided_exercise(invalid.clone(), NOW),
        Err(Error::Cbt)
    );
    invalid.step.clone_from(&draft.step);
    assert_eq!(
        journal.save_guided_exercise(invalid.clone(), NOW),
        Err(Error::Conflict)
    );
    invalid.revision = 0;
    assert_eq!(
        journal.save_guided_exercise(invalid.clone(), NOW),
        Err(Error::NotFound)
    );
    invalid.template_id = "act.defusion.v999".into();
    assert_eq!(journal.save_guided_exercise(invalid, NOW), Err(Error::Cbt));
    assert!(journal.guided_exercises().unwrap().is_empty());

    // The failed source check must not consume this creation identity.
    draft.source_entry_id = None;
    let saved = journal
        .save_guided_exercise(draft.clone(), NOW + 1)
        .unwrap();
    assert_eq!(saved.id, draft.id);
    assert_eq!(
        journal
            .save_guided_exercise(draft.clone(), NOW + 2)
            .unwrap(),
        saved
    );
    assert_eq!(
        journal.guided_exercise_history(&saved.id).unwrap(),
        vec![saved.clone()]
    );
    journal
        .trash_guided_exercise(&saved.id, saved.revision, NOW + 3)
        .unwrap();
    journal
        .permanently_delete_guided_exercise(&saved.id)
        .unwrap();
    assert_eq!(
        journal.save_guided_exercise(draft, NOW + 4),
        Err(Error::NotFound)
    );
    assert!(journal.guided_exercises().unwrap().is_empty());
    assert!(journal.list().unwrap().is_empty());
}

#[test]
fn additional_cbt_reflections_are_independent_versioned_authored_records() {
    let (_folder, journal) = journal();
    let legacy = journal
        .save_cbt_session(CbtSession::thought_record("2026-12-17", None), NOW)
        .unwrap();
    for (id, key) in [
        ("cbt.coping-estimate.v1", "concern"),
        ("cbt.positive-evidence.v1", "observation"),
    ] {
        let mut record = GuidedExercise::new("2026-12-17", id, None).unwrap();
        record.answers.insert(
            key.into(),
            "Synthetic observation: une nuance 日本語 🌿".into(),
        );
        record.status = CbtStatus::Paused;
        let saved = journal.save_guided_exercise(record, NOW).unwrap();
        assert_eq!(journal.guided_exercise(&saved.id).unwrap(), saved);
        assert_eq!(
            journal.guided_exercise_history(&saved.id).unwrap(),
            vec![saved.clone()]
        );
        let evidence = journal.cbt_evidence("2026-12-17", "2026-12-17").unwrap();
        assert!(evidence.guided.iter().any(
            |source| source.id == saved.id && source.excerpt.contains("Synthetic observation")
        ));
        assert_eq!(journal.cbt_session(&legacy.id).unwrap(), legacy);
        assert!(journal.list().unwrap().is_empty());
        assert!(journal.cbt_action_plans().unwrap().is_empty());
        assert!(GuidedExercise::new("2026-12-17", &id.replace("v1", "v2"), None).is_err());
    }
}

#[test]
fn new_cbt_evidence_obeys_an_out_of_range_sources_permission_without_losing_answers() {
    let (_folder, journal) = journal();
    let mut entry = Entry::draft("2026-12-01", Slot::Morning);
    entry.document = common::document("A fictional earlier concern.");
    let mut entry = journal.save(entry).unwrap();
    let mut records = Vec::new();
    for (id, key) in [
        ("cbt.coping-estimate.v1", "concern"),
        ("cbt.positive-evidence.v1", "observation"),
    ] {
        let mut record = GuidedExercise::new("2026-12-17", id, Some(&entry.id)).unwrap();
        record
            .answers
            .insert(key.into(), "A specific fictional observation.".into());
        records.push(journal.save_guided_exercise(record, NOW).unwrap());
    }
    assert_eq!(
        journal
            .cbt_evidence("2026-12-17", "2026-12-17")
            .unwrap()
            .guided
            .len(),
        2
    );
    entry.include_in_insights = false;
    journal.save(entry).unwrap();
    assert!(
        journal
            .cbt_evidence("2026-12-17", "2026-12-17")
            .unwrap()
            .guided
            .is_empty()
    );
    for record in records {
        assert_eq!(journal.guided_exercise(&record.id).unwrap(), record);
    }
}

fn analysed_act_start(journal: &Journal) -> CbtPracticeStart {
    use journal_core::{
        CbtApproach, CbtCycle, CbtHypothesis, CbtHypothesisKind, CbtQuote, CbtRetainedAnalysis,
        CbtSourceField, CbtSourceSelection,
    };
    let mut entry = Entry::draft("2026-12-01", Slot::Morning);
    entry.document =
        common::document("A fictional worry keeps returning while I choose what to do.");
    let entry = journal.save(entry).unwrap();
    let manifest = journal
        .cbt_source_manifest(&[CbtSourceSelection {
            entry_id: entry.id,
            revision: entry.revision,
            field: CbtSourceField::Writing,
        }])
        .unwrap();
    let quote = CbtQuote {
        source: "source-1".into(),
        quote: "A fictional worry keeps returning".into(),
    };
    let analysis = CbtRetainedAnalysis::from_manifest_with_approach(
        "synthetic-model",
        "synthetic-act-prompt",
        "synthetic-act-schema",
        CbtHypothesis {
            kind: CbtHypothesisKind::ActExperience,
            recurring: false,
            evidence: vec![quote.clone()],
            qualifying: vec![],
            cycle: CbtCycle {
                thought: Some(quote),
                ..CbtCycle::default()
            },
            exercises: vec![CbtExercise::ActDefusion],
        },
        &manifest,
        CbtApproach::Act,
    )
    .unwrap();
    CbtPracticeStart {
        operation_id: uuid::Uuid::new_v4().to_string(),
        target: "A fictional authored direction.".into(),
        date: "2026-12-02".into(),
        exercise: CbtExercise::ActDefusion,
        analysis: Some(analysis),
    }
}

#[test]
fn first_act_creation_retry_requires_original_payload_and_returns_current_authored_records() {
    let (_folder, journal) = journal();
    let request = analysed_act_start(&journal);
    let created = journal.create_cbt_practice(request.clone(), NOW).unwrap();
    let mut path = created.practice;
    path.target = "A later authored target correction.".into();
    path.notes = "Later authored notes.".into();
    path.exercise = CbtExercise::ActValuesAction;
    let path = journal.save_cbt_practice(path, NOW + 1).unwrap();
    let mut guided = created.attempt.guided.unwrap();
    guided
        .answers
        .insert("thought".into(), "A later authored answer.".into());
    let guided = journal.save_guided_exercise(guided, NOW + 2).unwrap();

    let retry = journal
        .create_cbt_practice(request.clone(), NOW + 3)
        .unwrap();
    assert_eq!(retry.practice, path);
    assert_eq!(retry.attempt.guided.as_ref(), Some(&guided));
    for changed in [
        CbtPracticeStart {
            target: "Different request target.".into(),
            ..request.clone()
        },
        CbtPracticeStart {
            date: "2026-12-03".into(),
            ..request.clone()
        },
        CbtPracticeStart {
            exercise: CbtExercise::ActAcceptance,
            ..request.clone()
        },
        CbtPracticeStart {
            analysis: None,
            ..request.clone()
        },
        {
            let mut changed = request.clone();
            changed.analysis.as_mut().unwrap().prompt_version =
                "changed-analysis-provenance".into();
            changed
        },
    ] {
        assert_eq!(
            journal.create_cbt_practice(changed, NOW + 4),
            Err(Error::Conflict)
        );
    }
    assert_eq!(journal.cbt_practices().unwrap(), vec![path.clone()]);
    assert_eq!(journal.guided_exercises().unwrap(), vec![guided.clone()]);
    assert_eq!(journal.cbt_practice_history(&path.id).unwrap().len(), 2);

    let cleared = journal
        .clear_cbt_practice_analysis(&path.id, path.revision, NOW + 5)
        .unwrap();
    assert!(cleared.analysis.is_none());
    assert_eq!(
        journal.create_cbt_practice(request, NOW + 6),
        Err(Error::Conflict)
    );
    assert_eq!(journal.guided_exercise(&guided.id).unwrap(), guided);
}

#[test]
fn later_act_attempt_retry_checks_chosen_date_and_template_without_overwriting_mutable_answers() {
    let (_folder, journal) = journal();
    let request = CbtPracticeStart {
        operation_id: uuid::Uuid::new_v4().to_string(),
        target: "A fictional manual direction.".into(),
        date: "2026-12-02".into(),
        exercise: CbtExercise::ActDefusion,
        analysis: None,
    };
    let created = journal.create_cbt_practice(request, NOW).unwrap();
    let original_revision = created.practice.revision;
    let operation = uuid::Uuid::new_v4().to_string();
    let mut later = journal
        .create_cbt_practice_attempt(
            &created.practice.id,
            original_revision,
            "2026-12-03",
            CbtExercise::ActAcceptance,
            &operation,
            NOW + 1,
        )
        .unwrap()
        .guided
        .unwrap();
    later
        .answers
        .insert("experience".into(), "A later authored experience.".into());
    let later = journal.save_guided_exercise(later, NOW + 2).unwrap();
    let mut path = created.practice;
    path.notes = "Notes changed after the attempt was created.".into();
    path.exercise = CbtExercise::ActPresentMoment;
    let path = journal.save_cbt_practice(path, NOW + 3).unwrap();

    let retry = journal
        .create_cbt_practice_attempt(
            &path.id,
            original_revision,
            "2026-12-03",
            CbtExercise::ActAcceptance,
            &operation,
            NOW + 4,
        )
        .unwrap();
    assert_eq!(retry.guided.as_ref(), Some(&later));
    for (date, exercise, revision) in [
        ("2026-12-04", CbtExercise::ActAcceptance, original_revision),
        (
            "2026-12-03",
            CbtExercise::ActValuesAction,
            original_revision,
        ),
        ("2026-12-03", CbtExercise::ActAcceptance, 0),
        ("2026-12-03", CbtExercise::ActAcceptance, path.revision + 1),
    ] {
        assert_eq!(
            journal.create_cbt_practice_attempt(
                &path.id,
                revision,
                date,
                exercise,
                &operation,
                NOW + 5
            ),
            Err(Error::Conflict)
        );
    }
    assert_eq!(journal.cbt_practice_attempts(&path.id).unwrap().len(), 2);
    assert_eq!(journal.cbt_practice(&path.id).unwrap(), path);
    journal
        .trash_guided_exercise(&later.id, later.revision, NOW + 6)
        .unwrap();
    journal
        .permanently_delete_guided_exercise(&later.id)
        .unwrap();
    assert_eq!(
        journal.create_cbt_practice_attempt(
            &path.id,
            original_revision,
            "2026-12-03",
            CbtExercise::ActAcceptance,
            &operation,
            NOW + 7
        ),
        Err(Error::NotFound)
    );
    assert_eq!(journal.cbt_practice_attempts(&path.id).unwrap().len(), 1);
}

#[test]
fn reviewed_registry_is_bounded_shared_and_immutable() {
    let catalog = guided_catalog();
    assert_eq!(catalog.version, 1);
    assert_eq!(catalog.templates.len(), 6);
    assert!(catalog.framing.contains("Every question is optional"));
    let expected = [
        (
            "act.defusion.v1",
            CbtExercise::ActDefusion,
            vec!["thought", "context", "noticing", "next"],
        ),
        (
            "act.present-moment.v1",
            CbtExercise::ActPresentMoment,
            vec!["anchor", "noticed", "next"],
        ),
        (
            "act.acceptance.v1",
            CbtExercise::ActAcceptance,
            vec!["experience", "willingness", "noticed", "next"],
        ),
        (
            "act.values-action.v1",
            CbtExercise::ActValuesAction,
            vec!["context", "value", "action", "adaptation", "review"],
        ),
    ];
    let bundled: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/act-templates.json")).unwrap();
    assert_eq!(
        serde_json::to_value(&catalog.templates[..4]).unwrap(),
        bundled["templates"]
    );
    assert_eq!(catalog.framing, bundled["framing"].as_str().unwrap());
    // Frozen after D-031 review: editing an existing v1 question must not silently change saved meanings.
    let reviewed: serde_json::Value =
        serde_json::from_str(include_str!("../../fixtures/act-templates-v1.json")).unwrap();
    assert_eq!(bundled, reviewed);
    let cbt: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/cbt-templates.json")).unwrap();
    let reviewed_cbt: serde_json::Value =
        serde_json::from_str(include_str!("../../fixtures/cbt-templates-v1.json")).unwrap();
    assert_eq!(cbt, reviewed_cbt);
    assert_eq!(
        serde_json::to_value(&catalog.templates[4..]).unwrap(),
        cbt["templates"]
    );
    for template in &catalog.templates[4..] {
        assert!(!template.exercise.is_act());
        assert!(journal_core::CbtApproach::Cbt.permits(template.exercise));
        assert!(!journal_core::CbtApproach::Act.permits(template.exercise));
        for step in &template.steps {
            assert!(!step.question.is_empty());
            assert!(!step.support.as_deref().unwrap().is_empty());
        }
    }
    for (id, exercise, keys) in expected {
        let template = catalog.template(id).unwrap();
        assert_eq!(template.exercise, exercise);
        assert_eq!(exercise.template_id(), Some(id));
        assert_eq!(
            template
                .steps
                .iter()
                .map(|step| step.key.as_str())
                .collect::<Vec<_>>(),
            keys
        );
        assert_eq!(
            template
                .steps
                .iter()
                .map(|step| &step.key)
                .collect::<HashSet<_>>()
                .len(),
            template.steps.len()
        );
        assert!(
            template
                .steps
                .iter()
                .all(|step| !step.question.is_empty() && !step.label.is_empty())
        );
    }
    assert!(catalog.template("act.defusion.v2").is_none());
}

#[test]
fn all_guided_templates_save_empty_and_multilingual_answers_without_changing_cbt() {
    let (_folder, journal) = journal();
    let mut legacy = CbtSession::thought_record("2026-12-01", None);
    legacy.answers[0].text = "A fictional legacy situation.".into();
    legacy.answers[1].intensity = Some(6);
    let legacy = journal.save_cbt_session(legacy, NOW).unwrap();
    for template in &guided_catalog().templates {
        let draft = new("2026-12-02", &template.id);
        assert!(draft.answers.values().all(String::is_empty));
        assert!(draft.completed_at.is_none());
        let mut saved = journal.save_guided_exercise(draft.clone(), NOW).unwrap();
        // Deliberate multilingual synthetic fixture.
        saved.answers.insert(
            saved.step.clone(),
            "Fixture: une pensée qui revient 日本語 🌿".into(),
        );
        saved.status = CbtStatus::Paused;
        let saved = journal.save_guided_exercise(saved, NOW + 1).unwrap();
        assert_eq!(journal.guided_exercise(&saved.id).unwrap(), saved);
        let history = journal.guided_exercise_history(&saved.id).unwrap();
        assert_eq!(history.len(), 2);
        assert!(history[0].answers.values().all(String::is_empty));
        assert_eq!(history[1], saved);
        let mut completed = saved.clone();
        completed.status = CbtStatus::Completed;
        let completed = journal.save_guided_exercise(completed, NOW + 2).unwrap();
        assert_eq!(completed.completed_at, Some(NOW + 2));
        let mut edited = completed.clone();
        edited.status = CbtStatus::InProgress;
        edited.created_at = 0;
        let edited = journal.save_guided_exercise(edited, NOW + 3).unwrap();
        assert_eq!(edited.created_at, NOW);
        assert_eq!(edited.completed_at, Some(NOW + 2));
        assert_eq!(edited.status, CbtStatus::Completed);
    }
    assert_eq!(journal.cbt_session(&legacy.id).unwrap(), legacy);
    assert_eq!(
        journal.cbt_session_history(&legacy.id).unwrap(),
        vec![legacy]
    );
    assert!(journal.cbt_action_plans().unwrap().is_empty());
}

#[test]
fn guided_writes_refuse_unknown_fields_versions_identity_changes_and_stale_answers() {
    let (_folder, journal) = journal();
    let saved = journal
        .save_guided_exercise(new("2026-12-02", "act.defusion.v1"), NOW)
        .unwrap();
    let mut variants = vec![];
    let mut bad = saved.clone();
    bad.template_id = "act.defusion.v2".into();
    variants.push(bad);
    let mut bad = saved.clone();
    bad.step = "invented".into();
    variants.push(bad);
    let mut bad = saved.clone();
    bad.answers
        .insert("assignedValue".into(), "A model-assigned answer".into());
    variants.push(bad);
    for bad in variants {
        assert_eq!(journal.save_guided_exercise(bad, NOW + 1), Err(Error::Cbt));
    }
    let mut changed = saved.clone();
    changed.template_id = "act.acceptance.v1".into();
    changed.step = "experience".into();
    changed.answers.clear();
    assert_eq!(
        journal.save_guided_exercise(changed, NOW + 1),
        Err(Error::Conflict)
    );
    let mut value = serde_json::to_value(&saved).unwrap();
    value["invented"] = json!(true);
    assert!(serde_json::from_value::<GuidedExercise>(value).is_err());
    let mut edit = saved.clone();
    edit.answers
        .insert("thought".into(), "A fictional edit.".into());
    let latest = journal.save_guided_exercise(edit, NOW + 1).unwrap();
    let mut stale = saved;
    stale
        .answers
        .insert("thought".into(), "Another stale edit.".into());
    assert_eq!(
        journal.save_guided_exercise(stale, NOW + 2),
        Err(Error::Conflict)
    );
    assert_eq!(journal.guided_exercise(&latest.id).unwrap(), latest);
}

#[test]
fn guided_retries_history_trash_retention_and_deletion_keep_independent_records() {
    let (_folder, journal) = journal();
    let draft = new("2026-12-02", "act.values-action.v1");
    let saved = journal.save_guided_exercise(draft.clone(), NOW).unwrap();
    assert_eq!(
        journal
            .save_guided_exercise(draft.clone(), NOW + 1)
            .unwrap(),
        saved
    );
    assert_eq!(journal.guided_exercise_history(&saved.id).unwrap().len(), 1);
    assert_eq!(
        journal.trash_guided_exercise(&saved.id, 0, NOW + 1),
        Err(Error::Conflict)
    );
    journal
        .trash_guided_exercise(&saved.id, saved.revision, NOW + 1)
        .unwrap();
    assert_eq!(journal.guided_exercise(&saved.id), Err(Error::NotFound));
    assert_eq!(journal.guided_trash().unwrap()[0].exercise, saved);
    let restored = journal.restore_guided_exercise(&saved.id, NOW + 2).unwrap();
    assert_eq!(restored.created_at, NOW);
    assert_eq!(restored.revision, 2);
    let entry = journal
        .save(Entry::draft("2026-12-02", Slot::Morning))
        .unwrap();
    let plan = journal
        .create_action_from_guided(
            &restored.id,
            restored.revision,
            &uuid::Uuid::new_v4().to_string(),
            "A fictional finite step.",
            NOW + 3,
        )
        .unwrap();
    journal
        .trash_guided_exercise(&restored.id, restored.revision, NOW + 4)
        .unwrap();
    journal
        .permanently_delete_guided_exercise(&restored.id)
        .unwrap();
    assert_eq!(
        journal.guided_exercise_history(&restored.id),
        Err(Error::NotFound)
    );
    assert_eq!(
        journal.save_guided_exercise(draft, NOW + 5),
        Err(Error::NotFound)
    );
    assert_eq!(journal.get(&entry.id).unwrap(), entry);
    assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
    let other = journal
        .save_guided_exercise(new("2026-12-03", "act.defusion.v1"), NOW)
        .unwrap();
    journal
        .trash_guided_exercise(&other.id, other.revision, NOW)
        .unwrap();
    assert_eq!(
        journal.restore_guided_exercise(&other.id, NOW + 30 * 86400),
        Err(Error::NotFound)
    );
    journal.purge_expired(NOW + 30 * 86400).unwrap();
    assert!(journal.guided_trash().unwrap().is_empty());
    assert_eq!(
        journal.guided_exercise_history(&other.id),
        Err(Error::NotFound)
    );
}

#[test]
fn act_paths_keep_typed_distinct_attempts_and_explicit_independent_actions() {
    let (_folder, journal) = journal();
    let operation = uuid::Uuid::new_v4().to_string();
    let start = CbtPracticeStart {
        operation_id: operation.clone(),
        target: "A fictional authored direction.".into(),
        date: "2026-12-01".into(),
        exercise: CbtExercise::ActValuesAction,
        analysis: None,
    };
    let created = journal.create_cbt_practice(start.clone(), NOW).unwrap();
    assert!(created.attempt.session.is_none() && created.attempt.plan.is_none());
    let first = created.attempt.guided.unwrap();
    assert!(first.answers.values().all(String::is_empty));
    assert_eq!(
        journal
            .create_cbt_practice(start, NOW + 1)
            .unwrap()
            .attempt
            .guided
            .unwrap(),
        first
    );
    let next_op = uuid::Uuid::new_v4().to_string();
    let next = journal
        .create_cbt_practice_attempt(
            &created.practice.id,
            created.practice.revision,
            "2026-12-02",
            CbtExercise::ActDefusion,
            &next_op,
            NOW + 2,
        )
        .unwrap()
        .guided
        .unwrap();
    assert_ne!(first.id, next.id);
    assert_eq!(next.template_id, "act.defusion.v1");
    let same_day = journal
        .create_cbt_practice_attempt(
            &created.practice.id,
            created.practice.revision,
            "2026-12-02",
            CbtExercise::ActAcceptance,
            &uuid::Uuid::new_v4().to_string(),
            NOW + 3,
        )
        .unwrap()
        .guided
        .unwrap();
    assert_ne!(same_day.id, next.id);
    assert_eq!(
        journal
            .create_cbt_practice_attempt(
                &created.practice.id,
                created.practice.revision,
                "2026-12-02",
                CbtExercise::ActDefusion,
                &next_op,
                NOW + 3
            )
            .unwrap()
            .guided
            .unwrap(),
        next
    );
    let plan_op = uuid::Uuid::new_v4().to_string();
    let plan = journal
        .create_action_from_guided(
            &first.id,
            first.revision,
            &plan_op,
            "A fictional personally chosen finite step.",
            NOW + 4,
        )
        .unwrap();
    assert!(plan.session_id.is_none());
    assert_eq!(plan.guided_exercise_id.as_deref(), Some(first.id.as_str()));
    assert!(plan.outcome.is_none() && !plan.reminder_enabled);
    assert_eq!(
        journal.create_action_from_guided(
            &first.id,
            first.revision,
            &plan_op,
            "Changed retry text.",
            NOW + 5
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        journal
            .create_action_from_guided(&first.id, first.revision, &plan_op, &plan.step, NOW + 5)
            .unwrap(),
        plan
    );
    assert_eq!(
        journal
            .cbt_practice_attempts(&created.practice.id)
            .unwrap()
            .len(),
        4
    );
    let mut reviewed = plan.clone();
    reviewed.outcome = Some(CbtOutcome::NotYet);
    reviewed.observation = "A fictional observation.".into();
    journal.save_cbt_action_plan(reviewed, NOW + 6).unwrap();
    assert_eq!(journal.guided_exercise(&first.id).unwrap(), first);
    journal
        .trash_guided_exercise(&first.id, first.revision, NOW + 7)
        .unwrap();
    journal
        .permanently_delete_guided_exercise(&first.id)
        .unwrap();
    assert_eq!(
        journal
            .cbt_practice_attempts(&created.practice.id)
            .unwrap()
            .len(),
        3
    );
    assert!(journal.cbt_action_plan(&plan.id).is_ok());
}

#[test]
fn guided_evidence_uses_template_labels_and_transitive_permissions_without_inventing_actions() {
    let (_folder, journal) = journal();
    let entry = journal
        .save(Entry::draft("2026-11-01", Slot::Morning))
        .unwrap();
    let mut reflection =
        GuidedExercise::new("2026-12-02", "act.values-action.v1", Some(&entry.id)).unwrap();
    // Deliberate multilingual synthetic fixture.
    reflection.answers.insert(
        "value".into(),
        "Fixture: prendre soin des autres 日本語".into(),
    );
    let reflection = journal.save_guided_exercise(reflection, NOW).unwrap();
    let plan = journal
        .create_action_from_guided(
            &reflection.id,
            reflection.revision,
            &uuid::Uuid::new_v4().to_string(),
            "A fictional small step.",
            NOW + 1,
        )
        .unwrap();
    let evidence = journal.cbt_evidence("2026-12-01", "2026-12-03").unwrap();
    assert_eq!(evidence.started, 1);
    assert_eq!(evidence.completed, 0);
    assert!(evidence.worksheets.is_empty());
    assert_eq!(evidence.guided[0].template_id, "act.values-action.v1");
    assert!(evidence.guided[0].excerpt.contains("prendre soin"));
    assert_eq!(evidence.plans.len(), 1);
    assert_eq!(
        evidence.plans[0].guided_exercise_id.as_deref(),
        Some(reflection.id.as_str())
    );
    // A linked plan keeps an ACT-aware label even when its parent is outside the viewed week.
    let mut later =
        journal_core::CbtActionPlan::new("2026-12-20", journal_core::CbtPlanKind::Activation, None);
    later.guided_exercise_id = Some(reflection.id.clone());
    later.step = "Another fictional finite step.".into();
    journal.save_cbt_action_plan(later, NOW + 2).unwrap();
    let review = journal.generate_weekly_summary("2026-12-20").unwrap();
    assert!(
        review
            .summary
            .as_ref()
            .unwrap()
            .contains("Exercise records on chosen dates")
    );
    assert!(
        !review
            .summary
            .as_ref()
            .unwrap()
            .contains("CBT records on chosen dates")
    );
    let mut excluded = entry;
    excluded.include_in_insights = false;
    journal.save(excluded).unwrap();
    let hidden = journal.cbt_evidence("2026-12-01", "2026-12-03").unwrap();
    assert!(hidden.guided.is_empty() && hidden.plans.is_empty());
    assert_eq!(journal.guided_exercise(&reflection.id).unwrap(), reflection);
    assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
}

#[test]
fn all_guided_records_history_trash_and_typed_attempts_recover_encrypted_offline() {
    let (folder, mut journal) = journal();
    for template in &guided_catalog().templates {
        let mut reflection = new("2026-12-02", &template.id);
        // Deliberate multilingual synthetic fixture.
        reflection.answers.insert(
            reflection.step.clone(),
            "Fixture: un autre essai 日本語".into(),
        );
        let first = journal.save_guided_exercise(reflection, NOW).unwrap();
        let mut edited = first.clone();
        edited
            .answers
            .insert(edited.step.clone(), "A fictional correction.".into());
        let edited = journal.save_guided_exercise(edited, NOW + 1).unwrap();
        if template.exercise == CbtExercise::ActAcceptance {
            journal
                .trash_guided_exercise(&edited.id, edited.revision, NOW + 2)
                .unwrap();
        }
    }
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional ACT target.".into(),
                date: "2026-12-03".into(),
                exercise: CbtExercise::ActDefusion,
                analysis: None,
            },
            NOW + 3,
        )
        .unwrap();
    let guide = created.attempt.guided.unwrap();
    journal
        .create_action_from_guided(
            &guide.id,
            guide.revision,
            &uuid::Uuid::new_v4().to_string(),
            "A fictional chosen step.",
            NOW + 4,
        )
        .unwrap();
    let before = journal.guided_exercises().unwrap();
    let trash = journal.guided_trash().unwrap();
    let attempts = journal.cbt_practice_attempts(&created.practice.id).unwrap();
    let backup_dir = folder.path().join("backups");
    fs::create_dir(&backup_dir).unwrap();
    let backup = journal.backup_to(&backup_dir, PASSPHRASE, NOW + 5).unwrap();
    let mut restored = Journal::open(&folder.path().join("restored.sqlite")).unwrap();
    restored.restore_from(&backup.path, PASSPHRASE).unwrap();
    assert_eq!(restored.guided_exercises().unwrap(), before);
    assert_eq!(restored.guided_trash().unwrap(), trash);
    assert_eq!(
        serde_json::to_value(
            restored
                .cbt_practice_attempts(&created.practice.id)
                .unwrap()
        )
        .unwrap(),
        serde_json::to_value(attempts).unwrap()
    );
    for exercise in &before {
        assert_eq!(
            restored.guided_exercise_history(&exercise.id).unwrap(),
            journal.guided_exercise_history(&exercise.id).unwrap()
        );
    }
    // Restore into the original journal exercises the same public boundary as native recovery.
    journal.restore_from(&backup.path, PASSPHRASE).unwrap();
    assert_eq!(journal.guided_exercises().unwrap(), before);
}

#[test]
fn invalid_guided_backups_refuse_replacement_without_losing_acknowledged_records() {
    let folder = tempfile::tempdir().unwrap();
    let original_path = folder.path().join("source.sqlite");
    let source = Journal::open(&original_path).unwrap();
    let session = source
        .save_cbt_session(CbtSession::thought_record("2026-12-01", None), NOW)
        .unwrap();
    let created = source
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: "A fictional target.".into(),
                date: "2026-12-02".into(),
                exercise: CbtExercise::ActDefusion,
                analysis: None,
            },
            NOW,
        )
        .unwrap();
    let guided = created.attempt.guided.unwrap();
    source
        .create_action_from_guided(
            &guided.id,
            guided.revision,
            &uuid::Uuid::new_v4().to_string(),
            "A fictional confirmed action.",
            NOW + 1,
        )
        .unwrap();
    drop(source);
    let live_path = folder.path().join("live.sqlite");
    let mut live = Journal::open(&live_path).unwrap();
    let saved = live
        .save_guided_exercise(new("2026-12-03", "act.values-action.v1"), NOW)
        .unwrap();
    for (index, sql) in [
        "UPDATE guided_exercises SET payload=json_set(payload,'$.templateId','act.defusion.v999')".to_string(),
        "UPDATE guided_exercises SET payload=json_set(payload,'$.answers.assignedValue','An invented answer')".into(),
        "UPDATE guided_exercise_history SET payload=json_set(payload,'$.step','unknown')".into(),
        format!("UPDATE cbt_practice_links SET session_id='{}' WHERE guided_id IS NOT NULL", session.id),
        "UPDATE cbt_practice_operations SET exercise='actAcceptance' WHERE exercise='actDefusion'".into(),
        format!("UPDATE cbt_practice_links SET guided_id='{}' WHERE guided_id IS NOT NULL", uuid::Uuid::new_v4()),
        "UPDATE guided_plan_operations SET request_fingerprint='0000000000000000000000000000000000000000000000000000000000000000'".into(),
        "INSERT INTO cbt_practice_creation_ids(operation_id) VALUES('not-a-valid-uuid')".into(),
        "DELETE FROM cbt_practice_creation_ids WHERE operation_id IN (SELECT operation_id FROM cbt_practice_paths)".into(),
    ].into_iter().enumerate() {
        let bad_path = folder.path().join(format!("bad-{index}.sqlite")); fs::copy(&original_path, &bad_path).unwrap();
        let connection = rusqlite::Connection::open(&bad_path).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=OFF; PRAGMA ignore_check_constraints=ON;").unwrap();
        connection.execute_batch(&sql).unwrap();
        let mut image = connection.serialize("main").unwrap().to_vec(); image[18]=1; image[19]=1;
        let backup = folder.path().join(format!("bad-{index}.ttd.age"));
        fs::write(&backup, common::encrypt_quickly(&common::backup_plaintext(&image), PASSPHRASE)).unwrap();
        let before = fs::read(&live_path).unwrap();
        assert_eq!(live.restore_from(&backup, PASSPHRASE), Err(Error::Restore), "invalid variant {index}");
        assert_eq!(live.guided_exercise(&saved.id).unwrap(), saved);
        assert_eq!(live.guided_exercise_history(&saved.id).unwrap(), vec![saved.clone()]);
        assert_eq!(fs::read(&live_path).unwrap(), before);
    }
}

#[test]
fn act_source_freshness_and_generated_history_scrubbing_preserve_authored_values_and_answers() {
    use journal_core::{
        CbtApproach, CbtCycle, CbtHypothesis, CbtHypothesisKind, CbtQuote, CbtRetainedAnalysis,
        CbtSourceField, CbtSourceSelection,
    };
    let (_folder, journal) = journal();
    let mut entry = Entry::draft("2026-12-01", Slot::Morning);
    entry.document =
        common::document("A fictional worry keeps returning while I choose what to do.");
    let entry = journal.save(entry).unwrap();
    let manifest = journal
        .cbt_source_manifest(&[CbtSourceSelection {
            entry_id: entry.id.clone(),
            revision: entry.revision,
            field: CbtSourceField::Writing,
        }])
        .unwrap();
    let quote = CbtQuote {
        source: "source-1".into(),
        quote: "A fictional worry keeps returning".into(),
    };
    let hypothesis = CbtHypothesis {
        kind: CbtHypothesisKind::ActExperience,
        recurring: false,
        evidence: vec![quote.clone()],
        qualifying: vec![],
        cycle: CbtCycle {
            thought: Some(quote),
            ..CbtCycle::default()
        },
        exercises: vec![CbtExercise::ActDefusion],
    };
    assert!(hypothesis.validate_approach(CbtApproach::Cbt).is_err());
    let analysis = CbtRetainedAnalysis::from_manifest_with_approach(
        "synthetic-model",
        "synthetic-act-prompt",
        "synthetic-act-schema",
        hypothesis,
        &manifest,
        CbtApproach::Act,
    )
    .unwrap();
    let target = analysis.hypothesis.target().to_string();
    assert!(matches!(
        journal.create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target: target.clone(),
                date: "2026-12-02".into(),
                exercise: CbtExercise::ThoughtRecord,
                analysis: Some(analysis.clone())
            },
            NOW
        ),
        Err(Error::Cbt)
    ));
    assert!(journal.cbt_practices().unwrap().is_empty());
    assert!(journal.cbt_sessions().unwrap().is_empty());
    // The person's explicit alternative remains within ACT; it does not become an extra model proposal.
    let created = journal
        .create_cbt_practice(
            CbtPracticeStart {
                operation_id: uuid::Uuid::new_v4().to_string(),
                target,
                date: "2026-12-02".into(),
                exercise: CbtExercise::ActValuesAction,
                analysis: Some(analysis),
            },
            NOW,
        )
        .unwrap();
    assert_eq!(
        created
            .practice
            .analysis
            .as_ref()
            .unwrap()
            .hypothesis
            .exercises,
        vec![CbtExercise::ActDefusion]
    );
    let mut guide = created.attempt.guided.unwrap();
    assert_eq!(guide.answers.get("value").unwrap(), "");
    // Deliberate multilingual synthetic fixture.
    guide.answers.insert(
        "value".into(),
        "Fixture: prendre soin de mes proches 日本語".into(),
    );
    let guide = journal.save_guided_exercise(guide, NOW + 1).unwrap();
    let mut changed = entry.clone();
    changed.document = common::document("A later fictional source revision.");
    let changed = journal.save(changed).unwrap();
    assert!(
        journal
            .cbt_practice(&created.practice.id)
            .unwrap()
            .analysis
            .is_none()
    );
    assert_eq!(journal.guided_exercise(&guide.id).unwrap(), guide);
    journal
        .trash(&changed.id, changed.revision, NOW + 2)
        .unwrap();
    journal.permanently_delete(&changed.id).unwrap();
    for old in journal.cbt_practice_history(&created.practice.id).unwrap() {
        assert!(old.analysis.is_none());
        assert!(old.target.is_empty());
    }
    assert_eq!(journal.guided_exercise(&guide.id).unwrap(), guide);
    assert_eq!(
        journal.guided_exercise_history(&guide.id).unwrap().last(),
        Some(&guide)
    );
}

#[test]
fn removed_path_creation_ids_survive_deletion_expiry_and_recovery_without_resurrection() {
    for expired in [false, true] {
        let (folder, journal) = journal();
        let start = CbtPracticeStart {
            operation_id: uuid::Uuid::new_v4().to_string(),
            target: "A fictional private target that must leave the deleted path.".into(),
            date: "2026-12-03".into(),
            exercise: CbtExercise::ActValuesAction,
            analysis: None,
        };
        let created = journal.create_cbt_practice(start.clone(), NOW).unwrap();
        let guide = created.attempt.guided.unwrap();
        journal
            .trash_cbt_practice(&created.practice.id, created.practice.revision, NOW + 1)
            .unwrap();
        if expired {
            journal.purge_expired(NOW + 1 + 30 * 86_400).unwrap();
        } else {
            journal
                .permanently_delete_cbt_practice(&created.practice.id)
                .unwrap();
        }
        assert_eq!(journal.guided_exercise(&guide.id).unwrap(), guide);
        assert!(journal.cbt_practices().unwrap().is_empty());
        let before = journal.guided_exercises().unwrap();
        assert!(matches!(
            journal.create_cbt_practice(start.clone(), NOW + 2),
            Err(Error::NotFound)
        ));
        let mut changed = start.clone();
        changed.target = "A changed retry target.".into();
        changed.date = "2026-12-04".into();
        changed.exercise = CbtExercise::ActDefusion;
        assert!(matches!(
            journal.create_cbt_practice(changed.clone(), NOW + 3),
            Err(Error::NotFound)
        ));
        assert!(matches!(
            journal.create_cbt_practice_attempt(
                &created.practice.id,
                created.practice.revision,
                &start.date,
                start.exercise,
                &start.operation_id,
                NOW + 3
            ),
            Err(Error::NotFound)
        ));
        assert!(matches!(
            journal.create_cbt_practice_attempt(
                &created.practice.id,
                created.practice.revision,
                &changed.date,
                changed.exercise,
                &changed.operation_id,
                NOW + 3
            ),
            Err(Error::NotFound)
        ));
        assert_eq!(journal.guided_exercises().unwrap(), before);
        assert_eq!(
            journal
                .cbt_practice_attempts(&created.practice.id)
                .unwrap_err(),
            Error::NotFound
        );
        // Independent authored exercise deletion leaves only non-content retry identities.
        journal
            .trash_guided_exercise(&guide.id, guide.revision, NOW + 4)
            .unwrap();
        journal
            .permanently_delete_guided_exercise(&guide.id)
            .unwrap();
        assert!(!journal.holds_cbt_records().unwrap());
        let backups = folder.path().join("backups");
        fs::create_dir(&backups).unwrap();
        let backup = journal.backup_to(&backups, PASSPHRASE, NOW + 5).unwrap();
        let plaintext = common::decrypt(&backup.path, PASSPHRASE);
        assert!(!String::from_utf8_lossy(&plaintext).contains(&start.target));
        let mut restored = Journal::open(&folder.path().join("restored.sqlite")).unwrap();
        restored.restore_from(&backup.path, PASSPHRASE).unwrap();
        assert!(!restored.holds_cbt_records().unwrap());
        assert!(matches!(
            restored.create_cbt_practice(start, NOW + 6),
            Err(Error::NotFound)
        ));
        assert!(matches!(
            restored.create_cbt_practice(changed, NOW + 7),
            Err(Error::NotFound)
        ));
        assert!(restored.cbt_practices().unwrap().is_empty());
        assert!(restored.guided_exercises().unwrap().is_empty());
    }
}
