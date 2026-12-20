//! Goal persistence is independent of journal entry, annotation and provider writes.
use super::{
    calculation::{GoalReport, report},
    model::*,
};
use crate::{
    Error, Journal,
    store::{next_revision, payload},
};
use rusqlite::{Connection, params};
fn read(connection: &Connection, id: &str) -> Result<Option<Goal>, Error> {
    payload(connection, "SELECT payload FROM goals WHERE id=?1", [id])
}
fn all(connection: &Connection) -> Result<Vec<Goal>, Error> {
    let mut query = connection.prepare("SELECT payload FROM goals ORDER BY id")?;
    let mut goals = Vec::new();
    for value in query.query_map([], |row| row.get::<_, String>(0))? {
        goals.push(serde_json::from_str(&value?)?);
    }
    Ok(goals)
}
impl Journal {
    pub(crate) fn reading_goals(&self) -> Result<Vec<Goal>, Error> {
        Ok(self
            .goals()?
            .into_iter()
            .filter(|g| g.definition.visibility.allows(GoalSurface::Goals))
            .collect())
    }
    pub(crate) fn reading_goal_evidence(
        &self,
        id: &str,
        revision: u32,
        date: &str,
        now: i64,
    ) -> Result<Option<GoalReport>, Error> {
        let goal = read(&self.connection, id)?
            .filter(|g| g.definition.visibility.allows(GoalSurface::Goals))
            .ok_or(Error::NotFound)?;
        if goal.revision != revision {
            return Err(Error::Conflict);
        }
        report(&goal, Some(date), now)
    }
    pub fn goals(&self) -> Result<Vec<Goal>, Error> {
        all(&self.connection)
    }
    pub fn holds_goal_records(&self) -> Result<bool, Error> {
        Ok(self
            .connection
            .query_row("SELECT EXISTS(SELECT 1 FROM goal_ids)", [], |row| {
                row.get(0)
            })?)
    }
    pub fn goal_reports(
        &self,
        surface: GoalSurface,
        date: Option<&str>,
        now: i64,
    ) -> Result<Vec<GoalReport>, Error> {
        let mut reports = Vec::new();
        for goal in self
            .goals()?
            .iter()
            .filter(|g| g.definition.visibility.allows(surface))
        {
            if let Some(report) = report(goal, date, now)? {
                reports.push(report);
            }
        }
        Ok(reports)
    }
    pub fn change_goal(&self, change: GoalChange, now: i64) -> Result<Goal, Error> {
        let (id, revision) = change.identity();
        uuid(id)?;
        let transaction = self.write_transaction()?;
        let mut goal = match read(&transaction, id)? {
            Some(goal) => goal,
            None => {
                let GoalChange::Save {
                    definition,
                    revision: 0,
                } = &change
                else {
                    return Err(Error::NotFound);
                };
                definition.validate()?;
                let exists: bool = transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM goal_ids WHERE id=?1)",
                    [id],
                    |r| r.get(0),
                )?;
                if exists {
                    return Err(Error::NotFound);
                }
                transaction.execute("INSERT INTO goal_ids(id) VALUES(?1)", [id])?;
                Goal {
                    definition: definition.clone(),
                    revision: 0,
                    created_at: now,
                    updated_at: now,
                    creation_fingerprint: fingerprint(definition)?,
                    reminder_dismissed_at: None,
                    events: vec![],
                    audit: vec![],
                }
            }
        };
        // Stable creation/event identities make lost acknowledgements safe without undoing corrections.
        if revision == 0
            && goal.revision > 0
            && let GoalChange::Save { definition, .. } = &change
            && goal.creation_fingerprint == fingerprint(definition)?
        {
            return Ok(goal);
        }
        if let GoalChange::Record {
            event,
            confirmed_lapse,
            ..
        } = &change
            && let Some(old) = goal.events.iter().find(|e| e.input.id == event.id)
        {
            if old.request_fingerprint == fingerprint(event)?
                && (event.kind != GoalEventKind::Lapse || *confirmed_lapse)
            {
                return Ok(goal);
            }
            return Err(Error::Conflict);
        }
        let next = next_revision(goal.revision, revision)?;
        match change {
            GoalChange::Save { definition, .. } => {
                definition.validate()?;
                if !goal.events.is_empty()
                    && (definition.mode != goal.definition.mode
                        || definition.unit != goal.definition.unit
                        || definition.time_zone != goal.definition.time_zone
                        || goal
                            .definition
                            .milestones
                            .iter()
                            .any(|m| !definition.milestones.contains(m)))
                {
                    return Err(Error::Goal);
                }
                let old_start = local_instant(
                    &goal.definition.started_local_time,
                    &goal.definition.time_zone,
                )?;
                if definition.reminder_local_time != goal.definition.reminder_local_time {
                    goal.reminder_dismissed_at = None;
                }
                goal.definition = definition;
                goal.audit(
                    now,
                    if goal.revision == 0 {
                        "created"
                    } else {
                        "settingsChanged"
                    },
                    None,
                );
                if let Some(audit) = goal.audit.last_mut() {
                    audit.previous_at = Some(old_start);
                }
            }
            GoalChange::Record {
                event,
                confirmed_lapse,
                ..
            } => {
                if event.kind == GoalEventKind::Lapse && !confirmed_lapse {
                    return Err(Error::Goal);
                }
                let at = event.instant(&goal.definition, now)?;
                let record = GoalEvent {
                    request_fingerprint: fingerprint(&event)?,
                    input: event,
                    occurred_at: at,
                    created_at: now,
                    updated_at: now,
                    voided_at: None,
                };
                goal.audit(now, "recorded", Some(&record));
                goal.events.push(record);
            }
            GoalChange::Correct {
                event,
                voided,
                confirmed_lapse,
                ..
            } => {
                let at = event.instant(&goal.definition, now)?;
                let index = goal
                    .events
                    .iter()
                    .position(|e| e.input.id == event.id)
                    .ok_or(Error::NotFound)?;
                let old = goal.events[index].clone();
                if old.input.kind != event.kind
                    || (event.kind == GoalEventKind::Lapse && !voided && !confirmed_lapse)
                {
                    return Err(Error::Goal);
                }
                goal.audit(now, if voided { "undone" } else { "corrected" }, Some(&old));
                goal.events[index] = GoalEvent {
                    input: event,
                    occurred_at: at,
                    updated_at: now,
                    voided_at: voided.then_some(now),
                    ..old
                };
            }
            GoalChange::DismissReminder { .. } => {
                goal.reminder_dismissed_at = Some(now);
                goal.audit(now, "reminderDismissed", None);
            }
        }
        goal.revision = next;
        goal.updated_at = now;
        goal.validate()?;
        transaction.execute("INSERT INTO goals(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", params![goal.definition.id, serde_json::to_string(&goal)?])?;
        transaction.commit()?;
        Ok(goal)
    }
    pub fn delete_goal(&self, id: &str, revision: u32) -> Result<(), Error> {
        let transaction = self.write_transaction()?;
        if let Some(goal) = read(&transaction, id)? {
            next_revision(goal.revision, revision)?;
            transaction.execute("DELETE FROM goals WHERE id=?1", [id])?;
        }
        transaction.commit()?;
        self.checkpoint();
        Ok(())
    }
}
pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut ids = staged.prepare("SELECT id FROM goal_ids")?;
    for id in ids.query_map([], |row| row.get::<_, String>(0))? {
        let id = id?;
        uuid(&id)?;
        canonical.execute("INSERT INTO goal_ids(id) VALUES(?1)", [id])?;
    }
    let mut query = staged.prepare("SELECT id,payload FROM goals")?;
    for row in query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, payload) = row?;
        let goal: Goal = serde_json::from_str(&payload)?;
        goal.validate()?;
        if goal.definition.id != id {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO goals(id,payload) VALUES(?1,?2)",
            params![id, payload],
        )?;
    }
    Ok(())
}
