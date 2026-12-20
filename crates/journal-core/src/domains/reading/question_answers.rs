//! Selected source-free interpretations; neither question, search text nor quotations persist.
use super::questions::*;
use crate::{
    Error, Journal, MemoryCoverage, MemorySourceRef, Slot,
    store::{next_revision, payload, payloads},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionMethod {
    pub model: String,
    pub prompt_version: String,
    pub schema_version: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuestionReview {
    Unreviewed,
    Rejected,
    Hidden,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionRetention {
    pub method: QuestionMethod,
    pub output: QuestionModelReply,
    pub reviews: Vec<QuestionReview>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionReviewedInterpretation {
    pub interpretation: QuestionInterpretation,
    pub review: QuestionReview,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionSourcePointer {
    pub id: String,
    pub source: MemorySourceRef,
    pub date: String,
    pub slot: Slot,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionAnswer {
    pub id: String,
    pub revision: u32,
    pub created_at: i64,
    pub title: String,
    pub from: String,
    pub to: String,
    pub slot: Option<Slot>,
    pub method: QuestionMethod,
    pub context_version: String,
    pub offsets: String,
    pub scope_fingerprint: String,
    pub fingerprint: String,
    pub coverage: MemoryCoverage,
    pub sources: Vec<QuestionSourcePointer>,
    pub interpretations: Vec<QuestionReviewedInterpretation>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionAnswerView {
    pub answer: QuestionAnswer,
    pub current: bool,
    pub passages: Vec<QuestionPassage>,
}

fn uuid(id: &str) -> Result<(), Error> {
    uuid::Uuid::parse_str(id)
        .map(|_| ())
        .map_err(|_| Error::Question)
}
fn digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}
impl QuestionAnswer {
    fn validate(&self) -> Result<(), Error> {
        uuid(&self.id)?;
        super::memory::valid_memory_date(&self.from)?;
        super::memory::valid_memory_date(&self.to)?;
        let days = (chrono::NaiveDate::parse_from_str(&self.to, "%Y-%m-%d")
            .map_err(|_| Error::Date)?
            - chrono::NaiveDate::parse_from_str(&self.from, "%Y-%m-%d")
                .map_err(|_| Error::Date)?)
        .num_days()
            + 1;
        if !(1..=36600).contains(&days)
            || self.revision == 0
            || self.title.trim().is_empty()
            || self.title.chars().count() > 120
            || self.title.chars().any(char::is_control)
            || self.context_version != QUESTION_CONTEXT_VERSION
            || self.offsets != super::memory::MEMORY_OFFSETS
            || !digest(&self.fingerprint)
            || !digest(&self.scope_fingerprint)
            || self.sources.is_empty()
            || self.sources.len() > 5
            || self.coverage.calendar_days != usize::try_from(days).map_err(|_| Error::Question)?
            || self.coverage.recorded_dates == 0
            || self.coverage.recorded_dates > self.coverage.calendar_days
            || self.coverage.eligible_entries < self.coverage.recorded_dates
            || self.coverage.eligible_entries > 4096
            || self.coverage.matching_fields < self.sources.len()
            || self.coverage.matching_fields > 4096
        {
            return Err(Error::Question);
        }
        for value in [
            &self.method.model,
            &self.method.prompt_version,
            &self.method.schema_version,
        ] {
            if value.is_empty()
                || value.len() > 100
                || !value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-._".contains(&c))
            {
                return Err(Error::Question);
            }
        }
        let mut ids = std::collections::HashSet::new();
        let mut fields = std::collections::HashSet::new();
        for source in &self.sources {
            source.source.validate()?;
            super::memory::valid_memory_date(&source.date)?;
            let index = source
                .id
                .strip_prefix("passage-")
                .and_then(|s| s.parse::<usize>().ok());
            if !index.is_some_and(|n| (1..=5).contains(&n))
                || !ids.insert(source.id.as_str())
                || !fields.insert((&source.source.entry_id, &source.source.field))
                || source.date < self.from
                || source.date > self.to
                || self.slot.is_some_and(|s| s != source.slot)
            {
                return Err(Error::Question);
            }
        }
        QuestionModelReply {
            mode: QuestionMode::Answer,
            interpretations: self
                .interpretations
                .iter()
                .map(|i| i.interpretation.clone())
                .collect(),
        }
        .validate_ids(&ids.into_iter().collect::<Vec<_>>())
    }
}
fn read(c: &Connection, id: &str) -> Result<Option<QuestionAnswer>, Error> {
    payload(c, "SELECT payload FROM question_answers WHERE id=?1", [id])
}
fn write(c: &Connection, answer: &QuestionAnswer) -> Result<(), Error> {
    answer.validate()?;
    c.execute("INSERT INTO question_answers(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",
        params![answer.id, serde_json::to_string(answer)?])?;
    Ok(())
}
impl Journal {
    fn question_answer_view(
        &self,
        mut answer: QuestionAnswer,
    ) -> Result<QuestionAnswerView, Error> {
        answer.validate()?;
        let mut current = self.question_scope_fingerprint(&answer.from, &answer.to, answer.slot)?
            == answer.scope_fingerprint;
        let mut passages = Vec::new();
        if current {
            for pointer in &answer.sources {
                let Some(excerpt) = self.memory_excerpt(&pointer.source)? else {
                    current = false;
                    break;
                };
                if excerpt.date != pointer.date || excerpt.slot != pointer.slot {
                    return Err(Error::Question);
                }
                passages.push(QuestionPassage {
                    id: pointer.id.clone(),
                    excerpt,
                });
            }
        }
        if !current {
            passages.clear();
            answer.interpretations.clear();
        }
        Ok(QuestionAnswerView {
            answer,
            current,
            passages,
        })
    }
    pub fn save_question_answer(
        &self,
        id: &str,
        title: &str,
        manifest: &QuestionManifest,
        retention: QuestionRetention,
        now: i64,
    ) -> Result<QuestionAnswerView, Error> {
        uuid(id)?;
        retention.output.validate(manifest)?;
        if retention.output.mode != QuestionMode::Answer
            || retention.reviews.len() != retention.output.interpretations.len()
        {
            return Err(Error::Question);
        }
        let creation_hash = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(
                title,
                &manifest.fingerprint,
                &retention
            ))?)
        );
        let transaction = self.write_transaction()?;
        let existing: Option<String> = transaction
            .query_row(
                "SELECT creation_hash FROM question_ids WHERE id=?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(existing) = existing {
            if existing != creation_hash {
                return Err(Error::Conflict);
            }
            let answer = read(&transaction, id)?.ok_or(Error::NotFound)?;
            transaction.commit()?;
            return self.question_answer_view(answer);
        }
        if !self.question_manifest_is_current(manifest)? {
            return Err(Error::Conflict);
        }
        let used: std::collections::HashSet<_> = retention
            .output
            .interpretations
            .iter()
            .flat_map(|i| i.passage_ids.iter())
            .collect();
        let sources = manifest
            .passages
            .iter()
            .filter(|p| used.contains(&p.id))
            .map(|p| QuestionSourcePointer {
                id: p.id.clone(),
                source: p.excerpt.source.clone(),
                date: p.excerpt.date.clone(),
                slot: p.excerpt.slot,
            })
            .collect();
        let answer = QuestionAnswer {
            id: id.into(),
            revision: 1,
            created_at: now,
            title: title.into(),
            from: manifest.query.from.clone(),
            to: manifest.query.to.clone(),
            slot: manifest.query.slot,
            method: retention.method,
            context_version: manifest.context_version.clone(),
            offsets: manifest.offsets.clone(),
            scope_fingerprint: manifest.scope_fingerprint.clone(),
            fingerprint: manifest.fingerprint.clone(),
            coverage: manifest.coverage.clone(),
            sources,
            interpretations: retention
                .output
                .interpretations
                .into_iter()
                .zip(retention.reviews)
                .map(|(interpretation, review)| QuestionReviewedInterpretation {
                    interpretation,
                    review,
                })
                .collect(),
        };
        transaction.execute(
            "INSERT INTO question_ids(id,creation_hash) VALUES(?1,?2)",
            params![id, creation_hash],
        )?;
        write(&transaction, &answer)?;
        transaction.commit()?;
        self.question_answer_view(answer)
    }
    pub fn question_answers(&self) -> Result<Vec<QuestionAnswerView>, Error> {
        let mut answers: Vec<QuestionAnswer> = payloads(
            &self.connection,
            "SELECT payload FROM question_answers ORDER BY id",
            [],
        )?;
        answers.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(a.id.cmp(&b.id)));
        answers
            .into_iter()
            .map(|a| self.question_answer_view(a))
            .collect()
    }
    pub fn review_question_interpretation(
        &self,
        id: &str,
        revision: u32,
        index: usize,
        review: QuestionReview,
    ) -> Result<QuestionAnswerView, Error> {
        let transaction = self.write_transaction()?;
        let mut answer = read(&transaction, id)?.ok_or(Error::NotFound)?;
        answer.revision = next_revision(answer.revision, revision)?;
        answer
            .interpretations
            .get_mut(index)
            .ok_or(Error::Question)?
            .review = review;
        write(&transaction, &answer)?;
        transaction.commit()?;
        self.question_answer_view(answer)
    }
    pub fn delete_question_answer(&self, id: &str, revision: u32) -> Result<(), Error> {
        let transaction = self.write_transaction()?;
        if let Some(answer) = read(&transaction, id)? {
            if answer.revision != revision {
                return Err(Error::Conflict);
            }
            transaction.execute("DELETE FROM question_answers WHERE id=?1", [id])?;
        }
        transaction.commit()?;
        self.checkpoint();
        Ok(())
    }
    pub fn holds_question_records(&self) -> Result<bool, Error> {
        Ok(self
            .connection
            .query_row("SELECT EXISTS(SELECT 1 FROM question_ids)", [], |r| {
                r.get(0)
            })?)
    }
}
pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut ids = staged.prepare("SELECT id,creation_hash FROM question_ids")?;
    for row in ids.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, hash) = row?;
        uuid(&id)?;
        if !digest(&hash) {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO question_ids(id,creation_hash) VALUES(?1,?2)",
            params![id, hash],
        )?;
    }
    let mut select = staged.prepare("SELECT id,payload FROM question_answers")?;
    for row in select.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, text) = row?;
        let answer: QuestionAnswer = serde_json::from_str(&text)?;
        answer.validate()?;
        let owned: bool = canonical.query_row(
            "SELECT EXISTS(SELECT 1 FROM question_ids WHERE id=?1)",
            [&id],
            |r| r.get(0),
        )?;
        if answer.id != id || !owned {
            return Err(Error::Restore);
        }
        for source in &answer.sources {
            let entry = payload(
                canonical,
                "SELECT payload FROM journal_entries WHERE id=?1 AND trashed_at IS NULL",
                [&source.source.entry_id],
            )?;
            if super::memory_cards::resolve(entry, &source.source)?
                .is_some_and(|e| e.date != source.date || e.slot != source.slot)
            {
                return Err(Error::Restore);
            }
        }
        write(canonical, &answer)?;
    }
    Ok(())
}
