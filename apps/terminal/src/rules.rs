//! The desktop's display rules, kept the same in the terminal: what Gentle view and the
//! preferences hide, the writing depths, an entry's status and why it cannot be completed yet.
//!
//! Each rule mirrors a TypeScript function of the desktop; `tests/fixtures/rules.json` holds the
//! expected results, which both `tests/rules.rs` and the desktop's `terminal-rules.test.ts`
//! check.

use journal_core::{Depth, Entry, Preferences, document_text};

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
