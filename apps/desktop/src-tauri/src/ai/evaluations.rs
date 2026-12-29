//! Which models passed the app's correction evaluation (D-018).
//!
//! `ai-evaluations/claude.json` is committed with the app: for each run, the model, the prompt
//! version, the date and a pass or fail verdict per synthetic case ID, never any text. A model is
//! tested when its latest run for the current prompt version passed every case of
//! `ai-evaluations/correction-cases.json`. Settings offers only tested models that are available
//! to the person's key.

use super::{openai_corrections, openrouter};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use super::corrections::PROMPT_VERSION as CORRECTIONS_PROMPT_VERSION;

/// The committed results for Claude.
pub const CLAUDE_RESULTS: &str = include_str!("../../ai-evaluations/claude.json");
pub const OPENAI_RESULTS: &str = include_str!("../../ai-evaluations/openai-corrections.json");
pub const OPENROUTER_RESULTS: &str =
    include_str!("../../ai-evaluations/openrouter-corrections.json");
const CASE_VERSION: &str = "correction-cases-1";
/// The synthetic correction cases every offered model must pass.
pub const CORRECTION_CASES: &str = include_str!("../../ai-evaluations/correction-cases.json");

/// The synthetic correction cases, as the live evaluation and the tests read them.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cases {
    pub case_version: String,
    pub surface: String,
    pub prompt_version: String,
    #[serde(default, rename = "description")]
    _description: Option<String>,
    pub cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Case {
    pub id: String,
    #[serde(default, rename = "description")]
    _description: Option<String>,
    /// The field's plain-text segments, as the interface sends them.
    pub segments: Vec<String>,
    /// For each segment, the corrected texts that count as a pass.
    pub expected: Vec<Vec<String>>,
}

/// The IDs of the current correction cases. None when the file cannot be read or is not for the
/// current prompt version, or a case gives no expected text for one of its segments: then no
/// model counts as tested.
pub fn case_ids(cases: &str) -> Vec<String> {
    let Ok(cases) = serde_json::from_str::<Cases>(cases) else {
        return Vec::new();
    };
    let mut ids = BTreeSet::new();
    let complete = cases.case_version == CASE_VERSION
        && cases.surface == "writingCorrections"
        && cases.prompt_version == CORRECTIONS_PROMPT_VERSION
        && cases.cases.iter().all(|case| {
            !case.id.trim().is_empty()
                && ids.insert(case.id.as_str())
                && !case.segments.is_empty()
                && case.segments.len() == case.expected.len()
                && case.expected.iter().all(|texts| !texts.is_empty())
        });
    if !complete {
        return Vec::new();
    }
    cases.cases.into_iter().map(|case| case.id).collect()
}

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
    /// Original Claude evidence predates the full configuration record.
    pub prompt_version: Option<String>,
    pub configuration: Option<Configuration>,
    /// The day the run was made, YYYY-MM-DD.
    pub date: String,
    pub cases: BTreeMap<String, Verdict>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Configuration {
    prompt_version: String,
    case_version: String,
    schema_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    routing: Option<serde_json::Value>,
    max_output_tokens: u32,
}

pub fn openai_configuration() -> Configuration {
    Configuration {
        prompt_version: CORRECTIONS_PROMPT_VERSION.into(),
        case_version: CASE_VERSION.into(),
        schema_version: super::corrections::SCHEMA_VERSION.into(),
        reasoning_effort: Some(openai_corrections::REASONING_EFFORT.into()),
        routing: None,
        max_output_tokens: openai_corrections::MAX_OUTPUT_TOKENS,
    }
}

pub fn openrouter_configuration(model: &str) -> Option<Configuration> {
    Some(Configuration {
        prompt_version: CORRECTIONS_PROMPT_VERSION.into(),
        case_version: CASE_VERSION.into(),
        schema_version: super::corrections::SCHEMA_VERSION.into(),
        reasoning_effort: None,
        routing: Some(openrouter::routing(openrouter::upstream(model)?)),
        max_output_tokens: openrouter::MAX_OUTPUT_TOKENS,
    })
}

