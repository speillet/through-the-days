//! Fixed seven-answer thought-record state, prompt provenance and invariants.
use super::reflection_status::CbtStatus;
use crate::{Error, model::parse_date};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtAnswer {
    pub text: String,
    pub intensity: Option<u8>,
    pub next_step: String,
}

/// Only an explicitly selected AI prompt is retained; never the entire response/request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RetainedCbtPrompt {
    pub id: String,
    pub step: u8,
    pub text: String,
    pub source_quote: String,
    pub model: String,
    pub prompt_version: String,
    pub saved_at: i64,
}

/// One seven-step thought record. Saving acknowledges its complete answer set and position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtSession {
    pub id: String,
    pub date: String,
    pub source_entry_id: Option<String>,
    pub revision: u32,
    pub step: u8,
    pub status: CbtStatus,
    pub answers: [CbtAnswer; 7],
    #[serde(default)]
    pub retained_prompts: Vec<RetainedCbtPrompt>,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub include_in_insights: bool,
}

impl CbtSession {
    pub fn thought_record(date: &str, source_entry_id: Option<&str>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            date: date.into(),
            source_entry_id: source_entry_id.map(str::to_owned),
            revision: 0,
            step: 0,
            status: CbtStatus::InProgress,
            answers: std::array::from_fn(|_| CbtAnswer::default()),
            retained_prompts: Vec::new(),
            created_at: 0,
            updated_at: 0,
            completed_at: None,
            include_in_insights: true,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), Error> {
        parse_date(&self.date)?;
        if uuid::Uuid::parse_str(&self.id).is_err()
            || self
                .source_entry_id
                .as_deref()
                .is_some_and(|id| uuid::Uuid::parse_str(id).is_err())
            || self.step >= 7
            || self.answers.iter().enumerate().any(|(step, answer)| {
                answer.text.len() > 100_000
                    || answer.next_step.len() > 100_000
                    || answer
                        .intensity
                        .is_some_and(|value| value > 10 || ![1, 6].contains(&step))
                    || (step != 6 && !answer.next_step.is_empty())
            })
            || self.retained_prompts.len() > 32
            || self
                .retained_prompts
                .iter()
                .enumerate()
                .any(|(index, prompt)| {
                    uuid::Uuid::parse_str(&prompt.id).is_err()
                        || prompt.step > 6
                        || prompt.text.len() > 3000
                        || prompt.source_quote.len() > 4000
                        || prompt.text.trim().is_empty()
                        || prompt.source_quote.trim().is_empty()
                        || prompt.model.is_empty()
                        || prompt.saved_at < self.created_at
                        || prompt.model.len() > 128
                        || prompt.prompt_version.len() > 64
                        || prompt.saved_at > self.updated_at
                        || self.retained_prompts[..index]
                            .iter()
                            .any(|earlier| earlier.id == prompt.id)
                })
            || self.created_at > self.updated_at
            || self
                .completed_at
                .is_some_and(|at| at < self.created_at || at > self.updated_at)
            || (self.revision > 0
                && (self.status == CbtStatus::Completed) != self.completed_at.is_some())
        {
            return Err(Error::Cbt);
        }
        Ok(())
    }
    /// Prepare a revision after the caller has checked its source and current revision.
    pub(crate) fn acknowledged(mut self, previous: Option<&Self>, now: i64) -> Result<Self, Error> {
        if previous.map_or(0, |stored| stored.revision) != self.revision {
            return Err(Error::Conflict);
        }
        if let Some(stored) = previous {
            self.created_at = stored.created_at;
            self.date = stored.date.clone();
            self.source_entry_id.clone_from(&stored.source_entry_id);
            self.updated_at = now.max(stored.updated_at);
            self.completed_at = stored.completed_at;
            if stored.completed_at.is_some() {
                self.status = CbtStatus::Completed;
            }
        } else {
            self.created_at = now;
            self.updated_at = now;
            self.completed_at = None;
        }
        if self.status == CbtStatus::Completed && self.completed_at.is_none() {
            self.completed_at = Some(self.updated_at);
        }
        self.revision = self.revision.checked_add(1).ok_or(Error::Conflict)?;
        for prompt in &mut self.retained_prompts {
            if let Some(old) = previous
                .as_ref()
                .and_then(|old| old.retained_prompts.iter().find(|old| old.id == prompt.id))
            {
                prompt.saved_at = old.saved_at;
                prompt.step = old.step;
                prompt.model.clone_from(&old.model);
                prompt.prompt_version.clone_from(&old.prompt_version);
                prompt.source_quote.clone_from(&old.source_quote);
            } else {
                prompt.saved_at = self.updated_at;
            }
        }
        self.validate()?;
        Ok(self)
    }
}
