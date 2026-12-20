//! Guided reflection application, identities, SQLite history and recovery.
pub use super::model::catalog::{GuidedCatalog, GuidedStep, GuidedTemplate, guided_catalog};
pub use super::model::guided::GuidedExercise;
use super::model::guided::GuidedUpdate;
use crate::domains::ports::EntryReader;
use crate::{Error, Journal, store::TRASH_RETENTION_SECONDS};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedTrashItem {
    pub exercise: GuidedExercise,
    pub deleted_at: i64,
    pub expires_at: i64,
}
impl Journal {
    pub fn trash_guided_exercise(&self, id: &str, revision: u32, now: i64) -> Result<(), Error> {
        if self.connection.execute("UPDATE guided_exercises SET trashed_at=?1 WHERE id=?2 AND json_extract(payload,'$.revision')=?3 AND trashed_at IS NULL", params![now,id,revision])? == 1 {
            return Ok(());
        }
        self.guided_exercise(id)?;
        Err(Error::Conflict)
    }

    pub fn guided_trash(&self) -> Result<Vec<GuidedTrashItem>, Error> {
        let mut query = self.connection.prepare("SELECT payload,trashed_at FROM guided_exercises WHERE trashed_at IS NOT NULL ORDER BY trashed_at DESC,id")?;
        query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .map(|row| {
                let (payload, deleted_at) = row?;
                Ok(GuidedTrashItem {
                    exercise: serde_json::from_str(&payload)?,
                    deleted_at,
                    expires_at: deleted_at.saturating_add(TRASH_RETENTION_SECONDS),
                })
            })
            .collect()
    }

    pub fn restore_guided_exercise(&self, id: &str, now: i64) -> Result<GuidedExercise, Error> {
        let transaction = self.write_transaction()?;
        let payload: String = transaction.query_row("SELECT payload FROM guided_exercises WHERE id=?1 AND trashed_at IS NOT NULL AND trashed_at>?2",params![id,now.saturating_sub(TRASH_RETENTION_SECONDS)],|row| row.get(0)).optional()?.ok_or(Error::NotFound)?;
        let mut exercise: GuidedExercise = serde_json::from_str(&payload)?;
        exercise.revision = exercise.revision.checked_add(1).ok_or(Error::Conflict)?;
        exercise.updated_at = now.max(exercise.updated_at);
        exercise.validate()?;
        transaction.execute(
            "UPDATE guided_exercises SET payload=?1,trashed_at=NULL WHERE id=?2",
            params![serde_json::to_string(&exercise)?, id],
        )?;
        transaction.execute(
            "INSERT INTO guided_exercise_history(exercise_id,revision,payload) VALUES(?1,?2,?3)",
            params![id, exercise.revision, serde_json::to_string(&exercise)?],
        )?;
        transaction.commit()?;
        Ok(exercise)
    }

    pub fn permanently_delete_guided_exercise(&self, id: &str) -> Result<(), Error> {
        if self.connection.execute(
            "DELETE FROM guided_exercises WHERE id=?1 AND trashed_at IS NOT NULL",
            [id],
        )? != 1
        {
            return Err(Error::NotFound);
        }
        self.checkpoint();
        Ok(())
    }

