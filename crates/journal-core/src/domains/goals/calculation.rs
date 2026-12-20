//! One calculation for every permission-aware goal surface; no storage or content analysis.
use super::model::*;
use crate::Error;
use chrono::{DateTime, Days, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalPeriod {
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub days: u32,
    pub milestones: Vec<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalReport {
    pub id: String,
    pub revision: u32,
    pub title: String,
    pub mode: GoalMode,
    pub unit: GoalUnit,
    pub colour: GoalColour,
    pub time_zone: String,
    pub as_of: i64,
    pub started: bool,
    pub periods: Vec<GoalPeriod>,
    pub current_days: u32,
    pub window_from: String,
    pub window_to: String,
    pub reported: u64,
    pub target_amount: u32,
    pub target_days: u32,
    pub urges: u32,
    pub commitments: u32,
    pub celebrations: bool,
    pub reminder_due: bool,
}
fn instant(value: i64) -> Result<DateTime<Utc>, Error> {
    DateTime::from_timestamp(value, 0).ok_or(Error::Goal)
}
pub(crate) fn report(
    goal: &Goal,
    date: Option<&str>,
    now: i64,
) -> Result<Option<GoalReport>, Error> {
    let d = &goal.definition;
    let zone: Tz = d.time_zone.parse().map_err(|_| Error::Goal)?;
    let today = instant(now)?.with_timezone(&zone).date_naive();
    let as_of = if let Some(date) = date {
        let date = crate::model::parse_date(date)?;
        if date > today {
            return Ok(None);
        }
        if date == today {
            now
        } else {
            let end = date.and_hms_opt(23, 59, 59).ok_or(Error::Goal)?;
            let Some(at) = zone.from_local_datetime(&end).latest() else {
                return Ok(None);
            };
            at.timestamp().min(now)
        }
    } else {
        now
    };
    let end_date = instant(as_of)?.with_timezone(&zone).date_naive();
    let first = crate::model::parse_date("0001-01-01")?;
    let from = end_date
        .checked_sub_days(Days::new(u64::from(d.target_days - 1)))
        .filter(|date| *date >= first)
        .unwrap_or(first);
    let start = local_instant(&d.started_local_time, &d.time_zone)?;
    let mut active: Vec<_> = goal
        .events
        .iter()
        .filter(|e| e.voided_at.is_none() && e.occurred_at <= as_of)
        .collect();
    active.sort_by_key(|e| (e.occurred_at, &e.input.id));
    let mut periods = Vec::new();
    let mut previous = start;
    let elapsed = |a: i64, b: i64| -> Result<u32, Error> {
        let n = match d.unit {
            GoalUnit::Completed24Hours => (b - a).max(0) / 86400,
            GoalUnit::LocalCalendarDays => (instant(b)?.with_timezone(&zone).date_naive()
                - instant(a)?.with_timezone(&zone).date_naive())
            .num_days()
            .max(0),
        };
        u32::try_from(n).map_err(|_| Error::Goal)
    };
    if d.mode == GoalMode::Avoid && start <= as_of {
        for event in active
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Lapse)
        {
            let days = elapsed(previous, event.occurred_at)?;
            periods.push(GoalPeriod {
                started_at: previous,
                ended_at: Some(event.occurred_at),
                days,
                milestones: d
                    .milestones
                    .iter()
                    .copied()
                    .filter(|m| *m <= days)
                    .collect(),
            });
            previous = event.occurred_at;
        }
        let days = elapsed(previous, as_of)?;
        periods.push(GoalPeriod {
            started_at: previous,
            ended_at: None,
            days,
            milestones: d
                .milestones
                .iter()
                .copied()
                .filter(|m| *m <= days)
                .collect(),
        });
    }
    let in_window: Vec<_> = active
        .iter()
        .filter(|e| {
            instant(e.occurred_at).is_ok_and(|at| {
                let date = at.with_timezone(&zone).date_naive();
                date >= from && date <= end_date
            })
        })
        .collect();
    let reported = match d.mode {
        GoalMode::Reduce => in_window
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Occurrence)
            .map(|e| u64::from(e.input.amount))
            .sum(),
        GoalMode::Build => in_window
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Activity)
            .map(|e| e.input.local_time[..10].to_owned())
            .collect::<std::collections::HashSet<_>>()
            .len() as u64,
        GoalMode::Avoid => active
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Lapse)
            .count() as u64,
    };
    Ok(Some(GoalReport {
        id: d.id.clone(),
        revision: goal.revision,
        title: d.title.clone(),
        mode: d.mode,
        unit: d.unit,
        colour: d.colour,
        time_zone: d.time_zone.clone(),
        as_of,
        started: start <= as_of,
        current_days: periods.last().map_or(0, |p| p.days),
        periods,
        window_from: from.to_string(),
        window_to: end_date.to_string(),
        reported,
        target_amount: d.target_amount,
        target_days: d.target_days,
        urges: active
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Urge)
            .count() as u32,
        commitments: active
            .iter()
            .filter(|e| e.input.kind == GoalEventKind::Commitment)
            .count() as u32,
        celebrations: d.celebrations,
        reminder_due: start <= as_of
            && date.is_none()
            && goal.reminder_dismissed_at.is_none()
            && !d.reminder_local_time.is_empty()
            && local_instant(&d.reminder_local_time, &d.time_zone)? <= now,
    }))
}
