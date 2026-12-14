#![allow(clippy::unwrap_used, reason = "synthetic public journal fixtures")]
#[path = "../../common/mod.rs"]
mod common;
use journal_core::{Entry, Journal, PatternGrouping, PatternRange, PatternRequest, Slot};

fn periods() -> PatternRequest {
    PatternRequest {
        grouping: PatternGrouping::Periods {
            first: PatternRange {
                from: "2026-10-01".into(),
                to: "2026-10-14".into(),
            },
            second: PatternRange {
                from: "2026-11-01".into(),
                to: "2026-11-14".into(),
            },
        },
        keyword: None,
        goal: None,
    }
}

#[test]
fn comparisons_require_fourteen_recorded_dates_for_each_metric_and_slot_without_changing_sources() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    for (month, energy, mood) in [(10, 2, 4), (11, 8, 6)] {
        for day in 1..=14 {
            let mut entry = Entry::draft(&format!("2026-{month:02}-{day:02}"), Slot::Morning);
            entry.energy = Some(energy);
            entry.mood = if month == 10 && day == 14 {
                None
            } else {
                Some(mood)
            };
            journal.save(entry).unwrap();
        }
        let mut evening = Entry::draft(&format!("2026-{month:02}-01"), Slot::Evening);
        evening.energy = Some(5);
        journal.save(evening).unwrap();
    }
    let before = journal.list().unwrap();
    let report = journal.personal_patterns(&periods(), common::NOW).unwrap();
    let value = serde_json::to_value(report).unwrap();
    let rows = value["differences"].as_array().unwrap();
    let morning_energy = rows
        .iter()
        .find(|r| r["slot"] == "morning" && r["metric"] == "energy")
        .unwrap();
    assert_eq!(morning_energy["difference"], 6.0);
    assert_eq!(morning_energy["firstDates"], 14);
    let morning_mood = rows
        .iter()
        .find(|r| r["slot"] == "morning" && r["metric"] == "mood")
        .unwrap();
    assert_eq!(morning_mood["firstDates"], 13);
    assert!(morning_mood["difference"].is_null());
    assert!(
        rows.iter()
            .filter(|r| r["slot"] == "evening")
            .all(|r| r["difference"].is_null())
    );
    assert_eq!(value["minimumRecordedDays"], 14);
    assert_eq!(journal.list().unwrap(), before);
}

#[test]
fn activity_groups_count_each_entry_once_and_recheck_insight_permission() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut first = None;
    for day in 1..=28 {
        let mut entry = Entry::draft(&format!("2026-11-{day:02}"), Slot::Morning);
        entry.energy = Some(if day <= 14 { 2 } else { 8 });
        if day <= 14 {
            for _ in 0..2 {
                entry.actions.push(journal_core::Action {
                    id: uuid::Uuid::new_v4().to_string(),
                    text: "Synthetic fictional walk".into(),
                    category: "walking".into(),
                });
            }
        }
        let entry = journal.save(entry).unwrap();
        if day == 1 {
            first = Some(entry);
        }
    }
    let request = PatternRequest {
        grouping: PatternGrouping::Activity {
            range: PatternRange {
                from: "2026-11-01".into(),
                to: "2026-11-28".into(),
            },
            category: "walking".into(),
        },
        keyword: None,
        goal: None,
    };
    let before = journal.personal_patterns(&request, common::NOW).unwrap();
    assert_eq!(before.groups[0].slots[0].entries, 14);
    assert_eq!(before.groups[0].slots[0].actions, 28);
    let row = before
        .differences
        .iter()
        .find(|r| r.slot == Slot::Morning && r.metric == journal_core::PatternMetric::Energy)
        .unwrap();
    assert_eq!(row.difference, Some(6.0));
    let mut excluded = first.unwrap();
    excluded.include_in_insights = false;
    journal.save(excluded).unwrap();
    let after = journal.personal_patterns(&request, common::NOW).unwrap();
    assert_ne!(before.source_fingerprint, after.source_fingerprint);
    assert_eq!(after.groups[0].slots[0].entries, 13);
    assert!(
        after
            .differences
            .iter()
            .find(|r| r.slot == Slot::Morning && r.metric == journal_core::PatternMetric::Energy)
            .unwrap()
            .difference
            .is_none()
    );
}

