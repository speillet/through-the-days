#![allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
use journal_core::{Entry, Journal, KeywordRequest, KeywordSelection, Slot};
use serde_json::json;

fn writing(date: &str, slot: Slot, text: &str) -> Entry {
    let mut entry = Entry::draft(date, slot);
    entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]});
    entry
}

#[test]
fn exact_counts_keep_independent_denominators_coverage_and_original_utf16_offsets() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let mut candidate = writing(
        "2026-12-09",
        Slot::Morning,
        "🌿 Walk walk. I ruminated less.",
    );
    candidate.wins.push(journal_core::Win {
        id: uuid::Uuid::new_v4().to_string(),
        text: "walk private win words".into(),
        origin: "manual".into(),
        include_in_insights: false,
    });
    let first = journal.save(candidate).unwrap();
    journal
        .save(writing("2026-12-10", Slot::Evening, "A walk helps."))
        .unwrap();
    let mut excluded = writing("2026-12-10", Slot::Morning, "walk walk private words");
    excluded.include_in_insights = false;
    journal.save(excluded).unwrap();
    let report = journal
        .analyse_keywords(
            &KeywordRequest {
                from: "2026-12-04".into(),
                to: "2026-12-10".into(),
                selection: KeywordSelection::Text {
                    term: "walk".into(),
                    case_sensitive: false,
                },
            },
            1000,
        )
        .unwrap();
    assert_eq!(
        (
            report.counts.occurrences,
            report.counts.matching_entries,
            report.counts.matching_days,
            report.counts.words
        ),
        (3, 2, 2, 8)
    );
    assert_eq!(report.counts.per_thousand, Some(375.0));
    assert_eq!(
        (report.counts.recorded_days, report.counts.calendar_days),
        (2, 7)
    );
    let passage = report
        .matches
        .iter()
        .find(|item| item.entry_id == first.id)
        .unwrap();
    assert_eq!((passage.start_offset, passage.end_offset), (3, 7));
    assert_eq!(passage.quote, "Walk");
    assert_eq!(passage.entry_revision, first.revision);
    assert_eq!(passage.field, "writing");
}

#[test]
fn exact_rules_preserve_accents_combining_spelling_expansions_and_empty_denominators() {
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    journal
        .save(writing(
            "2026-12-10",
            Slot::Morning,
            "café cafe CAFÉ co-operate can't l’esprit 猫猫 ภาษา İ i e\u{301} é 𠀀𠀁",
        ))
        .unwrap();
    let analyse = |term: &str, sensitive: bool| {
        journal
            .analyse_keywords(
                &KeywordRequest {
                    from: "2026-12-10".into(),
                    to: "2026-12-10".into(),
                    selection: KeywordSelection::Text {
                        term: term.into(),
                        case_sensitive: sensitive,
                    },
                },
                1000,
            )
            .unwrap()
    };
    assert_eq!(analyse("café", false).counts.occurrences, 2);
    assert_eq!(analyse("cafe", false).counts.occurrences, 1);
    assert_eq!(analyse("CAFÉ", true).counts.occurrences, 1);
    assert_eq!(analyse("can", false).counts.occurrences, 0);
    assert_eq!(analyse("can't", false).counts.occurrences, 1);
    assert_eq!(analyse("猫", false).counts.occurrences, 2);
    assert_eq!(analyse("𠀀", false).counts.occurrences, 1);
    assert_eq!(analyse("i", false).counts.occurrences, 1);
    assert_eq!(analyse("é", false).counts.occurrences, 1);
    let empty = journal
        .analyse_keywords(
            &KeywordRequest {
                from: "2026-12-09".into(),
                to: "2026-12-09".into(),
                selection: KeywordSelection::Text {
                    term: "walk".into(),
                    case_sensitive: false,
                },
            },
            1000,
        )
        .unwrap();
    assert_eq!(empty.counts.per_thousand, None);
    assert_eq!(
        (
            empty.counts.words,
            empty.counts.recorded_days,
            empty.counts.calendar_days
        ),
        (0, 0, 1)
    );
}

