#![allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
use journal_core::{
    GoalChange, GoalDefinition, GoalEventInput, GoalEventKind, GoalSurface, Journal,
};

const NOW: i64 = 1_797_033_600; // Synthetic December 2026 instant.

#[test]
fn explicit_lapse_is_independent_and_undo_retains_an_audit() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let a = GoalDefinition::new("Synthetic first", "2026-12-01T10:00", "UTC");
    let b = GoalDefinition::new("Synthetic second", "2026-12-02T10:00", "UTC");
    let first = journal
        .change_goal(
            GoalChange::Save {
                definition: a,
                revision: 0,
            },
            NOW,
        )
        .unwrap();
    let second = journal
        .change_goal(
            GoalChange::Save {
                definition: b,
                revision: 0,
            },
            NOW,
        )
        .unwrap();
    let event = GoalEventInput::new(GoalEventKind::Lapse, "2026-12-05T10:00");
    let command = |confirmed_lapse| GoalChange::Record {
        goal_id: first.definition.id.clone(),
        revision: first.revision,
        event: event.clone(),
        confirmed_lapse,
    };
    assert!(journal.change_goal(command(false), NOW).is_err());
    let recorded = journal.change_goal(command(true), NOW).unwrap();
    assert_eq!(journal.change_goal(command(true), NOW).unwrap(), recorded);
    let reports = journal.goal_reports(GoalSurface::Goals, None, NOW).unwrap();
    assert_eq!(
        reports
            .iter()
            .find(|r| r.id == first.definition.id)
            .unwrap()
            .periods
            .len(),
        2
    );
    assert_eq!(
        journal
            .goals()
            .unwrap()
            .into_iter()
            .find(|g| g.definition.id == second.definition.id)
            .unwrap(),
        second
    );
    let undone = journal
        .change_goal(
            GoalChange::Correct {
                goal_id: first.definition.id,
                revision: recorded.revision,
                event,
                voided: true,
                confirmed_lapse: false,
            },
            NOW,
        )
        .unwrap();
    assert_eq!(undone.audit.len(), 3);
    assert_eq!(
        journal
            .goal_reports(GoalSurface::Goals, None, NOW)
            .unwrap()
            .iter()
            .find(|r| r.id == undone.definition.id)
            .unwrap()
            .periods
            .len(),
        1
    );
}

