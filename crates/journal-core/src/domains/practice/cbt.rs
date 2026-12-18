//! User-authored exercises are separate, acknowledged journal aggregates; no model is involved.

use crate::domains::ports::EntryReader;
use crate::{Error, Journal, store::TRASH_RETENTION_SECONDS};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

pub use super::model::reflection_status::CbtStatus;
pub use super::model::thought_record::{CbtAnswer, CbtSession, RetainedCbtPrompt};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtTrashItem {
    pub session: CbtSession,
    pub deleted_at: i64,
    pub expires_at: i64,
}

impl Journal {
    pub fn trash_cbt_session(&self, id: &str, revision: u32, now: i64) -> Result<(), Error> {
        if self.connection.execute("UPDATE cbt_sessions SET trashed_at=?1 WHERE id=?2 AND json_extract(payload,'$.revision')=?3 AND trashed_at IS NULL", params![now,id,revision])? == 1 {
            return Ok(());
        }
        self.cbt_session(id)?;
        Err(Error::Conflict)
    }

    pub fn cbt_trash(&self) -> Result<Vec<CbtTrashItem>, Error> {
        let mut query = self.connection.prepare("SELECT payload,trashed_at FROM cbt_sessions WHERE trashed_at IS NOT NULL ORDER BY trashed_at DESC,id")?;
        query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .map(|row| {
                let (payload, deleted_at) = row?;
                Ok(CbtTrashItem {
                    session: serde_json::from_str(&payload)?,
                    deleted_at,
                    expires_at: deleted_at.saturating_add(TRASH_RETENTION_SECONDS),
                })
            })
            .collect()
    }

    pub fn restore_cbt_session(&self, id: &str, now: i64) -> Result<CbtSession, Error> {
        let transaction = self.write_transaction()?;
        let payload: String = transaction.query_row("SELECT payload FROM cbt_sessions WHERE id=?1 AND trashed_at IS NOT NULL AND trashed_at>?2",params![id,now.saturating_sub(TRASH_RETENTION_SECONDS)],|row| row.get(0)).optional()?.ok_or(Error::NotFound)?;
        let mut session: CbtSession = serde_json::from_str(&payload)?;
        session.revision = session.revision.checked_add(1).ok_or(Error::Conflict)?;
        session.updated_at = now.max(session.updated_at);
        session.validate()?;
        transaction.execute(
            "UPDATE cbt_sessions SET payload=?1,trashed_at=NULL WHERE id=?2",
            params![serde_json::to_string(&session)?, id],
        )?;
        transaction.execute(
            "INSERT INTO cbt_session_history(session_id,revision,payload) VALUES(?1,?2,?3)",
            params![id, session.revision, serde_json::to_string(&session)?],
        )?;
        transaction.commit()?;
        Ok(session)
    }

    pub fn permanently_delete_cbt_session(&self, id: &str) -> Result<(), Error> {
        if self.connection.execute(
            "DELETE FROM cbt_sessions WHERE id=?1 AND trashed_at IS NOT NULL",
            [id],
        )? != 1
        {
            return Err(Error::NotFound);
        }
        self.checkpoint();
        Ok(())
    }