#[test]
fn approved_families_and_changed_sources_create_distinct_runs_without_retained_passages() {
    use journal_core::{Keyword, KeywordMethod};
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let first = journal
        .save(writing(
            "2026-12-10",
            Slot::Morning,
            "Walk walking walked, walkway. Synthetic private sentence.",
        ))
        .unwrap();
    let mut definition = Keyword::new("walk");
    definition.forms = vec!["walking".into(), "walked".into()];
    let library = journal.save_keyword(definition.clone(), 0).unwrap();
    let date = first.date.clone();
    let request = |method| KeywordRequest {
        from: date.clone(),
        to: date.clone(),
        selection: KeywordSelection::Saved {
            id: definition.id.clone(),
            method,
        },
    };
    let exact = journal
        .analyse_keywords(&request(KeywordMethod::Exact), 1000)
        .unwrap();
    let family = journal
        .analyse_keywords(&request(KeywordMethod::LexicalFamily), 1001)
        .unwrap();
    assert_eq!(exact.counts.occurrences, 1);
    assert_eq!(family.counts.occurrences, 3);
    assert_eq!(family.run.as_ref().unwrap().terms.len(), 3);
    let mut changed = first;
    changed.document = writing(
        &changed.date,
        changed.slot,
        "A different synthetic passage.",
    )
    .document;
    journal.save(changed).unwrap();
    let current = journal
        .analyse_keywords(&request(KeywordMethod::LexicalFamily), 1002)
        .unwrap();
    assert_eq!(current.counts.occurrences, 0);
    assert_ne!(current.source_fingerprint, family.source_fingerprint);
    let retained = journal.keyword_library().unwrap();
    assert_eq!(retained.runs.len(), 3);
    assert!(retained.runs[0].counts.is_none());
    assert!(retained.runs[1].counts.is_none());
    assert!(retained.runs[2].counts.is_some());
    assert!(
        !serde_json::to_string(&retained)
            .unwrap()
            .contains("Synthetic private sentence")
    );
    let mut definition = library.keywords[0].clone();
    definition.forms.push("different".into());
    let edited = journal.save_keyword(definition, retained.revision).unwrap();
    let rescan = journal
        .analyse_keywords(&request(KeywordMethod::LexicalFamily), 1003)
        .unwrap();
    assert_eq!(rescan.counts.occurrences, 1);
    assert_eq!(
        rescan.run.unwrap().keyword_revision,
        edited.keywords[0].revision
    );
    assert_eq!(
        journal.keyword_library().unwrap().runs[1].keyword_revision,
        1
    );
}

#[test]
fn lexical_tag_suggestions_require_approval_and_refuse_changed_evidence() {
    use journal_core::{Keyword, KeywordMethod, Tag, TagChange};
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let first = journal
        .save(writing("2026-12-10", Slot::Morning, "A walk helped."))
        .unwrap();
    let tag = Tag::new("Reading");
    let tags = journal
        .change_tags(TagChange::Save { tag: tag.clone() }, 0)
        .unwrap();
    let mut definition = Keyword::new("walk");
    definition.tag_id = Some(tag.id.clone());
    journal.save_keyword(definition.clone(), 0).unwrap();
    let request = KeywordRequest {
        from: first.date.clone(),
        to: first.date.clone(),
        selection: KeywordSelection::Saved {
            id: definition.id.clone(),
            method: KeywordMethod::Exact,
        },
    };
    let report = journal.analyse_keywords(&request, 1000).unwrap();
    assert_eq!(report.suggestions.len(), 1);
    assert!(journal.tags().unwrap().annotations.is_empty());
    let mut changed = first;
    changed.title = "Synthetic edit".into();
    journal.save(changed.clone()).unwrap();
    assert_eq!(
        journal.approve_keyword_tag(&report.suggestions[0], tags.revision),
        Err(journal_core::Error::Conflict)
    );
    assert!(journal.tags().unwrap().annotations.is_empty());
    let fresh = journal.analyse_keywords(&request, 1001).unwrap();
    let approved = journal
        .approve_keyword_tag(&fresh.suggestions[0], tags.revision)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&approved.annotations[0]).unwrap()["origin"],
        "lexicalRule"
    );
    assert_eq!(
        approved.annotations[0]
            .provenance
            .as_ref()
            .unwrap()
            .entry_revision,
        2
    );
    assert!(
        !serde_json::to_string(&approved)
            .unwrap()
            .contains("A walk helped")
    );
    let current_library = journal.keyword_library().unwrap();
    journal
        .delete_keyword(&definition.id, current_library.revision)
        .unwrap();
    assert_eq!(journal.tags().unwrap().annotations.len(), 1);
}