    /// Every acknowledged version, oldest first. Trashing retains history until permanent deletion.
    pub fn guided_exercise_history(&self, id: &str) -> Result<Vec<GuidedExercise>, Error> {
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM guided_exercises WHERE id=?1)",
            [id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(Error::NotFound);
        }
        let mut query = self.connection.prepare(
            "SELECT payload FROM guided_exercise_history WHERE exercise_id=?1 ORDER BY revision",
        )?;
        query
            .query_map([id], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    pub fn guided_exercise(&self, id: &str) -> Result<GuidedExercise, Error> {
        let payload: String = self
            .connection
            .query_row(
                "SELECT payload FROM guided_exercises WHERE id=?1 AND trashed_at IS NULL",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        Ok(serde_json::from_str(&payload)?)
    }

    pub fn guided_exercises(&self) -> Result<Vec<GuidedExercise>, Error> {
        let mut query = self.connection.prepare(
            "SELECT payload FROM guided_exercises WHERE trashed_at IS NULL ORDER BY json_extract(payload,'$.createdAt') DESC,id",
        )?;
        query
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    /// Advances one optimistic revision in a transaction. Creation/completion timestamps belong
    /// to the authority and cannot be rewritten by a caller editing an answer.
    pub fn save_guided_exercise(
        &self,
        exercise: GuidedExercise,
        now: i64,
    ) -> Result<GuidedExercise, Error> {
        let transaction = self.write_transaction()?;
        let exercise = self.write_guided_exercise(&transaction, exercise, now)?;
        transaction.commit()?;
        Ok(exercise)
    }

    pub(crate) fn write_guided_exercise(
        &self,
        transaction: &rusqlite::Connection,
        exercise: GuidedExercise,
        now: i64,
    ) -> Result<GuidedExercise, Error> {
        let existing: Option<(String, Option<i64>)> = transaction
            .query_row(
                "SELECT payload,trashed_at FROM guided_exercises WHERE id=?1",
                [&exercise.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if existing
            .as_ref()
            .is_some_and(|(_, trashed)| trashed.is_some())
        {
            return Err(Error::NotFound);
        }
        let previous: Option<GuidedExercise> = existing
            .map(|(payload, _)| serde_json::from_str(&payload))
            .transpose()?;
        let exercise = match exercise.prepare_update(previous.as_ref(), now)? {
            GuidedUpdate::AlreadyAcknowledged(stored) => return Ok(stored),
            GuidedUpdate::NewRevision(exercise) => exercise,
        };
        if previous.is_none() {
            let known: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM guided_exercise_ids WHERE id=?1)",
                [&exercise.id],
                |row| row.get(0),
            )?;
            if known {
                return Err(Error::NotFound);
            }
            transaction.execute(
                "INSERT INTO guided_exercise_ids(id) VALUES(?1)",
                [&exercise.id],
            )?;
            if let Some(source) = &exercise.source_entry_id {
                EntryReader::active_entry(self, source)?;
            }
        }
        transaction.execute(
            "INSERT INTO guided_exercises(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",
            params![exercise.id, serde_json::to_string(&exercise)?],
        )?;
        transaction.execute(
            "INSERT INTO guided_exercise_history(exercise_id,revision,payload) VALUES(?1,?2,?3)",
            params![
                exercise.id,
                exercise.revision,
                serde_json::to_string(&exercise)?
            ],
        )?;
        Ok(exercise)
    }
}

/// Restores only validated aggregates and a complete, ordered history ending in that aggregate.
/// Backup table definitions never become the live schema.
pub(crate) fn copy_records(
    staged: &rusqlite::Connection,
    canonical: &rusqlite::Connection,
) -> Result<(), Error> {
    let mut identifiers = staged.prepare("SELECT id FROM guided_exercise_ids")?;
    for id in identifiers.query_map([], |row| row.get::<_, String>(0))? {
        let id = id?;
        if uuid::Uuid::parse_str(&id).is_err() {
            return Err(Error::Restore);
        }
        canonical.execute("INSERT INTO guided_exercise_ids(id) VALUES(?1)", [&id])?;
    }
    let mut sessions = staged.prepare("SELECT id,payload,trashed_at FROM guided_exercises")?;
    let mut histories = staged.prepare(
        "SELECT revision,payload FROM guided_exercise_history WHERE exercise_id=?1 ORDER BY revision",
    )?;
    let mut copied_history: i64 = 0;
    for row in sessions.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
        ))
    })? {
        let (id, payload, trashed_at) = row?;
        let exercise: GuidedExercise = serde_json::from_str(&payload)?;
        exercise.validate()?;
        let known: bool = canonical.query_row(
            "SELECT EXISTS(SELECT 1 FROM guided_exercise_ids WHERE id=?1)",
            [&id],
            |row| row.get(0),
        )?;
        if !known || exercise.id != id || exercise.revision == 0 {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO guided_exercises(id,payload,trashed_at) VALUES(?1,?2,?3)",
            params![id, payload, trashed_at],
        )?;
        let mut previous: Option<GuidedExercise> = None;
        for row in histories.query_map([&id], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
        })? {
            let (revision, payload) = row?;
            let historical: GuidedExercise = serde_json::from_str(&payload)?;
            historical.validate()?;
            if historical.id != id
                || historical.revision != revision
                || revision
                    != previous
                        .as_ref()
                        .map_or(1, |old| old.revision.saturating_add(1))
                || historical.template_id != exercise.template_id
                || historical.date != exercise.date
                || historical.source_entry_id != exercise.source_entry_id
                || historical.created_at != exercise.created_at
                || previous.as_ref().is_some_and(|old| {
                    old.updated_at > historical.updated_at
                        || old
                            .completed_at
                            .is_some_and(|at| historical.completed_at != Some(at))
                })
            {
                return Err(Error::Restore);
            }
            canonical.execute(
                "INSERT INTO guided_exercise_history(exercise_id,revision,payload) VALUES(?1,?2,?3)",
                params![id, revision, payload],
            )?;
            previous = Some(historical);
            copied_history += 1;
        }
        if previous.as_ref() != Some(&exercise) {
            return Err(Error::Restore);
        }
    }
    let total: i64 =
        staged.query_row("SELECT count(*) FROM guided_exercise_history", [], |row| {
            row.get(0)
        })?;
    if total != copied_history {
        return Err(Error::Restore);
    }
    Ok(())
}

