//! Source-free retained method metadata. Publication rechecks the complete selected scope.
use super::model::*;
use crate::{
    Error, Journal,
    store::{next_revision, payload},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticMethod {
    pub model: String,
    pub prompt_version: String,
    pub schema_version: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticReviewedMatch {
    pub interpretation: SemanticModelMatch,
    pub review: SemanticReview,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticRun {
    pub id: String,
    pub revision: u32,
    pub created_at: i64,
    pub method: SemanticMethod,
    pub selection: SemanticSelection,
    pub fingerprint: String,
    pub catalogue_version: String,
    pub tokenization: String,
    pub offsets: String,
    pub mode: SemanticMode,
    pub matches: Vec<SemanticReviewedMatch>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticCounts {
    pub proposed_passages: usize,
    pub accepted_associations: usize,
    pub rejected_associations: usize,
    pub matching_entries: usize,
    pub matching_dates: usize,
    pub selected_words: usize,
    pub recorded_dates: usize,
    pub calendar_days: u32,
    pub proposed_per_thousand_words: Option<f64>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticRunView {
    pub run: SemanticRun,
    pub current: bool,
    pub counts: Option<SemanticCounts>,
    pub sources: Vec<SemanticSourceChoice>,
    pub passages: Vec<SemanticPassage>,
}
fn uuid(id: &str) -> Result<(), Error> {
    uuid::Uuid::parse_str(id)
        .map(|_| ())
        .map_err(|_| Error::Semantic)
}
impl SemanticRun {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        uuid(&self.id)?;
        uuid(&self.selection.keyword_id)?;
        if self.revision == 0
            || self.selection.keyword_revision == 0
            || self.selection.fields.is_empty()
            || self.selection.fields.len() > SEMANTIC_FIELDS
            || self.catalogue_version != SEMANTIC_CATALOGUE
            || self.tokenization != super::super::keywords::KEYWORD_TOKENIZATION
            || self.offsets != super::super::keywords::KEYWORD_OFFSETS
            || self.fingerprint.len() != 64
            || !self.fingerprint.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(Error::Semantic);
        }
        super::sources::days(&self.selection.from, &self.selection.to)?;
        for value in [
            &self.method.model,
            &self.method.prompt_version,
            &self.method.schema_version,
        ] {
            if value.is_empty() || value.len() > 100 || value.chars().any(char::is_control) {
                return Err(Error::Semantic);
            }
        }
        let mut fields = std::collections::HashSet::new();
        for field in &self.selection.fields {
            uuid(&field.entry_id)?;
            if field.revision == 0
                || field.field.is_empty()
                || field.field.len() > 80
                || !fields.insert((&field.entry_id, &field.field))
            {
                return Err(Error::Semantic);
            }
        }
        if self.matches.len() > 32 || (self.mode == SemanticMode::Topics) == self.matches.is_empty()
        {
            return Err(Error::Semantic);
        }
        let mut ids = std::collections::HashSet::new();
        for m in &self.matches {
            let index = m
                .interpretation
                .passage_id
                .strip_prefix("passage-")
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|n| (1..=SEMANTIC_PASSAGES).contains(n));
            if index.is_none()
                || !ids.insert(&m.interpretation.passage_id)
                || (m.interpretation.relation == SemanticRelation::Uncertain
                    && m.interpretation.confidence != SemanticConfidence::Tentative)
            {
                return Err(Error::Semantic);
            }
        }
        Ok(())
    }
}
fn read(c: &Connection, id: &str) -> Result<Option<SemanticRun>, Error> {
    payload(c, "SELECT payload FROM semantic_runs WHERE id=?1", [id])
}
fn write(c: &Connection, run: &SemanticRun) -> Result<(), Error> {
    run.validate()?;
    c.execute("INSERT INTO semantic_runs(id,keyword_id,payload) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",params![run.id,run.selection.keyword_id,serde_json::to_string(run)?])?;
    Ok(())
}
impl Journal {
    fn semantic_view(&self, run: SemanticRun) -> Result<SemanticRunView, Error> {
        self.semantic_projection(run).map(|(view, _)| view)
    }
    fn semantic_projection(
        &self,
        run: SemanticRun,
    ) -> Result<(SemanticRunView, Vec<(String, SemanticSourceChoice)>), Error> {
        let manifest = match self.semantic_sources(&run.selection) {
            Ok(m) if m.fingerprint == run.fingerprint => Some(m),
            Ok(_) | Err(Error::Semantic | Error::NotFound | Error::Conflict | Error::Date) => None,
            Err(e) => return Err(e),
        };
        let Some(m) = manifest else {
            return Ok((
                SemanticRunView {
                    run,
                    current: false,
                    counts: None,
                    sources: vec![],
                    passages: vec![],
                },
                vec![],
            ));
        };
        SemanticModelReply {
            mode: run.mode,
            matches: run
                .matches
                .iter()
                .map(|m| m.interpretation.clone())
                .collect(),
        }
        .validate(&m)?;
        let ids = run
            .matches
            .iter()
            .map(|m| m.interpretation.passage_id.as_str())
            .collect::<std::collections::HashSet<_>>();
        let passages = m
            .passages
            .iter()
            .filter(|p| ids.contains(p.id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        let source_ids = passages
            .iter()
            .map(|p| p.source_id.as_str())
            .collect::<std::collections::HashSet<_>>();
        let matching = m
            .sources
            .iter()
            .filter(|s| source_ids.contains(s.id.as_str()))
            .collect::<Vec<_>>();
        let counts = SemanticCounts {
            proposed_passages: passages.len(),
            accepted_associations: run
                .matches
                .iter()
                .filter(|m| m.review == SemanticReview::Accepted)
                .count(),
            rejected_associations: run
                .matches
                .iter()
                .filter(|m| m.review == SemanticReview::Rejected)
                .count(),
            matching_entries: matching
                .iter()
                .map(|s| &s.choice.selection.entry_id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            matching_dates: matching
                .iter()
                .map(|s| &s.choice.date)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            selected_words: m.words,
            recorded_dates: m.recorded_dates,
            calendar_days: m.calendar_days,
            proposed_per_thousand_words: (m.words > 0)
                .then(|| passages.len() as f64 * 1000.0 / m.words as f64),
        };
        let all_sources = m
            .sources
            .iter()
            .map(|s| (s.id.clone(), s.choice.clone()))
            .collect();
        Ok((
            SemanticRunView {
                run,
                current: true,
                counts: Some(counts),
                sources: m.sources.into_iter().map(|s| s.choice).collect(),
                passages,
            },
            all_sources,
        ))
    }
    pub(crate) fn reading_topic_evidence(
        &self,
        query: &crate::TopicRecallQuery,
    ) -> Result<Vec<crate::domains::ports::TopicEvidence>, Error> {
        let mut q = self
            .connection
            .prepare("SELECT payload FROM semantic_runs WHERE keyword_id=?1 ORDER BY rowid DESC")?;
        let mut selected = Vec::new();
        for value in q.query_map([&query.keyword_id], |row| row.get::<_, String>(0))? {
            let run: SemanticRun = serde_json::from_str(&value?)?;
            if run.selection.to < query.from || run.selection.from > query.to {
                continue;
            }
            run.validate()?;
            selected.push(run);
            // Refuse the full oversized selection before reconstructing any source catalogue.
            if selected.len() > 256 {
                return Err(Error::Memory);
            }
        }
        selected
            .into_iter()
            .map(|run| {
                let (view, sources) = self.semantic_projection(run)?;
                Ok(crate::domains::ports::TopicEvidence {
                    run: view.run,
                    current: view.current,
                    sources,
                    passages: view.passages,
                })
            })
            .collect()
    }
    pub(crate) fn reading_topic_keywords(&self) -> Result<Vec<crate::Keyword>, Error> {
        let mut q = self
            .connection
            .prepare("SELECT DISTINCT keyword_id FROM semantic_runs")?;
        let ids = q
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<std::collections::HashSet<_>, _>>()?;
        Ok(self
            .reading_keywords()?
            .into_iter()
            .filter(|k| ids.contains(&k.id))
            .collect())
    }
    pub fn semantic_runs(&self, keyword_id: &str) -> Result<Vec<SemanticRunView>, Error> {
        let mut q = self
            .connection
            .prepare("SELECT payload FROM semantic_runs WHERE keyword_id=?1 ORDER BY rowid DESC")?;
        let mut result = Vec::new();
        for value in q.query_map([keyword_id], |row| row.get::<_, String>(0))? {
            result.push(self.semantic_view(serde_json::from_str(&value?)?)?);
        }
        Ok(result)
    }
    pub fn save_semantic_run(
        &self,
        id: &str,
        manifest: &SemanticManifest,
        method: SemanticMethod,
        reply: SemanticModelReply,
        now: i64,
    ) -> Result<SemanticRunView, Error> {
        uuid(id)?;
        reply.validate(manifest)?;
        let transaction = self.write_transaction()?;
        if let Some(old) = read(&transaction, id)? {
            if old.fingerprint != manifest.fingerprint
                || old.method != method
                || old.mode != reply.mode
                || old
                    .matches
                    .iter()
                    .map(|m| &m.interpretation)
                    .ne(reply.matches.iter())
            {
                return Err(Error::Conflict);
            }
            transaction.commit()?;
            return self.semantic_view(old);
        }
        let used: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM semantic_ids WHERE id=?1)",
            [id],
            |r| r.get(0),
        )?;
        if used {
            return Err(Error::NotFound);
        }
        if !self.semantic_manifest_is_current(manifest)? {
            return Err(Error::Conflict);
        }
        let run = SemanticRun {
            id: id.into(),
            revision: 1,
            created_at: now,
            method,
            selection: manifest.selection.clone(),
            fingerprint: manifest.fingerprint.clone(),
            catalogue_version: manifest.catalogue_version.clone(),
            tokenization: manifest.tokenization.clone(),
            offsets: manifest.offsets.clone(),
            mode: reply.mode,
            matches: reply
                .matches
                .into_iter()
                .map(|interpretation| SemanticReviewedMatch {
                    interpretation,
                    review: SemanticReview::Unreviewed,
                })
                .collect(),
        };
        transaction.execute("INSERT INTO semantic_ids(id) VALUES(?1)", [id])?;
        write(&transaction, &run)?;
        transaction.commit()?;
        self.semantic_view(run)
    }
    pub fn review_semantic_match(
        &self,
        id: &str,
        revision: u32,
        passage_id: &str,
        review: SemanticReview,
    ) -> Result<SemanticRunView, Error> {
        let transaction = self.write_transaction()?;
        let mut run = read(&transaction, id)?.ok_or(Error::NotFound)?;
        if !self.semantic_view(run.clone())?.current {
            return Err(Error::Conflict);
        }
        run.revision = next_revision(run.revision, revision)?;
        let m = run
            .matches
            .iter_mut()
            .find(|m| m.interpretation.passage_id == passage_id)
            .ok_or(Error::NotFound)?;
        m.review = review;
        write(&transaction, &run)?;
        transaction.commit()?;
        self.semantic_view(run)
    }
    pub fn delete_semantic_run(&self, id: &str, revision: u32) -> Result<(), Error> {
        let transaction = self.write_transaction()?;
        if let Some(run) = read(&transaction, id)? {
            next_revision(run.revision, revision)?;
            transaction.execute("DELETE FROM semantic_runs WHERE id=?1", [id])?;
        }
        transaction.commit()?;
        self.checkpoint();
        Ok(())
    }
    pub fn holds_semantic_records(&self) -> Result<bool, Error> {
        Ok(self
            .connection
            .query_row("SELECT EXISTS(SELECT 1 FROM semantic_ids)", [], |row| {
                row.get(0)
            })?)
    }
}
pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut ids = staged.prepare("SELECT id FROM semantic_ids")?;
    for id in ids.query_map([], |r| r.get::<_, String>(0))? {
        let id = id?;
        uuid(&id)?;
        canonical.execute("INSERT INTO semantic_ids(id) VALUES(?1)", [id])?;
    }
    let mut q = staged.prepare("SELECT id,keyword_id,payload FROM semantic_runs")?;
    for row in q.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (id, keyword_id, payload) = row?;
        let run: SemanticRun = serde_json::from_str(&payload)?;
        run.validate()?;
        let library: super::super::keywords::KeywordLibrary = crate::store::payload(
            canonical,
            "SELECT payload FROM keyword_library WHERE id=1",
            [],
        )?
        .unwrap_or_default();
        if run.id != id
            || run.selection.keyword_id != keyword_id
            || !library.keywords.iter().any(|k| k.id == keyword_id)
        {
            return Err(Error::Restore);
        }
        write(canonical, &run)?;
    }
    Ok(())
}