#[test]
fn keyword_only_data_and_previous_tag_schema_recover_with_versioned_methods() {
    use journal_core::{Keyword, KeywordMethod};
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("journal.sqlite");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(include_str!("../../common/schema-v8.sql"))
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
    let keyword = Keyword::new("Synthetic purpose");
    journal.save_keyword(keyword.clone(), 0).unwrap();
    let request = KeywordRequest {
        from: "2026-12-10".into(),
        to: "2026-12-10".into(),
        selection: KeywordSelection::Saved {
            id: keyword.id.clone(),
            method: KeywordMethod::Exact,
        },
    };
    journal.analyse_keywords(&request, 1001).unwrap();
    assert!(journal.holds_keyword_records().unwrap());
    let original = journal.keyword_library().unwrap();
    let backup = journal.backup_to(&backups, phrase, 1002).unwrap();
    let mut restored = Journal::open(&folder.path().join("restored.sqlite")).unwrap();
    restored.restore_from(&backup.path, phrase).unwrap();
    assert_eq!(restored.keyword_library().unwrap(), original);
    let mut edited = original.keywords[0].clone();
    edited.forms.push("purposeful".into());
    restored.save_keyword(edited, original.revision).unwrap();
    let rescan = restored.analyse_keywords(&request, 1003).unwrap();
    assert_eq!(rescan.run.unwrap().keyword_revision, 2);
    assert_eq!(
        restored.keyword_library().unwrap().runs[0].keyword_revision,
        1
    );
}

#[test]
fn excluded_deleted_or_hidden_sources_never_publish_historical_counts() {
    use journal_core::{Keyword, KeywordMethod};
    let folder = tempfile::tempdir().unwrap();
    let journal = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let source = journal
        .save(writing("2026-12-10", Slot::Morning, "walk"))
        .unwrap();
    let keyword = Keyword::new("walk");
    journal.save_keyword(keyword.clone(), 0).unwrap();
    let request = KeywordRequest {
        from: source.date.clone(),
        to: source.date.clone(),
        selection: KeywordSelection::Saved {
            id: keyword.id.clone(),
            method: KeywordMethod::Exact,
        },
    };
    journal.analyse_keywords(&request, 1000).unwrap();
    let library = journal.keyword_library().unwrap();
    let mut hidden = library.keywords[0].clone();
    hidden.hidden = true;
    let hidden = journal.save_keyword(hidden, library.revision).unwrap();
    assert!(hidden.runs[0].counts.is_none());
    assert!(journal.keyword_library().unwrap().runs[0].counts.is_none());
    assert!(matches!(
        journal.analyse_keywords(&request, 1001),
        Err(journal_core::Error::NotFound)
    ));
    let mut shown = hidden.keywords[0].clone();
    shown.hidden = false;
    journal.save_keyword(shown, hidden.revision).unwrap();
    assert!(journal.keyword_library().unwrap().runs[0].counts.is_some());
    let mut excluded = source;
    excluded.include_in_insights = false;
    let excluded = journal.save(excluded).unwrap();
    assert!(journal.keyword_library().unwrap().runs[0].counts.is_none());
    journal
        .trash(&excluded.id, excluded.revision, 1002)
        .unwrap();
    journal.permanently_delete(&excluded.id).unwrap();
    assert!(journal.keyword_library().unwrap().runs[0].counts.is_none());
    let library = journal.keyword_library().unwrap();
    journal
        .delete_keyword(&keyword.id, library.revision)
        .unwrap();
    assert!(journal.keyword_library().unwrap().runs.is_empty());
}
