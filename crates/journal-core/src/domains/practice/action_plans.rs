//! A person's small actions, predictions and later observations; intentions never imply outcomes.

use crate::domains::ports::EntryReader;
use crate::{Error, Journal, store::TRASH_RETENTION_SECONDS};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

pub use super::model::action_plan::{CbtActionPlan, CbtEffort, CbtOutcome, CbtPlanKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtPlanTrashItem {
    pub plan: CbtActionPlan,
    pub deleted_at: i64,
    pub expires_at: i64,
}

impl Journal {
    /// Trashed authored records also deserve a safety backup before a restore replaces them.
    pub fn holds_cbt_records(&self) -> Result<bool, Error> {
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM cbt_sessions) OR EXISTS(SELECT 1 FROM cbt_action_plans) OR EXISTS(SELECT 1 FROM cbt_practice_paths) OR EXISTS(SELECT 1 FROM guided_exercises)",
            [],
            |row| row.get(0),
        )?)
    }

    pub fn trash_cbt_action_plan(&self, id: &str, revision: u32, now: i64) -> Result<(), Error> {
        if self.connection.execute(
            "UPDATE cbt_action_plans SET trashed_at=?1 WHERE id=?2 AND json_extract(payload,'$.revision')=?3 AND trashed_at IS NULL",
            params![now,id,revision],
        )? == 1 { return Ok(()); }
        self.cbt_action_plan(id)?;
        Err(Error::Conflict)
    }

    pub fn cbt_plan_trash(&self) -> Result<Vec<CbtPlanTrashItem>, Error> {
        let mut query = self.connection.prepare(
            "SELECT payload,trashed_at FROM cbt_action_plans WHERE trashed_at IS NOT NULL ORDER BY trashed_at DESC,id",
        )?;
        query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .map(|row| {
                let (payload, deleted_at) = row?;
                Ok(CbtPlanTrashItem {
                    plan: serde_json::from_str(&payload)?,
                    deleted_at,
                    expires_at: deleted_at.saturating_add(TRASH_RETENTION_SECONDS),
                })
            })
            .collect()
    }

    pub fn restore_cbt_action_plan(&self, id: &str, now: i64) -> Result<CbtActionPlan, Error> {
        let transaction = self.write_transaction()?;
        let payload: String = transaction.query_row(
            "SELECT payload FROM cbt_action_plans WHERE id=?1 AND trashed_at IS NOT NULL AND trashed_at>?2",
            params![id,now.saturating_sub(TRASH_RETENTION_SECONDS)], |row| row.get(0),
        ).optional()?.ok_or(Error::NotFound)?;
        let mut plan: CbtActionPlan = serde_json::from_str(&payload)?;
        plan.revision = plan.revision.checked_add(1).ok_or(Error::Conflict)?;
        plan.updated_at = now.max(plan.updated_at);
        plan.validate()?;
        let payload = serde_json::to_string(&plan)?;
        transaction.execute(
            "UPDATE cbt_action_plans SET payload=?1,trashed_at=NULL WHERE id=?2",
            params![payload, id],
        )?;
        transaction.execute(
            "INSERT INTO cbt_plan_history(plan_id,revision,payload) VALUES(?1,?2,?3)",
            params![id, plan.revision, payload],
        )?;
        transaction.commit()?;
        Ok(plan)
    }

    pub fn permanently_delete_cbt_action_plan(&self, id: &str) -> Result<(), Error> {
        if self.connection.execute(
            "DELETE FROM cbt_action_plans WHERE id=?1 AND trashed_at IS NOT NULL",
            [id],
        )? != 1
        {
            return Err(Error::NotFound);
        }
        self.checkpoint();
        Ok(())
    }

    /// Read only: an eligible reminder is consumed only after the person reviews or skips it.
    pub fn cbt_review_reminders(&self, now: i64) -> Result<Vec<CbtActionPlan>, Error> {
        Ok(self
            .cbt_action_plans()?
            .into_iter()
            .filter(|plan| {
                plan.reminder_enabled
                    && plan.reminder_consumed_at.is_none()
                    && plan.review_at.is_some_and(|at| at <= now)
                    && !matches!(
                        plan.outcome,
                        Some(CbtOutcome::Done | CbtOutcome::NoLongerRelevant)
                    )
            })
            .collect())
    }

    pub fn dismiss_cbt_review_reminder(
        &self,
        id: &str,
        revision: u32,
        now: i64,
    ) -> Result<CbtActionPlan, Error> {
        let mut plan = self.cbt_action_plan(id)?;
        plan.revision = revision;
        self.persist_cbt_plan(plan, now, true)
    }

    pub fn cbt_action_plan(&self, id: &str) -> Result<CbtActionPlan, Error> {
        let payload: String = self
            .connection
            .query_row(
                "SELECT payload FROM cbt_action_plans WHERE id=?1 AND trashed_at IS NULL",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        Ok(serde_json::from_str(&payload)?)
    }

    pub fn cbt_action_plans(&self) -> Result<Vec<CbtActionPlan>, Error> {
        let mut query = self.connection.prepare(
            "SELECT payload FROM cbt_action_plans WHERE trashed_at IS NULL ORDER BY json_extract(payload,'$.createdAt') DESC,id",
        )?;
        query
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    pub fn cbt_action_plan_history(&self, id: &str) -> Result<Vec<CbtActionPlan>, Error> {
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM cbt_action_plans WHERE id=?1)",
            [id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(Error::NotFound);
        }
        let mut query = self
            .connection
            .prepare("SELECT payload FROM cbt_plan_history WHERE plan_id=?1 ORDER BY revision")?;
        query
            .query_map([id], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    pub fn save_cbt_action_plan(
        &self,
        plan: CbtActionPlan,
        now: i64,
    ) -> Result<CbtActionPlan, Error> {
        self.persist_cbt_plan(plan, now, false)
    }

    fn persist_cbt_plan(
        &self,
        plan: CbtActionPlan,
        now: i64,
        consume_reminder: bool,
    ) -> Result<CbtActionPlan, Error> {
        let transaction = self.write_transaction()?;
        let plan = self.write_cbt_plan(&transaction, plan, now, consume_reminder)?;
        transaction.commit()?;
        Ok(plan)
    }

    pub(crate) fn write_cbt_plan(
        &self,
        transaction: &rusqlite::Connection,
        mut plan: CbtActionPlan,
        now: i64,
        consume_reminder: bool,
    ) -> Result<CbtActionPlan, Error> {
        let existing: Option<(String, Option<i64>)> = transaction
            .query_row(
                "SELECT payload,trashed_at FROM cbt_action_plans WHERE id=?1",
                [&plan.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if existing
            .as_ref()
            .is_some_and(|(_, trashed)| trashed.is_some())
        {
            return Err(Error::NotFound);
        }
        let previous: Option<CbtActionPlan> = existing
            .map(|(payload, _)| serde_json::from_str(&payload))
            .transpose()?;
        if previous.as_ref().map_or(0, |stored| stored.revision) != plan.revision {
            return Err(Error::Conflict);
        }
        if previous.is_none() {
            if let Some(session) = &plan.session_id {
                plan.source_entry_id = self.cbt_session(session)?.source_entry_id;
            } else if let Some(guided) = &plan.guided_exercise_id {
                plan.source_entry_id = self.guided_exercise(guided)?.source_entry_id;
            } else if let Some(entry) = &plan.source_entry_id {
                EntryReader::active_entry(self, entry)?;
            }
        }
        let plan = plan.acknowledged(previous.as_ref(), now, consume_reminder)?;
        let payload = serde_json::to_string(&plan)?;
        transaction.execute(
            "INSERT INTO cbt_action_plans(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",
            params![plan.id, payload],
        )?;
        transaction.execute(
            "INSERT INTO cbt_plan_history(plan_id,revision,payload) VALUES(?1,?2,?3)",
            params![plan.id, plan.revision, payload],
        )?;
        if previous.is_none() {
            let path: Option<String> = if let Some(session) = &plan.session_id {
                transaction.query_row("SELECT link.practice_id FROM cbt_practice_links link JOIN cbt_practice_paths path ON path.id=link.practice_id WHERE link.session_id=?1 AND path.trashed_at IS NULL",[session],|row|row.get(0)).optional()?
            } else if let Some(guided) = &plan.guided_exercise_id {
                transaction.query_row("SELECT link.practice_id FROM cbt_practice_links link JOIN cbt_practice_paths path ON path.id=link.practice_id WHERE link.guided_id=?1 AND path.trashed_at IS NULL",[guided],|row|row.get(0)).optional()?
            } else {
                None
            };
            if let Some(path) = path {
                transaction.execute("INSERT INTO cbt_practice_operations(operation_id,practice_id,record_id,exercise,attempt_date) VALUES(?1,?2,?1,?3,?4)",params![plan.id,path,if plan.kind==CbtPlanKind::Activation {"smallAction"} else {"problemSolving"},plan.date])?;
                transaction.execute("INSERT INTO cbt_practice_links(operation_id,practice_id,session_id,plan_id) VALUES(?1,?2,NULL,?3)",params![plan.id,path,plan.id])?;
            }
        }
        Ok(plan)
    }
}

pub(crate) fn copy_records(
    staged: &rusqlite::Connection,
    canonical: &rusqlite::Connection,
) -> Result<(), Error> {
    let mut plans = staged.prepare("SELECT id,payload,trashed_at FROM cbt_action_plans")?;
    let mut histories = staged.prepare(
        "SELECT revision,payload FROM cbt_plan_history WHERE plan_id=?1 ORDER BY revision",
    )?;
    let mut copied = 0_i64;
    for row in plans.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
        ))
    })? {
        let (id, payload, trashed_at) = row?;
        let plan: CbtActionPlan = serde_json::from_str(&payload)?;
        plan.validate()?;
        if let Some(guided) = &plan.guided_exercise_id {
            let known: bool = canonical.query_row(
                "SELECT EXISTS(SELECT 1 FROM guided_exercise_ids WHERE id=?1)",
                [guided],
                |row| row.get(0),
            )?;
            if !known {
                return Err(Error::Restore);
            }
        }
        if plan.id != id || plan.revision == 0 {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO cbt_action_plans(id,payload,trashed_at) VALUES(?1,?2,?3)",
            params![id, payload, trashed_at],
        )?;
        let mut previous: Option<CbtActionPlan> = None;
        for row in histories.query_map([&id], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
        })? {
            let (revision, payload) = row?;
            let historical: CbtActionPlan = serde_json::from_str(&payload)?;
            historical.validate()?;
            if historical.id != id
                || historical.revision != revision
                || revision
                    != previous
                        .as_ref()
                        .map_or(1, |old| old.revision.saturating_add(1))
                || historical.date != plan.date
                || historical.guided_exercise_id != plan.guided_exercise_id
                || historical.session_id != plan.session_id
                || historical.source_entry_id != plan.source_entry_id
                || historical.created_at != plan.created_at
                || previous.as_ref().is_some_and(|old| {
                    old.updated_at > historical.updated_at
                        || old
                            .outcome_at
                            .is_some_and(|at| historical.outcome_at != Some(at))
                        || old
                            .reminder_consumed_at
                            .is_some_and(|at| historical.reminder_consumed_at != Some(at))
                })
            {
                return Err(Error::Restore);
            }
            canonical.execute(
                "INSERT INTO cbt_plan_history(plan_id,revision,payload) VALUES(?1,?2,?3)",
                params![id, revision, payload],
            )?;
            previous = Some(historical);
            copied += 1;
        }
        if previous.as_ref() != Some(&plan) {
            return Err(Error::Restore);
        }
    }
    let total: i64 = staged.query_row("SELECT count(*) FROM cbt_plan_history", [], |row| {
        row.get(0)
    })?;
    if total != copied {
        return Err(Error::Restore);
    }
    Ok(())
}
