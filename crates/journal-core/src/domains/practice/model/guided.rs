//! Versioned authored reflection state and bounded answer invariants.
use super::{catalog::guided_catalog, reflection_status::CbtStatus};
use crate::{Error, model::parse_date};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedExercise {
    pub id: String,
    pub date: String,
    pub source_entry_id: Option<String>,
    pub template_id: String,
    pub revision: u32,
    pub step: String,
    pub status: CbtStatus,
    pub answers: BTreeMap<String, String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub include_in_insights: bool,
}
impl GuidedExercise {
    pub fn new(date: &str, template_id: &str, source: Option<&str>) -> Result<Self, Error> {
        let template = guided_catalog().template(template_id).ok_or(Error::Cbt)?;
        let first = template.steps.first().ok_or(Error::Cbt)?;
        Ok(Self {
            id: uuid::Uuid::new_v4().to_string(),
            date: date.into(),
            source_entry_id: source.map(str::to_owned),
            template_id: template_id.into(),
            revision: 0,
            step: first.key.clone(),
            status: CbtStatus::InProgress,
            answers: template
                .steps
                .iter()
                .map(|step| (step.key.clone(), String::new()))
                .collect(),
            created_at: 0,
            updated_at: 0,
            completed_at: None,
            include_in_insights: true,
        })
    }
    fn validate_content(&self) -> Result<(), Error> {
        parse_date(&self.date)?;
        let template = guided_catalog()
            .template(&self.template_id)
            .ok_or(Error::Cbt)?;
        let keys: HashSet<_> = template
            .steps
            .iter()
            .map(|step| step.key.as_str())
            .collect();
        if uuid::Uuid::parse_str(&self.id).is_err()
            || self
                .source_entry_id
                .as_deref()
                .is_some_and(|id| uuid::Uuid::parse_str(id).is_err())
            || !keys.contains(self.step.as_str())
            || self
                .answers
                .iter()
                .any(|(key, text)| !keys.contains(key.as_str()) || text.len() > 100_000)
        {
            return Err(Error::Cbt);
        }
        Ok(())
    }
    pub(crate) fn validate(&self) -> Result<(), Error> {
        self.validate_content()?;
        if self.created_at > self.updated_at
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
    /// Prepare a new revision or recognise an exact edit whose reply was lost.
    pub(crate) fn prepare_update(
        mut self,
        previous: Option<&Self>,
        now: i64,
    ) -> Result<GuidedUpdate, Error> {
        self.validate_content()?;
        if let Some(stored) = previous {
            if self.template_id != stored.template_id
                || self.date != stored.date
                || self.source_entry_id != stored.source_entry_id
            {
                return Err(Error::Conflict);
            }
            // Lost acknowledgements may retry exactly the same edit once, without another revision.
            if stored.revision == self.revision.saturating_add(1)
                && self.answers == stored.answers
                && self.step == stored.step
                && self.status == stored.status
                && self.include_in_insights == stored.include_in_insights
            {
                return Ok(GuidedUpdate::AlreadyAcknowledged(stored.clone()));
            }
        }
        if previous.as_ref().map_or(0, |stored| stored.revision) != self.revision {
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
        self.validate()?;
        Ok(GuidedUpdate::NewRevision(self))
    }
}

/// Concrete reflection decisions; only the application commits a new revision.
pub(crate) enum GuidedUpdate {
    AlreadyAcknowledged(GuidedExercise),
    NewRevision(GuidedExercise),
}