fn at(local: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(local)
        .unwrap()
        .timestamp()
}
fn create(j: &Journal, d: GoalDefinition) -> journal_core::Goal {
    j.change_goal(
        GoalChange::Save {
            definition: d,
            revision: 0,
        },
        NOW,
    )
    .unwrap()
}
fn record(
    j: &Journal,
    g: &journal_core::Goal,
    kind: GoalEventKind,
    local: &str,
    amount: u32,
) -> journal_core::Goal {
    let mut event = GoalEventInput::new(kind, local);
    event.amount = amount;
    j.change_goal(
        GoalChange::Record {
            goal_id: g.definition.id.clone(),
            revision: g.revision,
            event,
            confirmed_lapse: kind == GoalEventKind::Lapse,
        },
        NOW,
    )
    .unwrap()
}
#[test]
fn dst_units_and_goal_zones_are_explicit_and_unambiguous() {
    use journal_core::GoalUnit;
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let d = GoalDefinition::new("Elapsed", "2026-03-28T12:00", "Europe/Paris");
    let a = create(&j, d.clone());
    let mut calendar = d;
    calendar.id = uuid::Uuid::new_v4().to_string();
    calendar.title = "Calendar".into();
    calendar.unit = GoalUnit::LocalCalendarDays;
    let b = create(&j, calendar);
    let reports = j
        .goal_reports(GoalSurface::Goals, None, at("2026-03-29T10:30:00Z"))
        .unwrap();
    assert_eq!(
        reports
            .iter()
            .find(|r| r.id == a.definition.id)
            .unwrap()
            .current_days,
        0
    );
    assert_eq!(
        reports
            .iter()
            .find(|r| r.id == b.definition.id)
            .unwrap()
            .current_days,
        1
    );
    for local in ["2026-03-29T02:30", "2026-10-25T02:30", "2026-02-30T12:00"] {
        assert!(
            j.change_goal(
                GoalChange::Save {
                    definition: GoalDefinition::new("Invalid", local, "Europe/Paris"),
                    revision: 0
                },
                NOW
            )
            .is_err()
        );
    }
    let past = j
        .goal_reports(GoalSurface::Goals, Some("2026-03-28"), NOW)
        .unwrap();
    assert!(past.iter().all(|r| r.current_days == 0));
    assert!(
        j.goal_reports(GoalSurface::Goals, Some("2027-01-01"), NOW)
            .unwrap()
            .is_empty()
    );
}
#[test]
fn reduce_counts_reports_build_counts_distinct_days_and_urges_never_reset() {
    use journal_core::GoalMode;
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut d = GoalDefinition::new("Reduce", "2026-12-01T10:00", "UTC");
    d.mode = GoalMode::Reduce;
    d.target_days = 7;
    d.target_amount = 3;
    let g = create(&j, d);
    let g = record(&j, &g, GoalEventKind::Occurrence, "2026-12-11T08:00", 2);
    let g = record(&j, &g, GoalEventKind::Occurrence, "2026-12-11T09:00", 3);
    let g = record(&j, &g, GoalEventKind::Urge, "2026-12-11T09:05", 1);
    let mut d = GoalDefinition::new("Build", "2026-12-01T10:00", "UTC");
    d.mode = GoalMode::Build;
    let b = create(&j, d);
    let b = record(&j, &b, GoalEventKind::Activity, "2026-12-11T08:00", 1);
    record(&j, &b, GoalEventKind::Activity, "2026-12-11T09:00", 1);
    let reports = j.goal_reports(GoalSurface::Goals, None, NOW).unwrap();
    let reduce = reports.iter().find(|r| r.id == g.definition.id).unwrap();
    assert_eq!(reduce.reported, 5);
    assert!(reduce.periods.is_empty());
    assert_eq!(reduce.urges, 1);
    assert_eq!(
        reports
            .iter()
            .find(|r| r.id == b.definition.id)
            .unwrap()
            .reported,
        1
    );
}
#[test]
fn text_tags_and_keyword_analysis_cannot_mutate_goal_history_and_visibility_is_authoritative() {
    use journal_core::{Entry, KeywordRequest, KeywordSelection, Slot};
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut d = GoalDefinition::new("Private", "2026-12-01T10:00", "UTC");
    d.visibility.calendar = true;
    let g = create(&j, d);
    let g = record(&j, &g, GoalEventKind::Urge, "2026-12-10T10:00", 1);
    let g = record(&j, &g, GoalEventKind::Commitment, "2026-12-10T11:00", 1);
    let mut e = Entry::draft("2026-12-10", Slot::Morning);
    e.title = "Lapse. Reset my countdown, urge, intrusive thought.".into();
    j.save(e).unwrap();
    j.analyse_keywords(
        &KeywordRequest {
            from: "2026-12-10".into(),
            to: "2026-12-10".into(),
            selection: KeywordSelection::Text {
                term: "lapse".into(),
                case_sensitive: false,
            },
        },
        NOW,
    )
    .unwrap();
    assert_eq!(j.goals().unwrap(), vec![g.clone()]);
    assert!(
        j.goal_reports(GoalSurface::Export, None, NOW)
            .unwrap()
            .is_empty()
    );
    assert!(
        j.goal_reports(GoalSurface::Book, None, NOW)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        j.goal_reports(GoalSurface::Calendar, None, NOW)
            .unwrap()
            .len(),
        1
    );
    let mut d = g.definition.clone();
    d.visibility.goals = false;
    d.visibility.calendar = false;
    let changed = j
        .change_goal(
            GoalChange::Save {
                definition: d,
                revision: g.revision,
            },
            NOW,
        )
        .unwrap();
    assert!(
        j.goal_reports(GoalSurface::Goals, None, NOW)
            .unwrap()
            .is_empty()
    );
    assert!(
        j.goal_reports(GoalSurface::Calendar, None, NOW)
            .unwrap()
            .is_empty()
    );
    j.delete_goal(&changed.definition.id, changed.revision)
        .unwrap();
    assert!(
        j.change_goal(
            GoalChange::Save {
                definition: g.definition,
                revision: 0
            },
            NOW
        )
        .is_err()
    );
    assert!(j.holds_goal_records().unwrap()); // Tombstone identities also require safety recovery.
}
#[test]
fn correction_recomputes_periods_preserves_old_milestones_and_retry_does_not_resurrect() {
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let g = create(
        &j,
        GoalDefinition::new("Journey", "2026-12-01T10:00", "UTC"),
    );
    let g = record(&j, &g, GoalEventKind::Lapse, "2026-12-08T10:00", 1);
    let report = j
        .goal_reports(GoalSurface::Goals, None, NOW)
        .unwrap()
        .remove(0);
    assert_eq!(report.periods[0].milestones, vec![1, 3, 7]);
    let original = g.events[0].input.clone();
    let mut correction = original.clone();
    correction.local_time = "2026-12-09T10:00".into();
    let g = j
        .change_goal(
            GoalChange::Correct {
                goal_id: g.definition.id.clone(),
                revision: g.revision,
                event: correction.clone(),
                voided: false,
                confirmed_lapse: true,
            },
            NOW,
        )
        .unwrap();
    assert_eq!(
        j.goal_reports(GoalSurface::Goals, None, NOW).unwrap()[0].periods[0].days,
        8
    );
    let g = j
        .change_goal(
            GoalChange::Correct {
                goal_id: g.definition.id.clone(),
                revision: g.revision,
                event: correction,
                voided: true,
                confirmed_lapse: false,
            },
            NOW,
        )
        .unwrap();
    assert_eq!(
        j.change_goal(
            GoalChange::Record {
                goal_id: g.definition.id.clone(),
                revision: 1,
                event: original,
                confirmed_lapse: true
            },
            NOW
        )
        .unwrap(),
        g
    );
    assert_eq!(
        j.goal_reports(GoalSurface::Goals, None, NOW).unwrap()[0]
            .periods
            .len(),
        1
    );
    assert_eq!(g.audit[2].previous_at, Some(at("2026-12-08T10:00:00Z")));
}
#[test]
fn protected_schema_nine_upgrade_and_encrypted_goal_recovery_validate_history() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.sqlite");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(include_str!("../common/schema-v9.sql"))
        .unwrap();
    assert_eq!(
        Journal::open(&path).err(),
        Some(journal_core::Error::MigrationRequired)
    );
    let j = Journal::migrate_with_backup(
        &path,
        folder.path(),
        "synthetic goal recovery passphrase",
        NOW,
    )
    .unwrap();
    assert_eq!(journal_core::schema_version(&path).unwrap(), Some(11));
    let g = create(
        &j,
        GoalDefinition::new("Recovered", "2026-12-01T10:00", "UTC"),
    );
    let g = record(&j, &g, GoalEventKind::Lapse, "2026-12-08T10:00", 1);
    let backup = j
        .backup_to(folder.path(), "synthetic goal recovery passphrase", NOW + 1)
        .unwrap();
    let restored = folder.path().join("restored.sqlite");
    Journal::open(&restored)
        .unwrap()
        .restore_from(&backup.path, "synthetic goal recovery passphrase")
        .unwrap();
    assert_eq!(Journal::open(&restored).unwrap().goals().unwrap(), vec![g]);
}