fn action_fingerprint(guided_id: &str, revision: u32, step: &str) -> String {
    use sha2::{Digest, Sha256};
    let input = format!("{guided_id}:{revision}:{}:{step}", step.len());
    format!("{:x}", Sha256::digest(input.as_bytes()))
}

impl Journal {
    /// A finite plan is created only after the caller previews and explicitly confirms its authored step.
    pub fn create_action_from_guided(
        &self,
        guided_id: &str,
        revision: u32,
        operation_id: &str,
        step: &str,
        now: i64,
    ) -> Result<crate::CbtActionPlan, Error> {
        let tx = self.write_transaction()?;
        let fingerprint = action_fingerprint(guided_id, revision, step);
        let existing: Option<(String, String, String)> = tx.query_row("SELECT guided_id,plan_id,request_fingerprint FROM guided_plan_operations WHERE operation_id=?1", [operation_id], |row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))).optional()?;
        if let Some((owner, plan, original)) = existing {
            if owner != guided_id || original != fingerprint {
                return Err(Error::Conflict);
            }
            return self.cbt_action_plan(&plan);
        }
        if uuid::Uuid::parse_str(operation_id).is_err()
            || step.trim().is_empty()
            || step.len() > 100_000
        {
            return Err(Error::Cbt);
        }
        let exercise = self.guided_exercise(guided_id)?;
        if exercise.revision != revision {
            return Err(Error::Conflict);
        }
        let mut plan =
            crate::CbtActionPlan::new(&exercise.date, crate::CbtPlanKind::Activation, None);
        plan.guided_exercise_id = Some(guided_id.into());
        plan.step = step.into();
        let zone = self.preferences().unwrap_or_default().time_zone;
        plan.planned_time_zone.clone_from(&zone);
        plan.review_time_zone = zone;
        let plan = self.write_cbt_plan(&tx, plan, now, false)?;
        tx.execute("INSERT INTO guided_plan_operations(operation_id,guided_id,plan_id,guided_revision,request_fingerprint) VALUES(?1,?2,?3,?4,?5)", params![operation_id,guided_id,plan.id,revision,fingerprint])?;
        tx.commit()?;
        Ok(plan)
    }
}

/// Operation tombstones prevent acknowledgement retries from recreating a removed plan.
pub(crate) fn copy_action_operations(
    staged: &rusqlite::Connection,
    canonical: &rusqlite::Connection,
) -> Result<(), Error> {
    let mut query = staged.prepare("SELECT operation_id,guided_id,plan_id,guided_revision,request_fingerprint FROM guided_plan_operations")?;
    for row in query.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, u32>(3)?,
            row.get::<_, String>(4)?,
        ))
    })? {
        let (operation, guided, plan, revision, fingerprint) = row?;
        if [&operation, &guided, &plan]
            .iter()
            .any(|id| uuid::Uuid::parse_str(id).is_err())
            || fingerprint.len() != 64
            || !fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(Error::Restore);
        }
        let known: bool = canonical.query_row("SELECT EXISTS(SELECT 1 FROM guided_exercise_history WHERE exercise_id=?1 AND revision=?2)", params![guided,revision], |row|row.get(0))?;
        if !known {
            return Err(Error::Restore);
        }
        let payload: Option<String> = canonical
            .query_row(
                "SELECT payload FROM cbt_plan_history WHERE plan_id=?1 AND revision=1",
                [&plan],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(payload) = payload {
            let stored: crate::CbtActionPlan = serde_json::from_str(&payload)?;
            if stored.guided_exercise_id.as_deref() != Some(guided.as_str())
                || action_fingerprint(&guided, revision, &stored.step) != fingerprint
            {
                return Err(Error::Restore);
            }
        }
        canonical.execute("INSERT INTO guided_plan_operations(operation_id,guided_id,plan_id,guided_revision,request_fingerprint) VALUES(?1,?2,?3,?4,?5)", params![operation,guided,plan,revision,fingerprint])?;
    }
    Ok(())
}
