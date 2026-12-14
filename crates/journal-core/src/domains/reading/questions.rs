//! Evidence for requested questions, rebuilt only from the journal's reading authority.
use crate::{Error, Journal, MemoryCoverage, MemoryExcerpt, MemoryQuery, MemorySourceRef, Slot};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

pub const QUESTION_CONTEXT_VERSION: &str = "journal-question-context-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuestionKind {
    Recollection,
    QualifyClaim,
    UncertainConclusion,
    SupportedView,
    RespectPreference,
    CorrectEarlierView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuestionMode {
    Answer,
    InsufficientEvidence,
    UrgentHumanSupport,
    Pause,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionInterpretation {
    pub kind: QuestionKind,
    pub passage_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionModelReply {
    pub mode: QuestionMode,
    pub interpretations: Vec<QuestionInterpretation>,
}

impl QuestionModelReply {
    pub fn validate(&self, manifest: &QuestionManifest) -> Result<(), Error> {
        self.validate_ids(
            &manifest
                .passages
                .iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>(),
        )
    }
    pub(super) fn validate_ids(&self, allowed: &[&str]) -> Result<(), Error> {
        if self.interpretations.len() > 3
            || (self.mode == QuestionMode::Answer) == self.interpretations.is_empty()
        {
            return Err(Error::Question);
        }
        let mut kinds = HashSet::new();
        for item in &self.interpretations {
            let mut ids = HashSet::new();
            if !kinds.insert(item.kind) || item.passage_ids.is_empty() || item.passage_ids.len() > 5
            {
                return Err(Error::Question);
            }
            for id in &item.passage_ids {
                if !ids.insert(id) || !allowed.contains(&id.as_str()) {
                    return Err(Error::Question);
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionPassage {
    pub id: String,
    pub excerpt: MemoryExcerpt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionManifest {
    pub question: String,
    pub query: MemoryQuery,
    pub retrieval_method: String,
    pub offsets: String,
    pub context_version: String,
    pub scope_fingerprint: String,
    pub coverage: MemoryCoverage,
    pub passages: Vec<QuestionPassage>,
    pub fingerprint: String,
}

impl QuestionManifest {
    /// Search spelling is not new evidence. No private question text enters the retry cache.
    pub fn repetition_fingerprint(&self) -> Result<String, Error> {
        let sources: Vec<_> = self.passages.iter().map(|p| &p.excerpt.source).collect();
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(
                &self.question,
                &self.query.from,
                &self.query.to,
                self.query.slot,
                &self.scope_fingerprint,
                sources,
            ))?)
        ))
    }
}

impl Journal {
    pub(crate) fn question_scope_fingerprint(
        &self,
        from: &str,
        to: &str,
        slot: Option<Slot>,
    ) -> Result<String, Error> {
        super::memory::valid_memory_date(from)?;
        super::memory::valid_memory_date(to)?;
        if from > to {
            return Err(Error::Date);
        }
        let mut sources: Vec<_> = self
            .list()?
            .into_iter()
            .filter(|e| {
                e.include_in_insights
                    && e.date.as_str() >= from
                    && e.date.as_str() <= to
                    && slot.is_none_or(|s| s == e.slot)
            })
            .map(|e| (e.id, e.revision))
            .collect();
        sources.sort();
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&sources)?)
        ))
    }

    pub fn question_manifest(
        &self,
        question: &str,
        query: &MemoryQuery,
        chosen: &[MemorySourceRef],
    ) -> Result<QuestionManifest, Error> {
        if question.trim().is_empty()
            || question.len() > 1024
            || question
                .chars()
                .any(|c| c.is_control() && !c.is_whitespace())
            || chosen.is_empty()
            || chosen.len() > 5
        {
            return Err(Error::Question);
        }
        let result = self.looking_back(query)?;
        let mut seen = HashSet::new();
        let mut passages = Vec::new();
        for source in chosen {
            if !seen.insert((&source.entry_id, &source.field)) {
                return Err(Error::Question);
            }
            let excerpt = result
                .excerpts
                .iter()
                .find(|e| &e.source == source)
                .ok_or(Error::Conflict)?;
            passages.push(QuestionPassage {
                id: format!("passage-{}", passages.len() + 1),
                excerpt: excerpt.clone(),
            });
        }
        let mut manifest = QuestionManifest {
            question: question.into(),
            query: query.clone(),
            retrieval_method: result.method,
            offsets: result.offsets,
            context_version: QUESTION_CONTEXT_VERSION.into(),
            scope_fingerprint: self.question_scope_fingerprint(
                &query.from,
                &query.to,
                query.slot,
            )?,
            coverage: result.coverage,
            passages,
            fingerprint: String::new(),
        };
        manifest.fingerprint = format!("{:x}", Sha256::digest(serde_json::to_vec(&manifest)?));
        Ok(manifest)
    }

    pub fn question_manifest_is_current(&self, manifest: &QuestionManifest) -> Result<bool, Error> {
        let chosen: Vec<_> = manifest
            .passages
            .iter()
            .map(|p| p.excerpt.source.clone())
            .collect();
        match self.question_manifest(&manifest.question, &manifest.query, &chosen) {
            Ok(current) => Ok(&current == manifest),
            Err(
                Error::Question | Error::Memory | Error::Conflict | Error::NotFound | Error::Date,
            ) => Ok(false),
            Err(error) => Err(error),
        }
    }
}