#[test]
fn keyword_comparisons_reuse_word_denominators_without_creating_saved_runs() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    for (month, text) in [
        (10, "garden quiet"),
        (
            11,
            "garden garden quiet calm rest read walk breathe write listen",
        ),
    ] {
        for day in 1..=14 {
            let mut entry = Entry::draft(&format!("2026-{month:02}-{day:02}"), Slot::Morning);
            entry.document = common::document(text);
            journal.save(entry).unwrap();
        }
    }
    let library = journal
        .save_keyword(journal_core::Keyword::new("garden"), 0)
        .unwrap();
    let keyword = &library.keywords[0];
    let mut request = periods();
    request.keyword = Some(journal_core::PatternKeywordSelection {
        id: keyword.id.clone(),
        revision: keyword.revision,
        method: journal_core::KeywordMethod::Exact,
    });
    let report =
        serde_json::to_value(journal.personal_patterns(&request, common::NOW).unwrap()).unwrap();
    let first = &report["groups"][0]["slots"][0]["keyword"];
    let second = &report["groups"][1]["slots"][0]["keyword"];
    assert_eq!(
        (
            first["counts"]["occurrences"].as_u64(),
            second["counts"]["occurrences"].as_u64()
        ),
        (Some(14), Some(28))
    );
    assert_eq!(
        (
            first["counts"]["perThousand"].as_f64(),
            second["counts"]["perThousand"].as_f64()
        ),
        (Some(500.0), Some(200.0))
    );
    let difference = report["differences"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["metric"] == "keywordRate" && r["slot"] == "morning")
        .unwrap();
    assert_eq!(difference["difference"], -300.0);
    let after = journal.keyword_library().unwrap();
    assert_eq!(after.revision, library.revision);
    assert_eq!(after.runs.len(), 0);
    assert_eq!(report["keyword"]["revision"], keyword.revision);
}

#[test]
fn explicit_goal_snapshots_keep_the_actual_rolling_window_and_hidden_goals_are_refused() {
    use journal_core::{
        GoalChange, GoalDefinition, GoalEventInput, GoalEventKind, GoalMode, PatternSelection,
    };
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut definition = GoalDefinition::new("Synthetic chosen goal", "2026-10-01T10:00", "UTC");
    definition.mode = GoalMode::Reduce;
    let goal = journal
        .change_goal(
            GoalChange::Save {
                definition,
                revision: 0,
            },
            common::NOW,
        )
        .unwrap();
    let event = GoalEventInput::new(GoalEventKind::Occurrence, "2026-11-12T10:00");
    let goal = journal
        .change_goal(
            GoalChange::Record {
                goal_id: goal.definition.id.clone(),
                revision: goal.revision,
                event,
                confirmed_lapse: false,
            },
            common::NOW,
        )
        .unwrap();
    let mut request = periods();
    assert!(serde_json::to_value(journal.personal_patterns(&request, common::NOW).unwrap()).unwrap()["groups"][1]["goal"].is_null());
    request.goal = Some(PatternSelection {
        id: goal.definition.id.clone(),
        revision: goal.revision,
    });
    let report =
        serde_json::to_value(journal.personal_patterns(&request, common::NOW).unwrap()).unwrap();
    assert_eq!(report["groups"][1]["goal"]["windowFrom"], "2026-11-08");
    assert_eq!(report["groups"][1]["goal"]["windowTo"], "2026-11-14");
    assert_eq!(report["groups"][1]["goal"]["reported"], 1);
    assert_eq!(journal.goals().unwrap()[0], goal);
    let mut hidden = goal.definition.clone();
    hidden.visibility.goals = false;
    let hidden = journal
        .change_goal(
            GoalChange::Save {
                definition: hidden,
                revision: goal.revision,
            },
            common::NOW,
        )
        .unwrap();
    request.goal = Some(PatternSelection {
        id: hidden.definition.id,
        revision: hidden.revision,
    });
    assert!(journal.personal_patterns(&request, common::NOW).is_err());
}

