//! The desktop's display rules, kept the same in the terminal: what Gentle view and the
//! preferences hide, the writing depths, an entry's status, why it cannot be completed yet, and
//! the check-in's stages, score wording, activity categories and feeling areas.
//!
//! Each rule mirrors a TypeScript function of the desktop; `tests/fixtures/rules.json` holds the
//! expected results, which both `tests/rules.rs` and the desktop's `terminal-rules.test.ts`
//! check.

use journal_core::{Depth, Entry, Preferences, Slot, document_text};

/// What the preferences show, as the desktop's `visibilityFor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visibility {
    /// Mood, energy, pride and progress values.
    pub scores: bool,
    /// Suggested durations beside writing depths.
    pub durations: bool,
    /// The completion control and prompts to answer more.
    pub completion_prompts: bool,
}

pub fn visibility(preferences: &Preferences) -> Visibility {
    Visibility {
        scores: preferences.show_scores && !preferences.gentle,
        durations: preferences.show_durations && !preferences.gentle,
        completion_prompts: !preferences.gentle,
    }
}

/// The desktop's `DEPTH_OPTIONS` label of a writing depth.
pub fn depth_label(depth: Depth) -> &'static str {
    match depth {
        Depth::Quick => "Quick Check-in",
        Depth::Daily => "Daily Journal",
        Depth::Deep => "Deep Reflection",
    }
}

/// The suggested duration of a writing depth.
pub fn depth_duration(depth: Depth) -> &'static str {
    match depth {
        Depth::Quick => "About 30 seconds",
        Depth::Daily => "About 5–10 minutes",
        Depth::Deep => "About 15–20 minutes",
    }
}

/// The next writing depth, in the desktop's order.
pub fn next_depth(depth: Depth) -> Depth {
    match depth {
        Depth::Quick => Depth::Daily,
        Depth::Daily => Depth::Deep,
        Depth::Deep => Depth::Quick,
    }
}

/// An entry's neutral status, as the desktop's `ENTRY_STATUS_LABELS`.
pub fn status_label(entry: Option<&Entry>) -> &'static str {
    match entry {
        None => "Not started",
        Some(entry) if entry.complete => "Complete",
        Some(_) => "Draft",
    }
}

fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

/// The desktop's sentence on where hidden scores can be shown again.
pub const DESKTOP_HIDDEN_SCORES: &str =
    "Scores are hidden at the moment; you can show them in Settings, under Writing.";

/// The same sentence from the terminal, which has no settings of its own (D-035).
pub const TERMINAL_HIDDEN_SCORES: &str = "Scores are hidden at the moment; you can show them in Through the Days, in Settings, under Writing.";

/// What a completion request still needs, as the desktop's `completionExplanation`, with
/// `hidden_scores` saying where hidden scores can be shown again: `DESKTOP_HIDDEN_SCORES` gives
/// the desktop's text.
pub fn completion_explanation(
    entry: Option<&Entry>,
    scores_visible: bool,
    hidden_scores: &str,
) -> String {
    let mut missing = Vec::new();
    if entry.is_none_or(|entry| is_blank(&document_text(&entry.document))) {
        missing.push("some writing");
    }
    if entry.is_none_or(|entry| entry.mood.is_none()) {
        missing.push("a mood score");
    }
    if entry.is_none_or(|entry| entry.energy.is_none()) {
        missing.push("an energy score");
    }
    let Some((last, others)) = missing.split_last() else {
        return "This entry could not be marked complete. It stays a draft.".to_owned();
    };
    let list = if others.is_empty() {
        (*last).to_owned()
    } else {
        format!("{} and {last}", others.join(", "))
    };
    let mut explanation = format!(
        "To mark this entry complete, add {list}. It stays a draft until then, with everything kept."
    );
    if !scores_visible && entry.is_none_or(|entry| entry.mood.is_none() || entry.energy.is_none()) {
        explanation.push(' ');
        explanation.push_str(hidden_scores);
    }
    explanation
}

/// A stage of the guided check-in, as the desktop's `StageId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageId {
    Feeling,
    Intention,
    Actions,
    Wins,
    Progress,
    Reflect,
    Difficult,
}

impl StageId {
    /// The desktop's identifier of the stage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Feeling => "feeling",
            Self::Intention => "intention",
            Self::Actions => "actions",
            Self::Wins => "wins",
            Self::Progress => "progress",
            Self::Reflect => "reflect",
            Self::Difficult => "difficult",
        }
    }
}

/// A stage and its title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub id: StageId,
    pub title: &'static str,
}

const INTENTION: Stage = Stage {
    id: StageId::Intention,
    title: "Today's intention",
};

