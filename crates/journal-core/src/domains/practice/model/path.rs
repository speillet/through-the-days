//! Authored practice-path state, provenance and invariants.
use super::schedule::{schedule_instant, valid_recorded_time};
use crate::{
    CbtApproach, CbtExercise, CbtHypothesis, CbtHypothesisValidation, CbtSourceManifest,
    CbtSourceSelection, Error, Slot, model::parse_date,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtPracticeStatus {
    Active,
    Paused,
    Finished,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtTargetOrigin {
    Person,
    AiAccepted,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtRetainedSource {
    pub selection: CbtSourceSelection,
    pub date: String,
    pub slot: Slot,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtRetainedAnalysis {
    #[serde(default, skip_serializing_if = "CbtApproach::is_cbt")]
    pub approach: CbtApproach,
    pub model: String,
    pub prompt_version: String,
    pub schema_version: String,
    pub hypothesis: CbtHypothesis,
    pub sources: Vec<CbtRetainedSource>,
}
impl CbtRetainedAnalysis {
    pub fn from_manifest(
        model: &str,
        prompt: &str,
        schema: &str,
        hypothesis: CbtHypothesis,
        manifest: &CbtSourceManifest,
    ) -> Result<Self, Error> {
        Self::from_manifest_with_approach(
            model,
            prompt,
            schema,
            hypothesis,
            manifest,
            CbtApproach::Cbt,
        )
    }
    pub fn from_manifest_with_approach(
        model: &str,
        prompt: &str,
        schema: &str,
        hypothesis: CbtHypothesis,
        manifest: &CbtSourceManifest,
        approach: CbtApproach,
    ) -> Result<Self, Error> {
        hypothesis.validate_sources(manifest)?;
        hypothesis.validate_approach(approach)?;
        Ok(Self {
            approach,
            model: model.into(),
            prompt_version: prompt.into(),
            schema_version: schema.into(),
            hypothesis,
            sources: manifest
                .sources
                .iter()
                .map(|s| CbtRetainedSource {
                    selection: s.selection(),
                    date: s.date.clone(),
                    slot: s.slot,
                })
                .collect(),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtPractice {
    pub id: String,
    pub revision: u32,
    pub target: String,
    pub target_origin: CbtTargetOrigin,
    pub exercise: CbtExercise,
    pub notes: String,
    pub status: CbtPracticeStatus,
    pub review_local_time: String,
    pub review_time_zone: String,
    pub review_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub finished_at: Option<i64>,
    pub analysis: Option<CbtRetainedAnalysis>,
}
impl CbtPractice {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if Uuid::parse_str(&self.id).is_err()
            || self.revision == 0
            || self.target.len() > 10_000
            || self.notes.len() > 100_000
            || (self.target.trim().is_empty()
                && (self.target_origin == CbtTargetOrigin::Person || self.analysis.is_some()))
            || self.created_at > self.updated_at
            || self
                .finished_at
                .is_some_and(|at| at < self.created_at || at > self.updated_at)
            || (self.status == CbtPracticeStatus::Finished && self.finished_at.is_none())
            || !valid_recorded_time(
                &self.review_local_time,
                &self.review_time_zone,
                self.review_at,
            )
        {
            return Err(Error::Cbt);
        }
        if let Some(analysis) = &self.analysis {
            analysis.hypothesis.validate_approach(analysis.approach)?;
            if analysis.model.is_empty()
                || analysis.model.len() > 128
                || analysis.prompt_version.is_empty()
                || analysis.prompt_version.len() > 64
                || analysis.schema_version.is_empty()
                || analysis.schema_version.len() > 64
                || analysis.sources.is_empty()
                || analysis.sources.len() > 196
            {
                return Err(Error::Cbt);
            }
            for source in &analysis.sources {
                parse_date(&source.date)?;
                if Uuid::parse_str(&source.selection.entry_id).is_err()
                    || source.selection.revision == 0
                {
                    return Err(Error::Cbt);
                }
            }
            for quote in analysis.hypothesis.quotes() {
                let index = quote
                    .source
                    .strip_prefix("source-")
                    .and_then(|n| n.parse::<usize>().ok())
                    .ok_or(Error::Cbt)?;
                if index == 0
                    || index > analysis.sources.len()
                    || quote.quote.trim().is_empty()
                    || quote.quote.chars().count() > 280
                {
                    return Err(Error::Cbt);
                }
            }
        }
        Ok(())
    }
    /// Acknowledge an authored update while retaining immutable provenance and history times.
    pub(crate) fn acknowledged(mut self, previous: &Self, now: i64) -> Result<Self, Error> {
        if previous.revision != self.revision {
            return Err(Error::Conflict);
        }
        // Provenance is immutable; a hidden AI-derived target must not be erased by saving notes.
        if previous.target_origin == CbtTargetOrigin::AiAccepted
            && self.target_origin == CbtTargetOrigin::AiAccepted
            && (self.target.is_empty() || previous.analysis.is_none())
        {
            self.target = previous.target.clone();
        }
        self.target_origin =
            if self.target_origin == CbtTargetOrigin::Person || self.target != previous.target {
                CbtTargetOrigin::Person
            } else {
                previous.target_origin
            };
        self.analysis = previous.analysis.clone();
        self.created_at = previous.created_at;
        self.updated_at = now.max(previous.updated_at);
        self.finished_at = previous
            .finished_at
            .or_else(|| (self.status == CbtPracticeStatus::Finished).then_some(self.updated_at));
        self.review_at = schedule_instant(
            &self.review_local_time,
            &self.review_time_zone,
            Some((
                &previous.review_local_time,
                &previous.review_time_zone,
                previous.review_at,
            )),
        )?;
        self.revision = self.revision.checked_add(1).ok_or(Error::Conflict)?;
        self.validate()?;
        Ok(self)
    }
}