    /// Every acknowledged version, oldest first. Trashing retains history until permanent deletion.
    pub fn cbt_session_history(&self, id: &str) -> Result<Vec<CbtSession>, Error> {
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM cbt_sessions WHERE id=?1)",
            [id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(Error::NotFound);
        }
        let mut query = self.connection.prepare(
            "SELECT payload FROM cbt_session_history WHERE session_id=?1 ORDER BY revision",
        )?;
        query
            .query_map([id], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    pub fn cbt_session(&self, id: &str) -> Result<CbtSession, Error> {
        let payload: String = self
            .connection
            .query_row(
                "SELECT payload FROM cbt_sessions WHERE id=?1 AND trashed_at IS NULL",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        Ok(serde_json::from_str(&payload)?)
    }

    pub fn cbt_sessions(&self) -> Result<Vec<CbtSession>, Error> {
        let mut query = self.connection.prepare(
            "SELECT payload FROM cbt_sessions WHERE trashed_at IS NULL ORDER BY json_extract(payload,'$.createdAt') DESC,id",
        )?;
        query
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|row| Ok(serde_json::from_str(&row?)?))
            .collect()
    }

    /// Advances one optimistic revision in a transaction. Creation/completion timestamps belong
    /// to the authority and cannot be rewritten by a caller editing an answer.
    pub fn save_cbt_session(&self, session: CbtSession, now: i64) -> Result<CbtSession, Error> {
        let transaction = self.write_transaction()?;
        let session = self.write_cbt_session(&transaction, session, now)?;
        transaction.commit()?;
        Ok(session)
    }

    pub(crate) fn write_cbt_session(
        &self,
        transaction: &rusqlite::Connection,
        session: CbtSession,
        now: i64,
    ) -> Result<CbtSession, Error> {
        let existing: Option<(String, Option<i64>)> = transaction
            .query_row(
                "SELECT payload,trashed_at FROM cbt_sessions WHERE id=?1",
                [&session.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if existing
            .as_ref()
            .is_some_and(|(_, trashed)| trashed.is_some())
        {
            return Err(Error::NotFound);
        }
        let previous: Option<CbtSession> = existing
            .map(|(payload, _)| serde_json::from_str(&payload))
            .transpose()?;
        if previous.as_ref().map_or(0, |stored| stored.revision) != session.revision {
            return Err(Error::Conflict);
        }
        if previous.is_none() {
            if let Some(source) = &session.source_entry_id {
                EntryReader::active_entry(self, source)?;
            }
        }
        let session = session.acknowledged(previous.as_ref(), now)?;
        transaction.execute(
            "INSERT INTO cbt_sessions(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",
            params![session.id, serde_json::to_string(&session)?],
        )?;
        transaction.execute(
            "INSERT INTO cbt_session_history(session_id,revision,payload) VALUES(?1,?2,?3)",
            params![
                session.id,
                session.revision,
                serde_json::to_string(&session)?
            ],
        )?;
        Ok(session)
    }
}

/// Restores only validated aggregates and a complete, ordered history ending in that aggregate.
/// Backup table definitions never become the live schema.
pub(crate) fn copy_records(
    staged: &rusqlite::Connection,
    canonical: &rusqlite::Connection,
) -> Result<(), Error> {
    let mut sessions = staged.prepare("SELECT id,payload,trashed_at FROM cbt_sessions")?;
    let mut histories = staged.prepare(
        "SELECT revision,payload FROM cbt_session_history WHERE session_id=?1 ORDER BY revision",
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
        let session: CbtSession = serde_json::from_str(&payload)?;
        session.validate()?;
        if session.id != id || session.revision == 0 {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO cbt_sessions(id,payload,trashed_at) VALUES(?1,?2,?3)",
            params![id, payload, trashed_at],
        )?;
        let mut previous: Option<CbtSession> = None;
        for row in histories.query_map([&id], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
        })? {
            let (revision, payload) = row?;
            let historical: CbtSession = serde_json::from_str(&payload)?;
            historical.validate()?;
            if historical.id != id
                || historical.revision != revision
                || revision
                    != previous
                        .as_ref()
                        .map_or(1, |old| old.revision.saturating_add(1))
                || historical.date != session.date
                || historical.source_entry_id != session.source_entry_id
                || historical.created_at != session.created_at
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
                "INSERT INTO cbt_session_history(session_id,revision,payload) VALUES(?1,?2,?3)",
                params![id, revision, payload],
            )?;
            previous = Some(historical);
            copied_history += 1;
        }
        if previous.as_ref() != Some(&session) {
            return Err(Error::Restore);
        }
    }
    let total: i64 = staged.query_row("SELECT count(*) FROM cbt_session_history", [], |row| {
        row.get(0)
    })?;
    if total != copied_history {
        return Err(Error::Restore);
    }
    Ok(())
}
