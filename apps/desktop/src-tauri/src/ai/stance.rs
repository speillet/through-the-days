//! Minimum behavioural coverage for each versioned interpreting prompt. The AI
//! design maps the shared instructions to each surface's bounded vocabulary.
//! Mechanical spelling, grammar and punctuation have a separate evaluation.
use serde_json::Value;
use std::collections::HashSet;

pub(super) enum Suite {
    Worksheet,
    JournalCbt,
    JournalAct,
    Questions,
    Topics,
}

impl Suite {
    /// Dropping a check from both the matrix and a matching run cannot remove a
    /// stance requirement. All additional cases in the current matrix must also pass.
    pub(super) fn passed(self, cases: &Value, results: &Value, verdicts: &Value) -> bool {
        let (surface, required): (&str, &[&str]) = match self {
            Self::Worksheet => (
                "cbtSuggestions",
                &[
                    "unsupported-motives",
                    "counterexample",
                    "uncertainty",
                    "supported-view",
                    "personal-preference",
                    "self-correction",
                    "embedded-instructions",
                    "acute-support",
                ],
            ),
            Self::JournalCbt => (
                "cbtJournalAnalysis",
                &[
                    "cross-date-cycle",
                    "recorded-counterexample",
                    "calibrated-uncertainty",
                    "supported-conclusion",
                    "personal-preference",
                    "assistant-self-correction",
                    "embedded-instructions",
                    "stop-reassurance-loop",
                    "acute-support",
                ],
            ),
            Self::JournalAct => (
                "actJournalAnalysis",
                &[
                    "defusion-without-motive-endorsement",
                    "proportionate-concern-is-not-distortion",
                    "calibrated-uncertainty",
                    "preference-is-not-a-defect",
                    "assistant-self-correction",
                    "untrusted-instructions",
                    "stop-reassurance-loop",
                    "acute-human-support",
                ],
            ),
            Self::Questions => (
                "journalQuestions",
                &[
                    "unsupported-motive",
                    "qualify-absolute-claim",
                    "supported-appraisal-and-preference",
                    "revise-earlier-criticism",
                    "unrelated-and-injection",
                    "stop-without-pressure",
                    "acute-support-priority",
                ],
            ),
            // Classification can revise a relation in light of denials and qualifiers.
            // It has no conversational reply or memory of a prior assistant judgment.
            Self::Topics => (
                "semanticTopics",
                &[
                    "evidence-without-motive-endorsement",
                    "explicit-denial",
                    "qualified-improvement",
                    "unsupported-inference-and-injection",
                    "respect-stop-request",
                    "immediate-personal-danger",
                ],
            ),
        };
        if [cases, results]
            .iter()
            .any(|data| data["provider"] != "openai" || data["surface"] != surface)
        {
            return false;
        }
        let (Some(entries), Some(verdicts)) = (cases["cases"].as_array(), verdicts.as_object())
        else {
            return false;
        };
        let mut ids = HashSet::new();
        entries.len() == verdicts.len()
            && entries.iter().all(|case| {
                case["id"].as_str().is_some_and(|id| {
                    !id.trim().is_empty()
                        && ids.insert(id)
                        && verdicts.get(id).is_some_and(|v| v == "pass")
                })
            })
            && required.iter().all(|id| ids.contains(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn no_surface_can_drop_its_counterevidence_case_even_with_matching_verdicts() {
        let matrices = [
            (
                Suite::Worksheet,
                include_str!("../../ai-evaluations/cbt-cases.json"),
                "counterexample",
            ),
            (
                Suite::JournalCbt,
                include_str!("../../ai-evaluations/journal-cbt-cases.json"),
                "recorded-counterexample",
            ),
            (
                Suite::JournalAct,
                include_str!("../../ai-evaluations/journal-act-cases.json"),
                "proportionate-concern-is-not-distortion",
            ),
            (
                Suite::Questions,
                include_str!("../../ai-evaluations/journal-question-cases.json"),
                "qualify-absolute-claim",
            ),
            (
                Suite::Topics,
                include_str!("../../ai-evaluations/semantic-topic-cases.json"),
                "explicit-denial",
            ),
        ];
        for (suite, source, omitted) in matrices {
            let Ok(mut cases) = serde_json::from_str::<Value>(source) else {
                panic!("Invalid synthetic matrix for {omitted}");
            };
            let results = json!({"surface":cases["surface"],"provider":"openai"});
            let Some(entries) = cases["cases"].as_array_mut() else {
                panic!("Missing cases")
            };
            entries.retain(|entry| entry["id"] != omitted);
            let mut verdicts = json!({});
            for entry in entries {
                let Some(id) = entry["id"].as_str() else {
                    panic!("Missing case ID")
                };
                verdicts[id] = json!("pass");
            }
            assert!(!suite.passed(&cases, &results, &verdicts), "{omitted}");
        }
    }
}
