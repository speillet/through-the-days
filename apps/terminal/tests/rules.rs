//! terminal-journal — Complete check-in in the terminal / Morning and Evening questions, Gentle
//! view and Completing an entry: the shared fixture of the desktop's display and check-in rules.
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
    ACTION_CATEGORIES, DESKTOP_HIDDEN_SCORES, ENERGY_SCALE, MOOD_SCALE, PRIDE_SCALE,
    PROGRESS_SCALE, Scale, check_in_stages, completion_explanation, depth_duration, depth_label,
    next_depth, quadrant_for, status_label, visibility,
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

fn scale(name: &str, scale: &Scale) -> Value {
    let (start, middle, end) = scale.captions;
    json!({
        "name": name,
        "legend": scale.legend,
        "hint": scale.hint,
        "min": scale.min,
        "max": scale.max,
        "captions": {"start": start, "middle": middle, "end": end},
        "describe": (scale.min..=scale.max).map(scale.describe).collect::<Vec<_>>(),
        "clearLabel": scale.clear_label,
    })
}

/// The check-in's stages, scales, activities and feeling areas.
fn check_in_rules() -> Value {
    let mut stages = Vec::new();
    for slot in [Slot::Morning, Slot::Evening] {
        for show_scores in [true, false] {
            for intention in [false, true] {
                let ordered: Vec<Value> = check_in_stages(slot, show_scores, intention)
                    .into_iter()
                    .map(|stage| json!({"id": stage.id.as_str(), "title": stage.title}))
                    .collect();
                stages.push(json!({
                    "slot": slot,
                    "showScores": show_scores,
                    "intention": intention,
                    "stages": ordered,
                }));
            }
        }
    }
    let scales = vec![
        scale("mood", &MOOD_SCALE),
        scale("energy", &ENERGY_SCALE),
        scale("pride", &PRIDE_SCALE),
        scale("progress", &PROGRESS_SCALE),
    ];
    let actions: Vec<Value> = ACTION_CATEGORIES
        .iter()
        .map(|category| json!({"id": category.id, "label": category.label}))
        .collect();
    let scores = [None, Some(0), Some(4), Some(5), Some(6), Some(10)];
    let mut quadrants = Vec::new();
    for mood in scores {
        for energy in scores {
            quadrants.push(json!({
                "mood": mood,
                "energy": energy,
                "family": quadrant_for(mood, energy),
            }));
        }
    }
    json!({
        "stages": stages,
        "scales": scales,
        "actions": actions,
        "quadrants": quadrants,
    })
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
        "checkIn": check_in_rules(),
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

/// Morning looks ahead and Evening looks back; the progress stage goes while scores are hidden,
/// and an intention recorded on an Evening entry stays reachable.
#[test]
fn the_fixture_orders_morning_and_evening_stages_as_the_desktop() {
    let ids = |slot, show_scores, intention| -> Vec<&str> {
        check_in_stages(slot, show_scores, intention)
            .into_iter()
            .map(|stage| stage.id.as_str())
            .collect()
    };
    assert_eq!(
        ids(Slot::Morning, true, false),
        [
            "feeling",
            "intention",
            "wins",
            "progress",
            "reflect",
            "difficult"
        ]
    );
    assert_eq!(
        ids(Slot::Evening, true, false),
        [
            "feeling",
            "actions",
            "wins",
            "progress",
            "reflect",
            "difficult"
        ]
    );
    assert_eq!(
        ids(Slot::Evening, false, true),
        [
            "feeling",
            "intention",
            "actions",
            "wins",
            "reflect",
            "difficult"
        ]
    );
}
