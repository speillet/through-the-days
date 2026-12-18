//! Authored action-plan state and invariants.
use super::schedule::{schedule_instant, valid_recorded_time};
use crate::{Error, model::parse_date};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtPlanKind {
    Activation,
    ProblemSolving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtEffort {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtOutcome {
    Done,
    Partly,
    NotYet,
    NoLongerRelevant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtActionPlan {
    pub id: String,
    pub date: String,
    pub session_id: Option<String>,
    pub source_entry_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guided_exercise_id: Option<String>,
    pub revision: u32,
    pub kind: CbtPlanKind,
    pub step: String,
    pub prediction: String,
    pub effort: Option<CbtEffort>,
    pub problem: String,
    pub controllable: String,
    pub uncontrollable: String,
    pub options: [String; 3],
    pub obstacles: String,
    pub adaptation: String,
    pub planned_local_time: String,
    pub planned_time_zone: String,
    pub planned_at: Option<i64>,
    pub review_local_time: String,
    pub review_time_zone: String,
    pub review_at: Option<i64>,
    pub reminder_enabled: bool,
    pub reminder_consumed_at: Option<i64>,
    pub outcome: Option<CbtOutcome>,
    pub observation: String,
    pub lesson: String,
    pub outcome_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub include_in_insights: bool,
}

impl CbtActionPlan {
    pub fn new(date: &str, kind: CbtPlanKind, session_id: Option<&str>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            date: date.into(),
            session_id: session_id.map(str::to_owned),
            source_entry_id: None,
            guided_exercise_id: None,
            revision: 0,
            kind,
            step: String::new(),
            prediction: String::new(),
            effort: None,
            problem: String::new(),
            controllable: String::new(),
            uncontrollable: String::new(),
            options: std::array::from_fn(|_| String::new()),
            obstacles: String::new(),
            adaptation: String::new(),
            planned_local_time: String::new(),
            planned_time_zone: "UTC".into(),
            planned_at: None,
            review_local_time: String::new(),
            review_time_zone: "UTC".into(),
            review_at: None,
            reminder_enabled: false,
            reminder_consumed_at: None,
            outcome: None,
            observation: String::new(),
            lesson: String::new(),
            outcome_at: None,
            created_at: 0,
            updated_at: 0,
            include_in_insights: true,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), Error> {
        parse_date(&self.date)?;
        if uuid::Uuid::parse_str(&self.id).is_err()
            || (self.session_id.is_some() && self.guided_exercise_id.is_some())
            || [
                &self.session_id,
                &self.source_entry_id,
                &self.guided_exercise_id,
            ]
            .into_iter()
            .flatten()
            .any(|id| uuid::Uuid::parse_str(id).is_err())
            || [
                &self.step,
                &self.prediction,
                &self.problem,
                &self.controllable,
                &self.uncontrollable,
                &self.obstacles,
                &self.adaptation,
                &self.observation,
                &self.lesson,
            ]
            .into_iter()
            .any(|text| text.len() > 100_000)
            || self.options.iter().any(|text| text.len() > 100_000)
            || self.created_at > self.updated_at
            || self
                .outcome_at
                .is_some_and(|at| at < self.created_at || at > self.updated_at)
            || self
                .reminder_consumed_at
                .is_some_and(|at| at < self.created_at || at > self.updated_at)
            || (self.outcome.is_some() && self.outcome_at.is_none())
            || !valid_recorded_time(
                &self.review_local_time,
                &self.review_time_zone,
                self.review_at,
            )
            || !valid_recorded_time(
                &self.planned_local_time,
                &self.planned_time_zone,
                self.planned_at,
            )
            || (self.reminder_enabled && self.review_at.is_none())
        {
            return Err(Error::Cbt);
        }
        Ok(())
    }

    /// Apply domain state after the caller has resolved any initial source reference.
    pub(crate) fn acknowledged(
        mut self,
        previous: Option<&Self>,
        now: i64,
        consume_reminder: bool,
    ) -> Result<Self, Error> {
        if previous.map_or(0, |stored| stored.revision) != self.revision {
            return Err(Error::Conflict);
        }
        if let Some(stored) = previous {
            self.created_at = stored.created_at;
            self.date.clone_from(&stored.date);
            self.session_id.clone_from(&stored.session_id);
            self.guided_exercise_id
                .clone_from(&stored.guided_exercise_id);
            self.source_entry_id.clone_from(&stored.source_entry_id);
            self.updated_at = now.max(stored.updated_at);
            self.outcome_at = stored.outcome_at;
            self.reminder_consumed_at = stored.reminder_consumed_at;
        } else {
            self.created_at = now;
            self.updated_at = now;
            self.outcome_at = None;
            self.reminder_consumed_at = None;
        }
        if self.outcome.is_some() && self.outcome_at.is_none() {
            self.outcome_at = Some(self.updated_at);
        }
        self.review_at = schedule_instant(
            &self.review_local_time,
            &self.review_time_zone,
            previous.as_ref().map(|old| {
                (
                    old.review_local_time.as_str(),
                    old.review_time_zone.as_str(),
                    old.review_at,
                )
            }),
        )?;
        self.planned_at = schedule_instant(
            &self.planned_local_time,
            &self.planned_time_zone,
            previous.as_ref().map(|old| {
                (
                    old.planned_local_time.as_str(),
                    old.planned_time_zone.as_str(),
                    old.planned_at,
                )
            }),
        )?;
        if consume_reminder {
            if !self.reminder_enabled
                || self.reminder_consumed_at.is_some()
                || self.review_at.is_none_or(|at| at > now)
            {
                return Err(Error::Cbt);
            }
            self.reminder_consumed_at = Some(self.updated_at);
        }
        self.revision = self.revision.checked_add(1).ok_or(Error::Conflict)?;
        self.validate()?;
        Ok(self)
    }
}
