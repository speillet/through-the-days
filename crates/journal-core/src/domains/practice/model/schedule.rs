//! Shared civil-time policy for independent Practice records.
use crate::{Error, model::parse_date};
use chrono::{NaiveDateTime, TimeZone};

fn local_instant(local: &str, zone: &str) -> Result<Option<i64>, Error> {
    let zone: chrono_tz::Tz = zone.parse().map_err(|_| Error::Cbt)?;
    if local.is_empty() {
        return Ok(None);
    }
    if local.len() != 16 {
        return Err(Error::Cbt);
    }
    parse_date(local.get(..10).ok_or(Error::Cbt)?)?;
    let local = NaiveDateTime::parse_from_str(local, "%Y-%m-%dT%H:%M").map_err(|_| Error::Cbt)?;
    // An ambiguous or nonexistent clock-change time needs a different explicit choice.
    zone.from_local_datetime(&local)
        .single()
        .map(|instant| Some(instant.timestamp()))
        .ok_or(Error::Cbt)
}

/// Validate saved intent without resolving it against a different version of time-zone rules.
pub(crate) fn valid_recorded_time(local: &str, zone: &str, at: Option<i64>) -> bool {
    if zone.parse::<chrono_tz::Tz>().is_err() || local.is_empty() != at.is_none() {
        return false;
    }
    if local.is_empty() {
        return true;
    }
    local.len() == 16
        && local.get(..10).is_some_and(|date| parse_date(date).is_ok())
        && NaiveDateTime::parse_from_str(local, "%Y-%m-%dT%H:%M").is_ok()
        && at.is_some_and(|instant| chrono::DateTime::from_timestamp(instant, 0).is_some())
}

/// Only an explicit time/zone change recalculates a previously acknowledged schedule.
pub(crate) fn schedule_instant(
    local: &str,
    zone: &str,
    previous: Option<(&str, &str, Option<i64>)>,
) -> Result<Option<i64>, Error> {
    if let Some((old_local, old_zone, at)) = previous
        && local == old_local
        && zone == old_zone
    {
        return Ok(at);
    }
    local_instant(local, zone)
}