#[test]
fn missing_follow_up_and_no_longer_relevant_remain_distinct_from_explicit_outcomes() {
    use journal_core::{CbtActionPlan, CbtOutcome, CbtPlanKind};
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut plans = Vec::new();
    for outcome in [
        None,
        Some(CbtOutcome::Done),
        Some(CbtOutcome::Partly),
        Some(CbtOutcome::NotYet),
        Some(CbtOutcome::NoLongerRelevant),
    ] {
        let mut plan = CbtActionPlan::new("2026-10-10", CbtPlanKind::Activation, None);
        plan.step = "Synthetic voluntary action".into();
        plan.outcome = outcome;
        plan.outcome_at = outcome.map(|_| common::NOW);
        plans.push(journal.save_cbt_action_plan(plan, common::NOW).unwrap());
    }
    let report =
        serde_json::to_value(journal.personal_patterns(&periods(), common::NOW).unwrap()).unwrap();
    assert_eq!(
        report["groups"][0]["outcomes"],
        serde_json::json!({"plans":5,"recordedDates":1,"done":1,"partly":1,"notYet":1,"noLongerRelevant":1,"unknown":1})
    );
    for plan in plans {
        assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
    }
}

#[test]
fn optional_choices_expose_current_visible_definitions_without_enabling_or_changing_them() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let keyword = journal_core::Keyword::new("Synthetic visible term");
    let first = journal.save_keyword(keyword, 0).unwrap();
    let mut hidden = journal_core::Keyword::new("Synthetic hidden term");
    hidden.hidden = true;
    let library = journal.save_keyword(hidden, first.revision).unwrap();
    let goal = journal
        .change_goal(
            journal_core::GoalChange::Save {
                definition: journal_core::GoalDefinition::new(
                    "Synthetic selectable goal",
                    "2026-10-01T10:00",
                    "UTC",
                ),
                revision: 0,
            },
            common::NOW,
        )
        .unwrap();
    let options = journal.personal_pattern_options().unwrap();
    assert_eq!(options.keywords.len(), 1);
    assert_eq!(options.keywords[0].id, first.keywords[0].id);
    assert_eq!(options.goals.len(), 1);
    assert_eq!(options.goals[0].id, goal.definition.id);
    assert_eq!(
        journal.keyword_library().unwrap().revision,
        library.revision
    );
    assert_eq!(journal.goals().unwrap()[0], goal);
}

