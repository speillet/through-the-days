//! Durable practice containers; existing worksheets/plans remain the only answer authorities.
use crate::{
    CbtActionPlan, CbtExercise, CbtHypothesis, CbtPlanKind, CbtSession, CbtSourceManifest,
    CbtSourceSelection, Error, Journal, Slot, model::parse_date, store::TRASH_RETENTION_SECONDS,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtPracticeStatus {
    Active,
    Paused,
    Finished,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtTargetOrigin {
    Person,
    AiAccepted,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtRetainedSource {
    pub selection: CbtSourceSelection,
    pub date: String,
    pub slot: Slot,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtRetainedAnalysis {
    pub model: String,
    pub prompt_version: String,
    pub schema_version: String,
    pub hypothesis: CbtHypothesis,
    pub sources: Vec<CbtRetainedSource>,
}
impl CbtRetainedAnalysis {
    pub fn from_manifest(
        model: &str,
        prompt: &str,
        schema: &str,
        hypothesis: CbtHypothesis,
        manifest: &CbtSourceManifest,
    ) -> Result<Self, Error> {
        hypothesis.validate(manifest)?;
        Ok(Self {
            model: model.into(),
            prompt_version: prompt.into(),
            schema_version: schema.into(),
            hypothesis,
            sources: manifest
                .sources
                .iter()
                .map(|s| CbtRetainedSource {
                    selection: s.selection(),
                    date: s.date.clone(),
                    slot: s.slot,
                })
                .collect(),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtPractice {
    pub id: String,
    pub revision: u32,
    pub target: String,
    pub target_origin: CbtTargetOrigin,
    pub exercise: CbtExercise,
    pub notes: String,
    pub status: CbtPracticeStatus,
    pub review_local_time: String,
    pub review_time_zone: String,
    pub review_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub finished_at: Option<i64>,
    pub analysis: Option<CbtRetainedAnalysis>,
}
impl CbtPractice {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if Uuid::parse_str(&self.id).is_err()
            || self.revision == 0
            || self.target.len() > 10_000
            || self.notes.len() > 100_000
            || (self.target.trim().is_empty()
                && (self.target_origin == CbtTargetOrigin::Person || self.analysis.is_some()))
            || self.created_at > self.updated_at
            || self
                .finished_at
                .is_some_and(|at| at < self.created_at || at > self.updated_at)
            || (self.status == CbtPracticeStatus::Finished && self.finished_at.is_none())
            || !CbtActionPlan::valid_recorded_time(
                &self.review_local_time,
                &self.review_time_zone,
                self.review_at,
            )
        {
            return Err(Error::Cbt);
        }
        if let Some(analysis) = &self.analysis {
            analysis.hypothesis.validate_shape()?;
            if analysis.model.is_empty()
                || analysis.model.len() > 128
                || analysis.prompt_version.is_empty()
                || analysis.prompt_version.len() > 64
                || analysis.schema_version.is_empty()
                || analysis.schema_version.len() > 64
                || analysis.sources.is_empty()
                || analysis.sources.len() > 196
            {
                return Err(Error::Cbt);
            }
            for source in &analysis.sources {
                parse_date(&source.date)?;
                if Uuid::parse_str(&source.selection.entry_id).is_err()
                    || source.selection.revision == 0
                {
                    return Err(Error::Cbt);
                }
            }
            for quote in analysis.hypothesis.quotes() {
                let index = quote
                    .source
                    .strip_prefix("source-")
                    .and_then(|n| n.parse::<usize>().ok())
                    .ok_or(Error::Cbt)?;
                if index == 0
                    || index > analysis.sources.len()
                    || quote.quote.trim().is_empty()
                    || quote.quote.chars().count() > 280
                {
                    return Err(Error::Cbt);
                }
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtPracticeStart {
    pub operation_id: String,
    pub target: String,
    pub date: String,
    pub exercise: CbtExercise,
    pub analysis: Option<CbtRetainedAnalysis>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtPracticeAttempt {
    pub session: Option<CbtSession>,
    pub plan: Option<CbtActionPlan>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtPracticeCreated {
    pub practice: CbtPractice,
    pub attempt: CbtPracticeAttempt,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtPracticeTrash {
    pub practice: CbtPractice,
    pub deleted_at: i64,
    pub expires_at: i64,
}

fn read(connection: &Connection, id: &str, active: bool) -> Result<CbtPractice, Error> {
    let payload: String = connection
        .query_row(
            "SELECT payload FROM cbt_practice_paths WHERE id=?1 AND (?2=0 OR trashed_at IS NULL)",
            params![id, active],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(Error::NotFound)?;
    Ok(serde_json::from_str(&payload)?)
}
pub(crate) fn write(connection: &Connection, path: &CbtPractice) -> Result<(), Error> {
    path.validate()?;
    let payload = serde_json::to_string(path)?;
    connection.execute(
        "UPDATE cbt_practice_paths SET payload=?2 WHERE id=?1",
        params![path.id, payload],
    )?;
    connection.execute(
        "INSERT INTO cbt_practice_history(practice_id,revision,payload) VALUES(?1,?2,?3)",
        params![path.id, path.revision, payload],
    )?;
    Ok(())
}
impl Journal {
    fn visible_practice(&self, mut path: CbtPractice) -> CbtPractice {
        if path
            .analysis
            .as_ref()
            .is_some_and(|analysis| self.analysis_manifest(analysis).is_err())
        {
            path.analysis = None;
            if path.target_origin == CbtTargetOrigin::AiAccepted {
                path.target.clear();
            }
        }
        path
    }
    pub fn analysis_manifest(
        &self,
        analysis: &CbtRetainedAnalysis,
    ) -> Result<CbtSourceManifest, Error> {
        let manifest = self.cbt_source_manifest(
            &analysis
                .sources
                .iter()
                .map(|s| s.selection.clone())
                .collect::<Vec<_>>(),
        )?;
        if manifest
            .sources
            .iter()
            .zip(&analysis.sources)
            .any(|(a, b)| a.selection() != b.selection || a.date != b.date || a.slot != b.slot)
        {
            return Err(Error::Conflict);
        }
        analysis.hypothesis.validate(&manifest)?;
        Ok(manifest)
    }
    pub fn cbt_practice(&self, id: &str) -> Result<CbtPractice, Error> {
        Ok(self.visible_practice(read(&self.connection, id, true)?))
    }
    pub fn cbt_practices(&self) -> Result<Vec<CbtPractice>, Error> {
        let mut query=self.connection.prepare("SELECT payload FROM cbt_practice_paths WHERE trashed_at IS NULL ORDER BY json_extract(payload,'$.createdAt') DESC,id")?;
        query
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|row| Ok(self.visible_practice(serde_json::from_str(&row?)?)))
            .collect()
    }
    pub fn cbt_practice_history(&self, id: &str) -> Result<Vec<CbtPractice>, Error> {
        read(&self.connection, id, false)?;
        let mut query = self.connection.prepare(
            "SELECT payload FROM cbt_practice_history WHERE practice_id=?1 ORDER BY revision",
        )?;
        query
            .query_map([id], |row| row.get::<_, String>(0))?
            .map(|row| Ok(self.visible_practice(serde_json::from_str(&row?)?)))
            .collect()
    }
    pub fn create_cbt_practice(
        &self,
        start: CbtPracticeStart,
        now: i64,
    ) -> Result<CbtPracticeCreated, Error> {
        let tx = self.write_transaction()?;
        let found: Option<String> = tx
            .query_row(
                "SELECT id FROM cbt_practice_paths WHERE operation_id=?1",
                [&start.operation_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = found {
            return Ok(CbtPracticeCreated {
                practice: self.cbt_practice(&id)?,
                attempt: self
                    .practice_operation(&start.operation_id)?
                    .ok_or(Error::NotFound)?,
            });
        }
        if Uuid::parse_str(&start.operation_id).is_err() || start.target.trim().is_empty() {
            return Err(Error::Cbt);
        }
        parse_date(&start.date)?;
        if let Some(analysis) = &start.analysis {
            self.analysis_manifest(analysis)?;
        }
        let id = Uuid::new_v4().to_string();
        let primary = start
            .analysis
            .as_ref()
            .and_then(|a| a.sources.first())
            .map(|s| s.selection.entry_id.as_str());
        let target_origin = if start
            .analysis
            .as_ref()
            .is_some_and(|analysis| analysis.hypothesis.target() == start.target)
        {
            CbtTargetOrigin::AiAccepted
        } else {
            CbtTargetOrigin::Person
        };
        let path = CbtPractice {
            id: id.clone(),
            revision: 1,
            target: start.target,
            target_origin,
            exercise: start.exercise,
            notes: String::new(),
            status: CbtPracticeStatus::Active,
            review_local_time: String::new(),
            review_time_zone: "UTC".into(),
            review_at: None,
            created_at: now,
            updated_at: now,
            finished_at: None,
            analysis: start.analysis.clone(),
        };
        path.validate()?;
        tx.execute(
            "INSERT INTO cbt_practice_paths(id,operation_id,payload) VALUES(?1,?2,?3)",
            params![id, start.operation_id, serde_json::to_string(&path)?],
        )?;
        write(&tx, &path)?;
        let attempt = self.write_practice_attempt(
            &tx,
            &id,
            &start.date,
            start.exercise,
            &start.operation_id,
            primary,
            now,
        )?;
        tx.commit()?;
        Ok(CbtPracticeCreated {
            practice: path,
            attempt,
        })
    }
    pub fn save_cbt_practice(&self, mut path: CbtPractice, now: i64) -> Result<CbtPractice, Error> {
        let tx = self.write_transaction()?;
        let previous = read(&tx, &path.id, true)?;
        if previous.revision != path.revision {
            return Err(Error::Conflict);
        }
        // Provenance is immutable; a hidden AI-derived target must not be erased by saving notes.
        if previous.target_origin == CbtTargetOrigin::AiAccepted
            && path.target_origin == CbtTargetOrigin::AiAccepted
            && (path.target.is_empty() || previous.analysis.is_none())
        {
            path.target = previous.target.clone();
        }
        path.target_origin =
            if path.target_origin == CbtTargetOrigin::Person || path.target != previous.target {
                CbtTargetOrigin::Person
            } else {
                previous.target_origin
            };
        path.analysis = previous.analysis;
        path.created_at = previous.created_at;
        path.updated_at = now.max(previous.updated_at);
        path.finished_at = previous
            .finished_at
            .or_else(|| (path.status == CbtPracticeStatus::Finished).then_some(path.updated_at));
        path.review_at = CbtActionPlan::schedule_instant(
            &path.review_local_time,
            &path.review_time_zone,
            Some((
                &previous.review_local_time,
                &previous.review_time_zone,
                previous.review_at,
            )),
        )?;
        path.revision = path.revision.checked_add(1).ok_or(Error::Conflict)?;
        write(&tx, &path)?;
        tx.commit()?;
        Ok(self.visible_practice(path))
    }
    /// Remove generated material from every revision without removing authored practice.
    pub fn clear_cbt_practice_analysis(
        &self,
        id: &str,
        revision: u32,
        now: i64,
    ) -> Result<CbtPractice, Error> {
        let tx = self.write_transaction()?;
        let mut path = read(&tx, id, true)?;
        if path.revision != revision {
            return Err(Error::Conflict);
        }
        let mut query =
            tx.prepare("SELECT revision,payload FROM cbt_practice_history WHERE practice_id=?1")?;
        let versions = query
            .query_map([id], |row| {
                Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(query);
        for (revision, payload) in versions {
            let mut old: CbtPractice = serde_json::from_str(&payload)?;
            old.analysis = None;
            if old.target_origin == CbtTargetOrigin::AiAccepted {
                old.target.clear();
            }
            tx.execute(
                "UPDATE cbt_practice_history SET payload=?3 WHERE practice_id=?1 AND revision=?2",
                params![id, revision, serde_json::to_string(&old)?],
            )?;
        }
        path.analysis = None;
        if path.target_origin == CbtTargetOrigin::AiAccepted {
            path.target.clear();
        }
        path.revision = path.revision.checked_add(1).ok_or(Error::Conflict)?;
        path.updated_at = now.max(path.updated_at);
        write(&tx, &path)?;
        tx.commit()?;
        Ok(path)
    }
    fn practice_operation(&self, operation: &str) -> Result<Option<CbtPracticeAttempt>, Error> {
        let link: Option<(Option<String>, Option<String>)> = self
            .connection
            .query_row(
                "SELECT session_id,plan_id FROM cbt_practice_links WHERE operation_id=?1",
                [operation],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if link.is_none() {
            let removed: bool = self.connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM cbt_practice_operations WHERE operation_id=?1)",
                [operation],
                |row| row.get(0),
            )?;
            if removed {
                return Err(Error::NotFound);
            }
        }
        link.map(|(session, plan)| {
            Ok(CbtPracticeAttempt {
                session: session
                    .as_deref()
                    .map(|id| self.cbt_session(id))
                    .transpose()?,
                plan: plan
                    .as_deref()
                    .map(|id| self.cbt_action_plan(id))
                    .transpose()?,
            })
        })
        .transpose()
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "one transaction owns the existing exercise write and its typed association"
    )]
    fn write_practice_attempt(
        &self,
        tx: &Connection,
        path: &str,
        date: &str,
        exercise: CbtExercise,
        operation: &str,
        source: Option<&str>,
        now: i64,
    ) -> Result<CbtPracticeAttempt, Error> {
        let (session, plan) = match exercise {
            CbtExercise::ThoughtRecord => (
                Some(self.write_cbt_session(tx, CbtSession::thought_record(date, source), now)?),
                None,
            ),
            CbtExercise::SmallAction | CbtExercise::ProblemSolving => {
                let mut plan = CbtActionPlan::new(
                    date,
                    if exercise == CbtExercise::SmallAction {
                        CbtPlanKind::Activation
                    } else {
                        CbtPlanKind::ProblemSolving
                    },
                    None,
                );
                plan.source_entry_id = source.map(str::to_owned);
                // Unreadable display settings use the existing read-only defaults (D-016).
                let zone = self.preferences().unwrap_or_default().time_zone;
                plan.planned_time_zone.clone_from(&zone);
                plan.review_time_zone = zone;
                (None, Some(self.write_cbt_plan(tx, plan, now, false)?))
            }
        };
        let record = session
            .as_ref()
            .map(|s| s.id.as_str())
            .or_else(|| plan.as_ref().map(|p| p.id.as_str()))
            .ok_or(Error::Cbt)?;
        tx.execute("INSERT INTO cbt_practice_operations(operation_id,practice_id,record_id,exercise,attempt_date) VALUES(?1,?2,?3,?4,?5)",params![operation,path,record,serde_json::to_value(exercise)?.as_str(),date])?;
        tx.execute("INSERT INTO cbt_practice_links(operation_id,practice_id,session_id,plan_id) VALUES(?1,?2,?3,?4)",params![operation,path,session.as_ref().map(|s|&s.id),plan.as_ref().map(|p|&p.id)])?;
        Ok(CbtPracticeAttempt { session, plan })
    }
    pub fn create_cbt_practice_attempt(
        &self,
        id: &str,
        revision: u32,
        date: &str,
        exercise: CbtExercise,
        operation: &str,
        now: i64,
    ) -> Result<CbtPracticeAttempt, Error> {
        let tx = self.write_transaction()?;
        if let Some(attempt) = self.practice_operation(operation)? {
            let owner: String = tx.query_row(
                "SELECT practice_id FROM cbt_practice_links WHERE operation_id=?1",
                [operation],
                |row| row.get(0),
            )?;
            if owner != id {
                return Err(Error::Conflict);
            }
            read(&tx, id, true)?;
            return Ok(attempt);
        }
        if Uuid::parse_str(operation).is_err() {
            return Err(Error::Cbt);
        }
        let path = read(&tx, id, true)?;
        if path.revision != revision {
            return Err(Error::Conflict);
        }
        let attempt = self.write_practice_attempt(&tx, id, date, exercise, operation, None, now)?;
        tx.commit()?;
        Ok(attempt)
    }
    pub fn cbt_practice_attempts(&self, id: &str) -> Result<Vec<CbtPracticeAttempt>, Error> {
        read(&self.connection, id, true)?;
        let mut query = self.connection.prepare(
            "SELECT operation_id FROM cbt_practice_links WHERE practice_id=?1 ORDER BY rowid",
        )?;
        let operations = query
            .query_map([id], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut attempts = Vec::new();
        for operation in operations {
            match self.practice_operation(&operation) {
                Ok(Some(attempt)) => attempts.push(attempt),
                Ok(None) | Err(Error::NotFound) => {}
                Err(error) => return Err(error),
            }
        }
        attempts.sort_by(|a, b| {
            let key = |a: &CbtPracticeAttempt| {
                a.session
                    .as_ref()
                    .map(|s| s.date.clone())
                    .or_else(|| a.plan.as_ref().map(|p| p.date.clone()))
                    .unwrap_or_default()
            };
            key(a).cmp(&key(b))
        });
        Ok(attempts)
    }
    pub fn trash_cbt_practice(&self, id: &str, revision: u32, now: i64) -> Result<(), Error> {
        let tx = self.write_transaction()?;
        let path = read(&tx, id, true)?;
        if path.revision != revision {
            return Err(Error::Conflict);
        }
        tx.execute(
            "UPDATE cbt_practice_paths SET trashed_at=?2 WHERE id=?1",
            params![id, now],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn cbt_practice_trash(&self) -> Result<Vec<CbtPracticeTrash>, Error> {
        let mut query=self.connection.prepare("SELECT payload,trashed_at FROM cbt_practice_paths WHERE trashed_at IS NOT NULL ORDER BY trashed_at DESC,id")?;
        query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .map(|row| {
                let (payload, at) = row?;
                Ok(CbtPracticeTrash {
                    practice: self.visible_practice(serde_json::from_str(&payload)?),
                    deleted_at: at,
                    expires_at: at.saturating_add(TRASH_RETENTION_SECONDS),
                })
            })
            .collect()
    }
    pub fn restore_cbt_practice(&self, id: &str, now: i64) -> Result<CbtPractice, Error> {
        let tx = self.write_transaction()?;
        let deleted: Option<i64> = tx
            .query_row(
                "SELECT trashed_at FROM cbt_practice_paths WHERE id=?1",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        if deleted.is_none_or(|at| at <= now.saturating_sub(TRASH_RETENTION_SECONDS)) {
            return Err(Error::NotFound);
        }
        let mut path = read(&tx, id, false)?;
        path.revision = path.revision.checked_add(1).ok_or(Error::Conflict)?;
        path.updated_at = now.max(path.updated_at);
        tx.execute(
            "UPDATE cbt_practice_paths SET trashed_at=NULL WHERE id=?1",
            [id],
        )?;
        write(&tx, &path)?;
        tx.commit()?;
        Ok(self.visible_practice(path))
    }
    pub fn permanently_delete_cbt_practice(&self, id: &str) -> Result<(), Error> {
        if self.connection.execute(
            "DELETE FROM cbt_practice_paths WHERE id=?1 AND trashed_at IS NOT NULL",
            [id],
        )? != 1
        {
            return Err(Error::NotFound);
        }
        self.checkpoint();
        Ok(())
    }
}

/// A permanently removed source cannot survive in current or historical generated content.
pub(crate) fn scrub_missing_analysis(connection: &Connection) -> Result<(), Error> {
    for table in ["cbt_practice_paths", "cbt_practice_history"] {
        let mut query = connection.prepare(&format!("SELECT rowid,payload FROM {table}"))?;
        let rows = query
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (rowid, payload) in rows {
            let mut path: CbtPractice = serde_json::from_str(&payload)?;
            let mut missing = false;
            if let Some(analysis) = &path.analysis {
                for source in &analysis.sources {
                    let exists: bool = connection.query_row(
                        "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE id=?1)",
                        [&source.selection.entry_id],
                        |row| row.get(0),
                    )?;
                    if !exists {
                        missing = true;
                        break;
                    }
                }
            }
            if missing {
                path.analysis = None;
                if path.target_origin == CbtTargetOrigin::AiAccepted {
                    path.target.clear();
                }
                connection.execute(
                    &format!("UPDATE {table} SET payload=?2 WHERE rowid=?1"),
                    params![rowid, serde_json::to_string(&path)?],
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut query =
        staged.prepare("SELECT id,operation_id,payload,trashed_at FROM cbt_practice_paths")?;
    let mut total_history = 0_i64;
    for row in query.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, Option<i64>>(3)?,
        ))
    })? {
        let (id, operation, payload, trashed) = row?;
        let path: CbtPractice = serde_json::from_str(&payload)?;
        path.validate()?;
        if path.id != id || Uuid::parse_str(&operation).is_err() {
            return Err(Error::Restore);
        }
        canonical.execute("INSERT INTO cbt_practice_paths(id,operation_id,payload,trashed_at) VALUES(?1,?2,?3,?4)",params![id,operation,payload,trashed])?;
        let mut history=staged.prepare("SELECT revision,payload FROM cbt_practice_history WHERE practice_id=?1 ORDER BY revision")?;
        let mut previous: Option<CbtPractice> = None;
        for row in history.query_map([&id], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, String>(1)?))
        })? {
            let (revision, payload) = row?;
            let old: CbtPractice = serde_json::from_str(&payload)?;
            old.validate()?;
            if old.id != id
                || old.revision != revision
                || old.created_at != path.created_at
                || revision
                    != previous
                        .as_ref()
                        .map_or(1, |prior| prior.revision.saturating_add(1))
                || previous.as_ref().is_some_and(|prior| {
                    prior.updated_at > old.updated_at
                        || prior
                            .finished_at
                            .is_some_and(|at| old.finished_at != Some(at))
                })
            {
                return Err(Error::Restore);
            }
            if let Some(analysis) = &old.analysis {
                for source in &analysis.sources {
                    let exists: bool = canonical.query_row(
                        "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE id=?1)",
                        [&source.selection.entry_id],
                        |row| row.get(0),
                    )?;
                    if !exists {
                        return Err(Error::Restore);
                    }
                }
            }
            canonical.execute(
                "INSERT INTO cbt_practice_history(practice_id,revision,payload) VALUES(?1,?2,?3)",
                params![id, revision, payload],
            )?;
            previous = Some(old);
            total_history += 1;
        }
        if previous.as_ref() != Some(&path) {
            return Err(Error::Restore);
        }
    }
    let expected: i64 =
        staged.query_row("SELECT count(*) FROM cbt_practice_history", [], |row| {
            row.get(0)
        })?;
    if expected != total_history {
        return Err(Error::Restore);
    }
    let mut operations=staged.prepare("SELECT operation_id,practice_id,record_id,exercise,attempt_date FROM cbt_practice_operations")?;
    for row in operations.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
        ))
    })? {
        let (operation, practice, record, exercise, date) = row?;
        if Uuid::parse_str(&operation).is_err()
            || Uuid::parse_str(&record).is_err()
            || !matches!(
                exercise.as_str(),
                "thoughtRecord" | "smallAction" | "problemSolving"
            )
        {
            return Err(Error::Restore);
        }
        parse_date(&date)?;
        let parent: bool = canonical.query_row(
            "SELECT EXISTS(SELECT 1 FROM cbt_practice_paths WHERE id=?1)",
            [&practice],
            |row| row.get(0),
        )?;
        if !parent {
            return Err(Error::Restore);
        }
        canonical.execute("INSERT INTO cbt_practice_operations(operation_id,practice_id,record_id,exercise,attempt_date) VALUES(?1,?2,?3,?4,?5)",params![operation,practice,record,exercise,date])?;
    }
    let mut links = staged
        .prepare("SELECT operation_id,practice_id,session_id,plan_id FROM cbt_practice_links")?;
    for row in links.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })? {
        let (operation, practice, session, plan) = row?;
        if Uuid::parse_str(&operation).is_err() || session.is_some() == plan.is_some() {
            return Err(Error::Restore);
        }
        let metadata:Option<(String,String,String)>=canonical.query_row("SELECT practice_id,record_id,exercise FROM cbt_practice_operations WHERE operation_id=?1",[&operation],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))).optional()?;
        if metadata.as_ref().is_none_or(|(parent, record, exercise)| {
            parent != &practice
                || Some(record.as_str()) != session.as_deref().or(plan.as_deref())
                || (session.is_some() != (exercise == "thoughtRecord"))
        }) {
            return Err(Error::Restore);
        }
        for (table, id) in [
            ("cbt_practice_paths", Some(practice.as_str())),
            ("cbt_sessions", session.as_deref()),
            ("cbt_action_plans", plan.as_deref()),
        ] {
            if let Some(id) = id {
                let exists: bool = canonical.query_row(
                    &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id=?1)"),
                    [id],
                    |row| row.get(0),
                )?;
                if !exists {
                    return Err(Error::Restore);
                }
            }
        }
        canonical.execute("INSERT INTO cbt_practice_links(operation_id,practice_id,session_id,plan_id) VALUES(?1,?2,?3,?4)",params![operation,practice,session,plan])?;
    }
    Ok(())
}