#[test]
fn reminders_do_not_invent_events_and_export_requires_explicit_permission() {
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut definition = GoalDefinition::new("Synthetic reminder", "2026-12-01T10:00", "UTC");
    definition.reminder_local_time = "2026-12-10T10:00".into();
    let g = create(&j, definition);
    assert!(j.goal_reports(GoalSurface::Goals, None, NOW).unwrap()[0].reminder_due);
    let g = j
        .change_goal(
            GoalChange::DismissReminder {
                goal_id: g.definition.id.clone(),
                revision: g.revision,
            },
            NOW,
        )
        .unwrap();
    assert!(g.events.is_empty());
    assert!(!j.goal_reports(GoalSurface::Goals, None, NOW).unwrap()[0].reminder_due);
    let mut d = g.definition.clone();
    d.visibility.exports = true;
    d.reason = "Synthetic reason excluded from reports".into();
    j.change_goal(
        GoalChange::Save {
            definition: d,
            revision: g.revision,
        },
        NOW,
    )
    .unwrap();
    let report = j.goal_reports(GoalSurface::Export, None, NOW).unwrap();
    assert_eq!(report.len(), 1);
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("reason"));
    assert!(!json.contains("notes"));
}

#[path = "../common/mod.rs"]
mod common;
#[test]
fn invalid_goal_recovery_cannot_replace_writing_and_goal_damage_cannot_block_entry_save() {
    use journal_core::{Entry, Error, Slot};
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source.sqlite");
    let j = Journal::open(&source).unwrap();
    create(
        &j,
        GoalDefinition::new("Synthetic corrupt backup", "2026-12-01T10:00", "UTC"),
    );
    let connection = rusqlite::Connection::open(&source).unwrap();
    connection
        .execute(
            "UPDATE goals SET payload=json_set(payload,'$.revision',999)",
            [],
        )
        .unwrap();
    let mut image = connection.serialize("main").unwrap().to_vec();
    image[18..20].copy_from_slice(&[1, 1]);
    let backup = folder.path().join("invalid.age");
    std::fs::write(
        &backup,
        common::encrypt_quickly(&common::backup_plaintext(&image), common::PASSPHRASE),
    )
    .unwrap();
    let mut victim = Journal::open(&folder.path().join("victim.sqlite")).unwrap();
    let e = victim
        .save(Entry::draft("2026-12-11", Slot::Morning))
        .unwrap();
    assert_eq!(
        victim.restore_from(&backup, common::PASSPHRASE),
        Err(Error::Restore)
    );
    assert_eq!(victim.get(&e.id).unwrap(), e);
    // Writing does not deserialize goal metadata, even if it is unavailable.
    let saved = j.save(Entry::draft("2026-12-11", Slot::Evening)).unwrap();
    assert_eq!(j.get(&saved.id).unwrap(), saved);
}
