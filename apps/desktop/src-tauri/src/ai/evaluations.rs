//! Which models passed the app's correction evaluation (D-018).
//!
//! `ai-evaluations/claude.json` is committed with the app: for each run, the model, the prompt
//! version, the date and a pass or fail verdict per synthetic case ID, never any text. A model is
//! tested when its latest run for the current prompt version passed every case. Settings offers
//! only tested models that are available to the person's key.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The committed results for Claude.
pub const CLAUDE_RESULTS: &str = include_str!("../../ai-evaluations/claude.json");
/// The version of the correction instructions the app sends; a run for another version does
/// not count.
pub const CORRECTIONS_PROMPT_VERSION: &str = "corrections-1";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Results {
    pub provider: String,
    pub surface: String,
    /// Explains the file to people reading it.
    #[serde(default, rename = "description")]
    _description: Option<String>,
    pub runs: Vec<Run>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Run {
    pub model: String,
    pub prompt_version: String,
    /// The day the run was made, YYYY-MM-DD.
    pub date: String,
    pub cases: BTreeMap<String, Verdict>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Pass,
    Fail,
}

/// Claude models whose latest correction run for `prompt_version` (by date, then the last one
/// listed) passed every case. Results that cannot be read test no model.
pub fn tested_models(results: &str, prompt_version: &str) -> Vec<String> {
    let Ok(results) = serde_json::from_str::<Results>(results) else {
        return Vec::new();
    };
    if results.provider != "claude" || results.surface != "writingCorrections" {
        return Vec::new();
    }
    let mut latest: BTreeMap<&str, &Run> = BTreeMap::new();
    for run in results
        .runs
        .iter()
        .filter(|run| run.prompt_version == prompt_version)
    {
        let newer = latest
            .get(run.model.as_str())
            .is_none_or(|earlier| earlier.date <= run.date);
        if newer {
            latest.insert(run.model.as_str(), run);
        }
    }
    latest
        .into_iter()
        .filter(|(_, run)| {
            !run.cases.is_empty() && run.cases.values().all(|verdict| *verdict == Verdict::Pass)
        })
        .map(|(model, _)| model.to_owned())
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::*;

    #[test]
    fn the_committed_results_can_be_read_and_test_no_model_yet() {
        let results: Results = serde_json::from_str(CLAUDE_RESULTS).unwrap();
        assert_eq!(results.provider, "claude");
        assert_eq!(results.surface, "writingCorrections");
        assert!(tested_models(CLAUDE_RESULTS, CORRECTIONS_PROMPT_VERSION).is_empty());
    }

    #[test]
    fn a_model_is_tested_when_its_latest_run_for_the_prompt_version_passed_every_case() {
        let results = r#"{
            "provider": "claude", "surface": "writingCorrections",
            "runs": [
                {"model": "claude-opus-5-5", "promptVersion": "corrections-1", "date": "2026-12-01",
                 "cases": {"english-spelling": "fail", "french-agreement": "pass"}},
                {"model": "claude-opus-5-5", "promptVersion": "corrections-1", "date": "2026-12-02",
                 "cases": {"english-spelling": "pass", "french-agreement": "pass"}},
                {"model": "claude-sonnet-5-5", "promptVersion": "corrections-1", "date": "2026-12-02",
                 "cases": {"english-spelling": "pass", "french-agreement": "fail"}},
                {"model": "claude-sonnet-5-5", "promptVersion": "corrections-1", "date": "2026-12-01",
                 "cases": {"english-spelling": "pass", "french-agreement": "pass"}},
                {"model": "claude-haiku-5-5", "promptVersion": "corrections-0", "date": "2026-12-01",
                 "cases": {"english-spelling": "pass"}},
                {"model": "claude-fable-5-2", "promptVersion": "corrections-1", "date": "2026-12-01",
                 "cases": {}}
            ]
        }"#;
        assert_eq!(
            tested_models(results, "corrections-1"),
            vec!["claude-opus-5-5".to_owned()]
        );
        assert_eq!(
            tested_models(results, "corrections-0"),
            vec!["claude-haiku-5-5".to_owned()]
        );
        assert!(tested_models("not json", "corrections-1").is_empty());
        let other_surface = results.replace("writingCorrections", "cbtSuggestions");
        assert!(tested_models(&other_surface, "corrections-1").is_empty());
    }
}
