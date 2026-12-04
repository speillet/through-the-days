//! terminal-journal — Complete check-in in the terminal / Gentle view and Completing an entry:
//! the shared fixture of the desktop's display rules.
//!
//! The fixture holds what each rule gives for a set of inputs. This test checks the terminal's
//! `rules` against it; the desktop's `terminal-rules.test.ts` checks the desktop's TypeScript
//! rules against the same file. Run with `TTD_UPDATE_RULES_FIXTURES=1` to write the fixture again
//! from the terminal's rules.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use journal_core::{Depth, Entry, Preferences, Slot};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use through_the_days_terminal::rules::{
    DESKTOP_HIDDEN_SCORES, completion_explanation, depth_duration, depth_label, next_depth,
    status_label, visibility,
};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rules.json")
}

fn paragraph(text: &str) -> Value {
    json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": text}]}
    ]})
}

/// The entries of the completion cases: their writing, mood and energy, or no entry.
fn completion_entries() -> Vec<Value> {
    vec![
        Value::Null,
        json!({"document": {"type": "doc", "content": [{"type": "paragraph"}]}, "mood": null, "energy": null}),
        // Only spaces, a no-break space, an ideographic space and a line break: no writing.
        json!({"document": {"type": "doc", "content": [{"type": "paragraph", "content": [
            {"type": "text", "text": " \u{a0}\u{3000}"}, {"type": "hardBreak"}
        ]}]}, "mood": 3, "energy": null}),
        json!({"document": paragraph("Coffee."), "mood": null, "energy": 2}),
        json!({"document": paragraph("Coffee."), "mood": 0, "energy": null}),
        json!({"document": {"type": "doc", "content": [{"type": "bulletList", "content": [
            {"type": "listItem", "content": [{"type": "paragraph", "content": [{"type": "text", "text": "x"}]}]}
        ]}]}, "mood": 0, "energy": 0}),
        // Both scores recorded and no writing: hidden scores need no note.
        json!({"document": {"type": "doc", "content": [{"type": "paragraph"}]}, "mood": 4, "energy": 5}),
    ]
}

fn entry_from(case: &Value) -> Option<Entry> {
    if case.is_null() {
        return None;
    }
    let mut entry = Entry::draft("2026-12-03", Slot::Morning);
    entry.document = case["document"].clone();
    entry.mood = case["mood"]
        .as_i64()
        .map(|score| i32::try_from(score).unwrap());
    entry.energy = case["energy"]
        .as_i64()
        .map(|score| i32::try_from(score).unwrap());
    Some(entry)
}

/// What the terminal's rules give for every input of the fixture.
fn expected() -> Value {
    let mut visibilities = Vec::new();
    for gentle in [false, true] {
        for show_scores in [false, true] {
            for show_durations in [false, true] {
                let preferences = Preferences {
                    gentle,
                    show_scores,
                    show_durations,
                    ..Preferences::default()
                };
                let shown = visibility(&preferences);
                visibilities.push(json!({
                    "preferences": {"gentle": gentle, "showScores": show_scores, "showDurations": show_durations},
                    "visibility": {"scores": shown.scores, "durations": shown.durations, "completionPrompts": shown.completion_prompts},
                }));
            }
        }
    }
    let depths: Vec<Value> = [Depth::Quick, Depth::Daily, Depth::Deep]
        .into_iter()
        .map(|depth| {
            json!({
                "id": depth,
                "label": depth_label(depth),
                "duration": depth_duration(depth),
                "next": next_depth(depth),
            })
        })
        .collect();
    let statuses: Vec<Value> = [None, Some(false), Some(true)]
        .into_iter()
        .map(|complete| {
            let entry = complete.map(|complete| Entry {
                complete,
                ..Entry::draft("2026-12-03", Slot::Morning)
            });
            json!({
                "entry": complete.map(|complete| json!({"complete": complete})),
                "label": status_label(entry.as_ref()),
            })
        })
        .collect();
    let mut completions = Vec::new();
    for case in completion_entries() {
        for show_scores in [true, false] {
            let entry = entry_from(&case);
            completions.push(json!({
                "entry": case,
                "showScores": show_scores,
                "explanation": completion_explanation(entry.as_ref(), show_scores, DESKTOP_HIDDEN_SCORES),
            }));
        }
    }
    json!({
        "visibility": visibilities,
        "depths": depths,
        "statuses": statuses,
        "completion": completions,
    })
}

#[test]
fn the_terminal_rules_give_the_fixture_results() {
    let expected = expected();
    let path = fixture_path();
    if std::env::var_os("TTD_UPDATE_RULES_FIXTURES").is_some() {
        fs::write(
            &path,
            format!("{}\n", serde_json::to_string_pretty(&expected).unwrap()),
        )
        .unwrap();
    }
    let fixture: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(fixture, expected);
}

#[test]
fn the_fixture_covers_each_completion_need_and_the_hidden_scores_note() {
    let fixture = expected();
    let explanations: Vec<&str> = fixture["completion"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["explanation"].as_str().unwrap())
        .collect();
    for part in [
        "add some writing, a mood score and an energy score.",
        "add some writing and an energy score.",
        "add some writing. It stays a draft",
        "add a mood score.",
        "add an energy score.",
        "Scores are hidden at the moment",
        "This entry could not be marked complete. It stays a draft.",
    ] {
        assert!(
            explanations
                .iter()
                .any(|explanation| explanation.contains(part)),
            "{part}"
        );
    }
    // With both scores recorded, hidden scores are not mentioned.
    assert!(
        explanations
            .iter()
            .filter(|explanation| explanation.contains("add some writing. It stays a draft"))
            .all(|explanation| !explanation.contains("Scores are hidden"))
    );
}