/// The check-in's stages in order, as the desktop's `checkInStages`. Morning looks ahead and
/// Evening looks back. The progress stage, made only of a score, is left out while scores are
/// hidden. An Evening entry that has an intention, for example after a move, keeps it reachable.
pub fn check_in_stages(slot: Slot, show_scores: bool, intention: bool) -> Vec<Stage> {
    let mut stages = vec![Stage {
        id: StageId::Feeling,
        title: "How am I feeling?",
    }];
    match slot {
        Slot::Morning => stages.push(INTENTION),
        Slot::Evening => {
            if intention {
                stages.push(INTENTION);
            }
            stages.push(Stage {
                id: StageId::Actions,
                title: "What I did",
            });
        }
    }
    stages.extend([
        Stage {
            id: StageId::Wins,
            title: "Small wins and pride",
        },
        Stage {
            id: StageId::Progress,
            title: "Moving forward",
        },
        Stage {
            id: StageId::Reflect,
            title: "What helped",
        },
        Stage {
            id: StageId::Difficult,
            title: match slot {
                Slot::Morning => "Difficulties",
                Slot::Evening => "Difficulties and next step",
            },
        },
    ]);
    if !show_scores {
        stages.retain(|stage| stage.id != StageId::Progress);
    }
    stages
}

/// The wording of a self-report scale, as the desktop's `ScaleWording`.
#[derive(Debug, Clone, Copy)]
pub struct Scale {
    pub legend: &'static str,
    pub hint: &'static str,
    pub min: i32,
    pub max: i32,
    /// Captions under the start, middle and end of the scale.
    pub captions: (&'static str, Option<&'static str>, &'static str),
    /// Words read after a number, or none for a plain number.
    pub describe: fn(i32) -> Option<&'static str>,
    pub clear_label: &'static str,
}

impl Scale {
    /// A recorded value in words, as the desktop's summary beside Clear.
    pub fn summary(&self, value: i32) -> String {
        match (self.describe)(value) {
            Some(words) => format!("{value}, {words}"),
            None => value.to_string(),
        }
    }
}

pub const MOOD_SCALE: Scale = Scale {
    legend: "Mood",
    hint: "0 is very unpleasant, 5 is neutral and 10 is very pleasant.",
    min: 0,
    max: 10,
    captions: ("Very unpleasant", Some("Neutral"), "Very pleasant"),
    describe: |value| {
        Some(match value {
            0 => "very unpleasant",
            1..=4 => "unpleasant",
            5 => "neutral",
            6..=9 => "pleasant",
            _ => "very pleasant",
        })
    },
    clear_label: "Clear mood",
};

pub const ENERGY_SCALE: Scale = Scale {
    legend: "How is my energy?",
    hint: "0 is very low, 5 is neutral and 10 is very high.",
    min: 0,
    max: 10,
    captions: ("Very low", Some("Neutral"), "Very high"),
    describe: |value| {
        Some(match value {
            0 => "very low",
            1..=4 => "low",
            5 => "neutral",
            6..=9 => "high",
            _ => "very high",
        })
    },
    clear_label: "Clear energy",
};

fn endpoints(value: i32) -> Option<&'static str> {
    match value {
        1 => Some("a little"),
        10 => Some("a lot"),
        _ => None,
    }
}

pub const PRIDE_SCALE: Scale = Scale {
    legend: "How proud do I feel?",
    hint: "Optional. 1 is a little and 10 is a lot.",
    min: 1,
    max: 10,
    captions: ("A little", None, "A lot"),
    describe: endpoints,
    clear_label: "Clear pride",
};

pub const PROGRESS_SCALE: Scale = Scale {
    legend: "How much do I feel I moved forward?",
    hint: "Optional. 1 is a little and 10 is a lot. It is separate from mood, energy and pride.",
    min: 1,
    max: 10,
    captions: ("A little", None, "A lot"),
    describe: endpoints,
    clear_label: "Clear progress",
};

/// A preset activity, as the desktop's `ACTION_CATEGORIES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionCategory {
    pub id: &'static str,
    pub label: &'static str,
}

/// The preset activities, in the desktop's order. An activity in the person's own words has the
/// category `""`.
pub const ACTION_CATEGORIES: [ActionCategory; 9] = [
    ActionCategory {
        id: "work",
        label: "Work",
    },
    ActionCategory {
        id: "walking",
        label: "Walking",
    },
    ActionCategory {
        id: "exercise",
        label: "Exercise",
    },
    ActionCategory {
        id: "reading",
        label: "Reading",
    },
    ActionCategory {
        id: "social",
        label: "Social",
    },
    ActionCategory {
        id: "rest",
        label: "Rest",
    },
    ActionCategory {
        id: "creative",
        label: "Creative",
    },
    ActionCategory {
        id: "self-care",
        label: "Self-care",
    },
    ActionCategory {
        id: "other",
        label: "Other",
    },
];

/// The emotion family the two scores sit with, as the desktop's `quadrantFor`, or none when
/// either is missing or neutral. It describes the scores only; a chosen word is never
/// corrected by it.
pub fn quadrant_for(mood: Option<i32>, energy: Option<i32>) -> Option<&'static str> {
    let (mood, energy) = (mood?, energy?);
    if mood == 5 || energy == 5 {
        return None;
    }
    Some(match (mood > 5, energy > 5) {
        (true, true) => "pleasant-high",
        (true, false) => "pleasant-low",
        (false, true) => "unpleasant-high",
        (false, false) => "unpleasant-low",
    })
}