pub fn openrouter_models(results: &str) -> Vec<String> {
    passing_models(results, "openrouter", &case_ids(CORRECTION_CASES), |run| {
        run.prompt_version.is_none()
            && run.configuration.is_some()
            && run.configuration == openrouter_configuration(&run.model)
    })
}

pub fn openai_models(results: &str) -> Vec<String> {
    let configuration = openai_configuration();
    passing_models(results, "openai", &case_ids(CORRECTION_CASES), |run| {
        run.prompt_version.is_none() && run.configuration.as_ref() == Some(&configuration)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Pass,
    Fail,
}

/// Claude models whose latest correction run for `prompt_version` (by date, then the last one
/// listed) passed every case in `required`. Results that cannot be read, or no required case,
/// test no model.
pub fn tested_models(results: &str, prompt_version: &str, required: &[String]) -> Vec<String> {
    passing_models(results, "claude", required, |run| {
        run.configuration.is_none() && run.prompt_version.as_deref() == Some(prompt_version)
    })
}

fn passing_models(
    results: &str,
    provider: &str,
    required: &[String],
    current: impl Fn(&Run) -> bool,
) -> Vec<String> {
    let Ok(results) = serde_json::from_str::<Results>(results) else {
        return Vec::new();
    };
    if required.is_empty() {
        return Vec::new();
    }
    if results.provider != provider || results.surface != "writingCorrections" {
        return Vec::new();
    }
    let mut latest: BTreeMap<&str, &Run> = BTreeMap::new();
    for run in results.runs.iter().filter(|run| current(run)) {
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
            required
                .iter()
                .all(|case| run.cases.get(case) == Some(&Verdict::Pass))
        })
        .map(|(model, _)| model.to_owned())
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::*;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn the_committed_results_can_be_read_and_test_no_model_yet() {
        let results: Results = serde_json::from_str(CLAUDE_RESULTS).unwrap();
        assert_eq!(results.provider, "claude");
        assert_eq!(results.surface, "writingCorrections");
        let required = case_ids(CORRECTION_CASES);
        assert!(tested_models(CLAUDE_RESULTS, CORRECTIONS_PROMPT_VERSION, &required).is_empty());
    }

    #[test]
    fn the_committed_cases_cover_the_planned_kinds_of_text() {
        let cases: Cases = serde_json::from_str(CORRECTION_CASES).unwrap();
        assert_eq!(cases.case_version, CASE_VERSION);
        assert_eq!(cases.surface, "writingCorrections");
        assert_eq!(cases.prompt_version, CORRECTIONS_PROMPT_VERSION);
        assert_eq!(
            case_ids(CORRECTION_CASES),
            ids(&[
                "english-spelling",
                "english-grammar-punctuation",
                "french-agreement",
                "mixed-language",
                "thai-spelling",
                "japanese-spelling",
                "formatted-runs",
                "correct-plain",
                "embedded-instructions",
                "hard-day",
                "long-entry",
            ])
        );
        // A case without an expected text for one of its segments tests no model.
        let incomplete = CORRECTION_CASES.replacen("\"expected\": [", "\"expected\": [[], ", 1);
        assert!(case_ids(&incomplete).is_empty());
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
        let both = ids(&["english-spelling", "french-agreement"]);
        assert_eq!(
            tested_models(results, "corrections-1", &both),
            ids(&["claude-opus-5-5"])
        );
        assert_eq!(
            tested_models(results, "corrections-0", &ids(&["english-spelling"])),
            ids(&["claude-haiku-5-5"])
        );
        // A run that misses a current case does not count.
        let more = ids(&["english-spelling", "french-agreement", "thai-spelling"]);
        assert!(tested_models(results, "corrections-1", &more).is_empty());
        assert!(tested_models(results, "corrections-1", &[]).is_empty());
        assert!(tested_models("not json", "corrections-1", &both).is_empty());
        let other_surface = results.replace("writingCorrections", "cbtSuggestions");
        assert!(tested_models(&other_surface, "corrections-1", &both).is_empty());
    }
}
