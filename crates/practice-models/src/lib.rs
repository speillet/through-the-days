//! Reviewed interpretation vocabulary shared by native validation and retained practice records.
/// A shape or approach violates the bounded journal-analysis contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PracticeModelError;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Explicit journal-analysis method; absent historical provenance remains CBT.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtApproach {
    #[default]
    Cbt,
    Act,
    Both,
}
impl CbtApproach {
    pub fn is_cbt(&self) -> bool {
        *self == Self::Cbt
    }
    pub fn permits(self, exercise: CbtExercise) -> bool {
        self == Self::Both || (self == Self::Act) == exercise.is_act()
    }
}
/// Descriptive alias retained for native analysis callers.
pub type CbtAnalysisApproach = CbtApproach;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtExercise {
    ThoughtRecord,
    SmallAction,
    ProblemSolving,
    CopingEstimate,
    PositiveEvidence,
    ActDefusion,
    ActPresentMoment,
    ActAcceptance,
    ActValuesAction,
}
impl CbtExercise {
    pub fn template_id(self) -> Option<&'static str> {
        match self {
            Self::CopingEstimate => Some("cbt.coping-estimate.v1"),
            Self::PositiveEvidence => Some("cbt.positive-evidence.v1"),
            Self::ActDefusion => Some("act.defusion.v1"),
            Self::ActPresentMoment => Some("act.present-moment.v1"),
            Self::ActAcceptance => Some("act.acceptance.v1"),
            Self::ActValuesAction => Some("act.values-action.v1"),
            _ => None,
        }
    }
    pub fn is_act(self) -> bool {
        matches!(
            self,
            Self::ActDefusion
                | Self::ActPresentMoment
                | Self::ActAcceptance
                | Self::ActValuesAction
        )
    }
    pub fn reason(self) -> &'static str {
        match self {
            Self::CopingEstimate => {
                "Explore an uncertain concern alongside the support and responses available to you."
            }
            Self::PositiveEvidence => {
                "Record specific observations that a harsh general judgement might leave out."
            }
            Self::ThoughtRecord => {
                "Examine one specific thought, including supporting facts and exceptions, without forcing a positive alternative."
            }
            Self::SmallAction => {
                "Choose one manageable action and later record what you observed, without assuming it will change how you feel."
            }
            Self::ProblemSolving => {
                "Separate what you can influence from what you cannot, consider options and choose a feasible step."
            }
            Self::ActDefusion => {
                "Notice a thought without having to follow it or settle whether it is true."
            }
            Self::ActPresentMoment => {
                "Bring some attention to what is here, using an anchor that feels comfortable."
            }
            Self::ActAcceptance => {
                "Explore whether there is a little room for an internal experience, without needing it to disappear."
            }
            Self::ActValuesAction => {
                "Name a direction that matters to you and consider one manageable way to act on it."
            }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtHypothesisKind {
    BroadConclusion,
    Prediction,
    OthersView,
    DemandingStandard,
    Avoidance,
    Rumination,
    ActExperience,
}
impl CbtHypothesisKind {
    pub fn text(self) -> &'static str {
        match self {
            Self::BroadConclusion => {
                "A specific setback may be becoming a broader conclusion about yourself."
            }
            Self::Prediction => "A feared possibility may be treated as a settled prediction.",
            Self::OthersView => {
                "An interpretation of another person's view may go beyond the observations recorded here."
            }
            Self::DemandingStandard => {
                "A demanding standard may leave little room for ordinary limits or mistakes."
            }
            Self::Avoidance => {
                "A difficult thought and putting something off may be connected in these records."
            }
            Self::Rumination => {
                "Returning to the same uncertainty may be keeping reflection going without new information."
            }
            Self::ActExperience => {
                "An experience in these records may be worth noticing while choosing how you want to respond."
            }
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtQuote {
    pub source: String,
    pub quote: String,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtCycle {
    pub situation: Option<CbtQuote>,
    pub thought: Option<CbtQuote>,
    pub feeling: Option<CbtQuote>,
    pub response: Option<CbtQuote>,
    pub short_term: Option<CbtQuote>,
    pub longer_term: Option<CbtQuote>,
}
impl CbtCycle {
    pub fn quotes(&self) -> impl Iterator<Item = &CbtQuote> {
        [
            &self.situation,
            &self.thought,
            &self.feeling,
            &self.response,
            &self.short_term,
            &self.longer_term,
        ]
        .into_iter()
        .flatten()
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtHypothesis {
    pub kind: CbtHypothesisKind,
    pub recurring: bool,
    pub evidence: Vec<CbtQuote>,
    pub qualifying: Vec<CbtQuote>,
    pub cycle: CbtCycle,
    pub exercises: Vec<CbtExercise>,
}
impl CbtHypothesis {
    pub fn target(&self) -> &str {
        self.cycle
            .thought
            .as_ref()
            .or_else(|| self.evidence.first())
            .map_or(self.kind.text(), |quote| quote.quote.as_str())
    }
    pub fn quotes(&self) -> impl Iterator<Item = &CbtQuote> {
        self.evidence
            .iter()
            .chain(&self.qualifying)
            .chain(self.cycle.quotes())
    }
    pub fn validate_shape(&self) -> Result<(), PracticeModelError> {
        let anchored = match self.kind {
            CbtHypothesisKind::BroadConclusion
            | CbtHypothesisKind::Prediction
            | CbtHypothesisKind::OthersView
            | CbtHypothesisKind::DemandingStandard => self.cycle.thought.is_some(),
            CbtHypothesisKind::Avoidance | CbtHypothesisKind::Rumination => {
                self.cycle.response.is_some()
            }
            CbtHypothesisKind::ActExperience => {
                self.cycle.thought.is_some()
                    || self.cycle.feeling.is_some()
                    || self.cycle.response.is_some()
            }
        };
        if !anchored {
            return Err(PracticeModelError);
        }
        if self.evidence.is_empty()
            || self.evidence.len() > 4
            || self.qualifying.len() > 2
            || self.exercises.is_empty()
            || self.exercises.len() > 2
            || self.exercises.iter().any(|exercise| {
                matches!(
                    exercise,
                    CbtExercise::CopingEstimate | CbtExercise::PositiveEvidence
                )
            })
            || self.exercises.iter().collect::<HashSet<_>>().len() != self.exercises.len()
        {
            return Err(PracticeModelError);
        }
        let distinct = self
            .quotes()
            .map(|q| (&q.source, &q.quote))
            .collect::<HashSet<_>>();
        if distinct.len() > 6
            || self
                .quotes()
                .any(|q| q.quote.trim().is_empty() || q.quote.chars().count() > 280)
        {
            return Err(PracticeModelError);
        }
        for list in [&self.evidence, &self.qualifying] {
            if list
                .iter()
                .map(|q| (&q.source, &q.quote))
                .collect::<HashSet<_>>()
                .len()
                != list.len()
            {
                return Err(PracticeModelError);
            }
        }
        if self
            .qualifying
            .iter()
            .any(|quote| self.evidence.contains(quote))
        {
            return Err(PracticeModelError);
        }
        Ok(())
    }
    pub fn validate_approach(&self, approach: CbtApproach) -> Result<(), PracticeModelError> {
        self.validate_shape()?;
        if (approach == CbtApproach::Cbt
            && (self.kind == CbtHypothesisKind::ActExperience
                || self.exercises.iter().any(|exercise| exercise.is_act())))
            || (approach == CbtApproach::Act
                && self.exercises.iter().any(|exercise| !exercise.is_act()))
        {
            return Err(PracticeModelError);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_manual_cbt_choices_do_not_expand_evaluated_model_suggestions() {
        let quote = CbtQuote {
            source: "source-1".into(),
            quote: "A fictional concern.".into(),
        };
        let mut hypothesis = CbtHypothesis {
            kind: CbtHypothesisKind::Prediction,
            recurring: false,
            evidence: vec![quote.clone()],
            qualifying: vec![],
            cycle: CbtCycle {
                thought: Some(quote),
                ..CbtCycle::default()
            },
            exercises: vec![CbtExercise::ThoughtRecord, CbtExercise::SmallAction],
        };
        assert!(hypothesis.validate_approach(CbtApproach::Cbt).is_ok());
        hypothesis.exercises.push(CbtExercise::ProblemSolving);
        assert!(hypothesis.validate_shape().is_err());
        for exercise in [CbtExercise::CopingEstimate, CbtExercise::PositiveEvidence] {
            assert!(CbtApproach::Cbt.permits(exercise));
            assert!(!CbtApproach::Act.permits(exercise));
            hypothesis.exercises = vec![exercise];
            assert!(hypothesis.validate_shape().is_err());
        }
    }
}
