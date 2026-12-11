//! Independent self-reported goals. No journal text or analysis dependencies.
use crate::Error;
use chrono::{NaiveDateTime, TimeZone};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalMode {
    Avoid,
    Reduce,
    Build,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalUnit {
    Completed24Hours,
    LocalCalendarDays,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalColour {
    Iris,
    Sage,
    Amber,
    Rose,
    Slate,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalSurface {
    Goals,
    Today,
    Calendar,
    Book,
    Export,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalVisibility {
    pub goals: bool,
    pub today: bool,
    pub calendar: bool,
    pub book: bool,
    pub exports: bool,
}
impl GoalVisibility {
    pub fn allows(&self, surface: GoalSurface) -> bool {
        match surface {
            GoalSurface::Goals => self.goals,
            GoalSurface::Today => self.today,
            GoalSurface::Calendar => self.calendar,
            GoalSurface::Book => self.book,
            GoalSurface::Export => self.exports,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalDefinition {
    pub id: String,
    pub title: String,
    pub mode: GoalMode,
    pub started_local_time: String,
    pub time_zone: String,
    pub unit: GoalUnit,
    pub target_amount: u32,
    pub target_days: u32,
    pub reason: String,
    pub colour: GoalColour,
    pub visibility: GoalVisibility,
    pub milestones: Vec<u32>,
    pub celebrations: bool,
    pub reminder_local_time: String,
}
impl GoalDefinition {
    pub fn new(title: &str, local_time: &str, time_zone: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            mode: GoalMode::Avoid,
            started_local_time: local_time.into(),
            time_zone: time_zone.into(),
            unit: GoalUnit::Completed24Hours,
            target_amount: 3,
            target_days: 7,
            reason: String::new(),
            colour: GoalColour::Iris,
            visibility: GoalVisibility {
                goals: true,
                today: false,
                calendar: false,
                book: false,
                exports: false,
            },
            milestones: vec![1, 3, 7, 14, 30, 60, 90],
            celebrations: true,
            reminder_local_time: String::new(),
        }
    }
    pub(crate) fn validate(&self) -> Result<(), Error> {
        uuid(&self.id)?;
        if self.title.trim().is_empty()
            || self.title.len() > 400
            || self.reason.len() > 8000
            || !(1..=365).contains(&self.target_days)
            || self.target_amount > 1_000_000
            || (self.mode == GoalMode::Build
                && (self.target_amount == 0 || self.target_amount > self.target_days))
            || self.milestones.len() > 50
            || self.milestones.iter().any(|m| *m == 0 || *m > 36500)
            || self.milestones.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(Error::Goal);
        }
        local_instant(&self.started_local_time, &self.time_zone)?;
        if !self.reminder_local_time.is_empty() {
            local_instant(&self.reminder_local_time, &self.time_zone)?;
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalEventKind {
    Lapse,
    Occurrence,
    Activity,
    Urge,
    Commitment,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalEventInput {
    pub id: String,
    pub kind: GoalEventKind,
    pub local_time: String,
    pub amount: u32,
    pub notes: String,
}
impl GoalEventInput {
    pub fn new(kind: GoalEventKind, local_time: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            kind,
            local_time: local_time.into(),
            amount: 1,
            notes: String::new(),
        }
    }
    pub(crate) fn instant(&self, goal: &GoalDefinition, now: i64) -> Result<i64, Error> {
        uuid(&self.id)?;
        let at = local_instant(&self.local_time, &goal.time_zone)?;
        if at < local_instant(&goal.started_local_time, &goal.time_zone)?
            || at > now
            || self.notes.len() > 8000
            || self.amount == 0
            || self.amount > 1_000_000
            || (self.kind != GoalEventKind::Occurrence && self.amount != 1)
            || !matches!(
                (goal.mode, self.kind),
                (_, GoalEventKind::Urge | GoalEventKind::Commitment)
                    | (GoalMode::Avoid, GoalEventKind::Lapse)
                    | (GoalMode::Reduce, GoalEventKind::Occurrence)
                    | (GoalMode::Build, GoalEventKind::Activity)
            )
        {
            return Err(Error::Goal);
        }
        Ok(at)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalEvent {
    pub input: GoalEventInput,
    pub occurred_at: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub voided_at: Option<i64>,
    pub request_fingerprint: String,
}
/// Content-free corrections retain old timing/amount/state, never duplicate old notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalAudit {
    pub at: i64,
    pub action: String,
    pub event_id: Option<String>,
    pub previous_at: Option<i64>,
    pub previous_amount: Option<u32>,
    pub previous_voided: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Goal {
    pub definition: GoalDefinition,
    pub revision: u32,
    pub created_at: i64,
    pub updated_at: i64,
    pub creation_fingerprint: String,
    pub reminder_dismissed_at: Option<i64>,
    pub events: Vec<GoalEvent>,
    pub audit: Vec<GoalAudit>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum GoalChange {
    Save {
        definition: GoalDefinition,
        revision: u32,
    },
    Record {
        goal_id: String,
        revision: u32,
        event: GoalEventInput,
        confirmed_lapse: bool,
    },
    Correct {
        goal_id: String,
        revision: u32,
        event: GoalEventInput,
        voided: bool,
        confirmed_lapse: bool,
    },
    DismissReminder {
        goal_id: String,
        revision: u32,
    },
}
impl GoalChange {
    pub(crate) fn identity(&self) -> (&str, u32) {
        match self {
            Self::Save {
                definition,
                revision,
            } => (&definition.id, *revision),
            Self::Record {
                goal_id, revision, ..
            }
            | Self::Correct {
                goal_id, revision, ..
            }
            | Self::DismissReminder { goal_id, revision } => (goal_id, *revision),
        }
    }
}
pub(crate) fn uuid(id: &str) -> Result<(), Error> {
    uuid::Uuid::parse_str(id)
        .map(|_| ())
        .map_err(|_| Error::Goal)
}
pub(crate) fn fingerprint(value: &impl Serialize) -> Result<String, Error> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(value)?)))
}
pub(crate) fn local_instant(value: &str, zone: &str) -> Result<i64, Error> {
    let zone: Tz = zone.parse().map_err(|_| Error::Goal)?;
    if value.len() != 16 {
        return Err(Error::Goal);
    }
    crate::model::parse_date(value.get(..10).ok_or(Error::Goal)?).map_err(|_| Error::Goal)?;
    let local = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M").map_err(|_| Error::Goal)?;
    zone.from_local_datetime(&local)
        .single()
        .map(|d| d.timestamp())
        .ok_or(Error::Goal)
}
impl Goal {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        self.definition.validate()?;
        if self.revision == 0
            || self.creation_fingerprint.len() != 64
            || self.events.len() > 100_000
            || self.audit.len() != self.revision as usize
            || self.updated_at < self.created_at
        {
            return Err(Error::Goal);
        }
        let mut ids = std::collections::HashSet::new();
        for event in &self.events {
            if !ids.insert(&event.input.id)
                || event.input.instant(&self.definition, self.updated_at)? != event.occurred_at
                || event.request_fingerprint.len() != 64
                || !event
                    .request_fingerprint
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
                || event.created_at < self.created_at
                || event.updated_at < event.created_at
                || event.updated_at > self.updated_at
                || event
                    .voided_at
                    .is_some_and(|at| at < event.created_at || at > self.updated_at)
            {
                return Err(Error::Goal);
            }
        }
        for audit in &self.audit {
            if !matches!(
                audit.action.as_str(),
                "created"
                    | "settingsChanged"
                    | "recorded"
                    | "corrected"
                    | "undone"
                    | "reminderDismissed"
            ) || audit.at < self.created_at
                || audit.at > self.updated_at
                || audit.event_id.as_ref().is_some_and(|id| !ids.contains(id))
            {
                return Err(Error::Goal);
            }
        }
        Ok(())
    }
    pub(crate) fn audit(&mut self, now: i64, action: &str, old: Option<&GoalEvent>) {
        self.audit.push(GoalAudit {
            at: now,
            action: action.into(),
            event_id: old.map(|e| e.input.id.clone()),
            previous_at: old.map(|e| e.occurred_at),
            previous_amount: old.map(|e| e.input.amount),
            previous_voided: old.map(|e| e.voided_at.is_some()),
        });
    }
}