#[test]
fn word_free_dates_cannot_qualify_a_lexical_difference_and_dictionary_changes_preserve_old_runs() {
    use journal_core::{
        Keyword, KeywordMethod, KeywordRequest, KeywordSelection, PatternKeywordSelection,
    };
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    for (month, text) in [(10, "garden"), (11, "gardens")] {
        for day in 1..=14 {
            let mut entry = Entry::draft(&format!("2026-{month:02}-{day:02}"), Slot::Morning);
            if !(month == 10 && day == 14) {
                entry.document = common::document(text);
            }
            journal.save(entry).unwrap();
        }
    }
    let mut definition = Keyword::new("garden");
    definition.forms = vec!["gardens".into()];
    let library = journal.save_keyword(definition, 0).unwrap();
    let keyword = &library.keywords[0];
    journal
        .analyse_keywords(
            &KeywordRequest {
                from: "2026-10-01".into(),
                to: "2026-10-14".into(),
                selection: KeywordSelection::Saved {
                    id: keyword.id.clone(),
                    method: KeywordMethod::Exact,
                },
            },
            common::NOW,
        )
        .unwrap();
    let before = journal.keyword_library().unwrap();
    let old = serde_json::to_value(&before.runs).unwrap();
    let mut request = periods();
    request.keyword = Some(PatternKeywordSelection {
        id: keyword.id.clone(),
        revision: keyword.revision,
        method: KeywordMethod::LexicalFamily,
    });
    let report = journal.personal_patterns(&request, common::NOW).unwrap();
    assert_eq!(
        report.groups[0].slots[0]
            .keyword
            .as_ref()
            .unwrap()
            .word_dates,
        13
    );
    assert!(
        report
            .differences
            .iter()
            .find(
                |r| r.metric == journal_core::PatternMetric::KeywordRate && r.slot == Slot::Morning
            )
            .unwrap()
            .difference
            .is_none()
    );
    assert_eq!(
        report.groups[1].slots[0]
            .keyword
            .as_ref()
            .unwrap()
            .counts
            .occurrences,
        14
    );
    let mut updated = keyword.clone();
    updated.forms.push("gardening".into());
    let changed = journal.save_keyword(updated, before.revision).unwrap();
    assert!(journal.personal_patterns(&request, common::NOW).is_err());
    request.keyword.as_mut().unwrap().revision = changed.keywords[0].revision;
    let latest = journal.personal_patterns(&request, common::NOW).unwrap();
    assert_ne!(latest.source_fingerprint, report.source_fingerprint);
    assert_eq!(
        serde_json::to_value(journal.keyword_library().unwrap().runs).unwrap(),
        old
    );
    let mut hidden = changed.keywords[0].clone();
    hidden.hidden = true;
    journal.save_keyword(hidden, changed.revision).unwrap();
    assert!(journal.personal_patterns(&request, common::NOW).is_err());
    assert!(
        journal
            .personal_pattern_options()
            .unwrap()
            .keywords
            .is_empty()
    );
}

#[test]
fn linked_plan_permissions_apply_even_when_its_journal_source_is_outside_the_comparison() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut source = journal
        .save(Entry::draft("2026-09-10", Slot::Morning))
        .unwrap();
    let mut plan =
        journal_core::CbtActionPlan::new("2026-10-10", journal_core::CbtPlanKind::Activation, None);
    plan.source_entry_id = Some(source.id.clone());
    plan.step = "Synthetic voluntary step".into();
    let plan = journal.save_cbt_action_plan(plan, common::NOW).unwrap();
    let before = journal.personal_patterns(&periods(), common::NOW).unwrap();
    assert_eq!(before.groups[0].outcomes.as_ref().unwrap().unknown, 1);
    source.include_in_insights = false;
    journal.save(source).unwrap();
    let after = journal.personal_patterns(&periods(), common::NOW).unwrap();
    assert_eq!(after.groups[0].outcomes.as_ref().unwrap().plans, 0);
    assert_ne!(after.source_fingerprint, before.source_fingerprint);
    assert_eq!(journal.cbt_action_plan(&plan.id).unwrap(), plan);
}

#[test]
fn invalid_or_overlapping_ranges_and_unrecognised_fields_are_refused() {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    for (from, to) in [
        ("0000-01-01", "2026-10-14"),
        ("2026-10-15", "2026-10-14"),
        ("0001-01-01", "2026-10-14"),
        ("2026-11-01", "2026-11-14"),
    ] {
        let mut request = periods();
        if let PatternGrouping::Periods { first, .. } = &mut request.grouping {
            first.from = from.into();
            first.to = to.into();
        }
        assert!(journal.personal_patterns(&request, common::NOW).is_err());
    }
    let mut value = serde_json::to_value(periods()).unwrap();
    value["sourceText"] = serde_json::json!("Synthetic injected command");
    assert!(serde_json::from_value::<PatternRequest>(value).is_err());
    assert!(journal.list().unwrap().is_empty());
}
