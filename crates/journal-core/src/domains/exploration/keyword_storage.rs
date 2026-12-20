//! Transactional definition/run authority. Source passages are returned, never persisted.
use super::{keyword_calculation::calculate, keywords::*, storage as tags};
use crate::{
    Error, Journal,
    domains::ports::EntryReader,
    store::{next_revision, payload},
};
use rusqlite::{Connection, params};

fn read(connection: &Connection) -> Result<KeywordLibrary, Error> {
    Ok(payload(
        connection,
        "SELECT payload FROM keyword_library WHERE id=1",
        [],
    )?
    .unwrap_or_default())
}
fn write(connection: &Connection, library: &KeywordLibrary) -> Result<(), Error> {
    library.validate()?;
    connection.execute("INSERT INTO keyword_library(id,payload) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", [serde_json::to_string(library)?])?;
    Ok(())
}
/// Publish historical numbers only for an unchanged, still-permitted source scope.
fn publish(mut library: KeywordLibrary, entries: &[crate::Entry]) -> KeywordLibrary {
    let hidden: std::collections::HashSet<_> = library
        .keywords
        .iter()
        .filter(|k| k.hidden)
        .map(|k| k.id.clone())
        .collect();
    for run in &mut library.runs {
        let mut current: Vec<_> = entries
            .iter()
            .filter(|e| e.include_in_insights && e.date >= run.from && e.date <= run.to)
            .map(|e| KeywordSourceRevision {
                entry_id: e.id.clone(),
                revision: e.revision,
            })
            .collect();
        current.sort();
        let mut retained = run.source_revisions.clone();
        retained.sort();
        if hidden.contains(&run.keyword_id) || current != retained {
            run.counts = None;
        }
    }
    library
}

impl Journal {
    pub(crate) fn reading_keywords(&self) -> Result<Vec<Keyword>, Error> {
        Ok(read(&self.connection)?
            .keywords
            .into_iter()
            .filter(|k| !k.hidden)
            .collect())
    }
    pub(crate) fn reading_keyword_evidence(
        &self,
        entries: Vec<crate::Entry>,
        request: &KeywordRequest,
        revision: u32,
    ) -> Result<KeywordReport, Error> {
        let KeywordSelection::Saved { id, method } = &request.selection else {
            return Err(Error::Document);
        };
        let library = read(&self.connection)?;
        let keyword = library
            .keywords
            .iter()
            .find(|k| &k.id == id && !k.hidden)
            .ok_or(Error::NotFound)?;
        if keyword.revision != revision {
            return Err(Error::Conflict);
        }
        calculate(entries, request, keyword, *method)
    }
    pub fn keyword_library(&self) -> Result<KeywordLibrary, Error> {
        Ok(publish(
            read(&self.connection)?,
            &EntryReader::active_entries(self)?,
        ))
    }
    pub fn holds_keyword_records(&self) -> Result<bool, Error> {
        Ok(!read(&self.connection)?.keywords.is_empty())
    }
    pub fn save_keyword(
        &self,
        mut keyword: Keyword,
        revision: u32,
    ) -> Result<KeywordLibrary, Error> {
        keyword.validate()?;
        let transaction = self.write_transaction()?;
        let mut library = read(&transaction)?;
        library.revision = next_revision(library.revision, revision)?;
        if let Some(tag_id) = &keyword.tag_id
            && tags::read(&transaction)?.resolve(tag_id).is_none()
        {
            return Err(Error::NotFound);
        }
        if let Some(old) = library.keywords.iter_mut().find(|k| k.id == keyword.id) {
            keyword.revision = next_revision(old.revision, keyword.revision)?;
            *old = keyword;
        } else {
            keyword.revision = next_revision(0, keyword.revision)?;
            library.keywords.push(keyword);
        }
        write(&transaction, &library)?;
        let published = publish(library, &EntryReader::active_entries(self)?);
        transaction.commit()?;
        Ok(published)
    }
    pub fn delete_keyword(&self, id: &str, revision: u32) -> Result<KeywordLibrary, Error> {
        let transaction = self.write_transaction()?;
        let mut library = read(&transaction)?;
        library.revision = next_revision(library.revision, revision)?;
        let before = library.keywords.len();
        library.keywords.retain(|k| k.id != id);
        if before == library.keywords.len() {
            return Err(Error::NotFound);
        }
        library.runs.retain(|run| run.keyword_id != id);
        transaction.execute("DELETE FROM semantic_runs WHERE keyword_id=?1", [id])?;
        write(&transaction, &library)?;
        let published = publish(library, &EntryReader::active_entries(self)?);
        transaction.commit()?;
        self.checkpoint();
        Ok(published)
    }
    pub fn analyse_keywords(
        &self,
        request: &KeywordRequest,
        now: i64,
    ) -> Result<KeywordReport, Error> {
        request.calendar_days()?;
        if let KeywordSelection::Text {
            term,
            case_sensitive,
        } = &request.selection
        {
            let mut keyword = Keyword::new(term);
            keyword.case_sensitive = *case_sensitive;
            return calculate(
                EntryReader::active_entries(self)?,
                request,
                &keyword,
                KeywordMethod::Exact,
            );
        }
        let transaction = self.write_transaction()?;
        let mut library = read(&transaction)?;
        let KeywordSelection::Saved { id, method } = &request.selection else {
            return Err(Error::Document);
        };
        let keyword = library
            .keywords
            .iter()
            .find(|k| &k.id == id && !k.hidden)
            .ok_or(Error::NotFound)?;
        let mut report = calculate(
            EntryReader::active_entries(self)?,
            request,
            keyword,
            *method,
        )?;
        let tag_library = tags::read(&transaction)?;
        if let Some(tag) = keyword
            .tag_id
            .as_ref()
            .and_then(|id| tag_library.resolve(id))
        {
            let mut proposed = std::collections::HashSet::new();
            for passage in &report.matches {
                if proposed.insert(passage.entry_id.clone())
                    && !tag_library.matches(&tag.id, &passage.entry_id, &passage.date)
                {
                    report.suggestions.push(KeywordTagSuggestion {
                        keyword_id: keyword.id.clone(),
                        keyword_revision: keyword.revision,
                        method: *method,
                        tag_id: tag.id.clone(),
                        passage: passage.clone(),
                    });
                }
            }
        }
        let run = KeywordRun {
            id: uuid::Uuid::new_v4().to_string(),
            keyword_id: keyword.id.clone(),
            keyword_revision: keyword.revision,
            method: *method,
            from: report.from.clone(),
            to: report.to.clone(),
            created_at: now,
            algorithm: report.algorithm.clone(),
            tokenization: report.tokenization.clone(),
            normalization: report.normalization.clone(),
            offsets: report.offsets.clone(),
            terms: keyword.terms(*method),
            source_fingerprint: report.source_fingerprint.clone(),
            source_revisions: report.source_revisions.clone(),
            counts: Some(report.counts.clone()),
        };
        report.run = Some(run.clone());
        library.runs.push(run);
        library.revision = next_revision(library.revision, library.revision)?;
        write(&transaction, &library)?;
        transaction.commit()?;
        Ok(report)
    }
}

impl Journal {
    pub fn approve_keyword_tag(
        &self,
        suggestion: &KeywordTagSuggestion,
        revision: u32,
    ) -> Result<crate::TagLibrary, Error> {
        let transaction = self.write_transaction()?;
        let mut tag_library = tags::read(&transaction)?;
        let next = next_revision(tag_library.revision, revision)?;
        let library = read(&transaction)?;
        let keyword = library
            .keywords
            .iter()
            .find(|k| k.id == suggestion.keyword_id && !k.hidden)
            .ok_or(Error::NotFound)?;
        if keyword.revision != suggestion.keyword_revision {
            return Err(Error::Conflict);
        }
        let tag = keyword
            .tag_id
            .as_ref()
            .and_then(|id| tag_library.resolve(id))
            .ok_or(Error::NotFound)?;
        if tag_library
            .resolve(&suggestion.tag_id)
            .is_none_or(|proposed| proposed.id != tag.id)
        {
            return Err(Error::Conflict);
        }
        let tag_id = tag.id.clone();
        let entry = EntryReader::active_entry(self, &suggestion.passage.entry_id)?;
        if entry.revision != suggestion.passage.entry_revision || !entry.include_in_insights {
            return Err(Error::Conflict);
        }
        let request = KeywordRequest {
            from: entry.date.clone(),
            to: entry.date.clone(),
            selection: KeywordSelection::Saved {
                id: keyword.id.clone(),
                method: suggestion.method,
            },
        };
        let actual = calculate(vec![entry.clone()], &request, keyword, suggestion.method)?;
        if !actual.matches.contains(&suggestion.passage) {
            return Err(Error::Conflict);
        }
        if tag_library.matches(&tag_id, &entry.id, &entry.date) {
            return Ok(tag_library);
        }
        let target = crate::TagTarget::Entry { id: entry.id };
        tag_library.apply(crate::TagChange::Assign {
            tag_id: tag_id.clone(),
            target: target.clone(),
            assigned: true,
        })?;
        let annotation = tag_library
            .annotations
            .iter_mut()
            .find(|a| a.tag_id == tag_id && a.target == target)
            .ok_or(Error::Document)?;
        annotation.origin = crate::TagOrigin::LexicalRule;
        annotation.provenance = Some(crate::KeywordTagProvenance {
            keyword_id: keyword.id.clone(),
            keyword_revision: keyword.revision,
            entry_revision: suggestion.passage.entry_revision,
            method: suggestion.method,
            field: suggestion.passage.field.clone(),
            start_offset: suggestion.passage.start_offset,
            end_offset: suggestion.passage.end_offset,
            explanation: format!(
                "Approved from a local {} match for ‘{}’ in {}.",
                if suggestion.method == KeywordMethod::Exact {
                    "exact"
                } else {
                    "approved word family"
                },
                keyword.term,
                suggestion.passage.label
            ),
        });
        tag_library.revision = next;
        tag_library.validate()?;
        tags::write(&transaction, &tag_library)?;
        transaction.commit()?;
        Ok(tag_library)
    }
}

pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut query = staged.prepare("SELECT id,payload FROM keyword_library")?;
    for row in query.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (id, payload) = row?;
        let library: KeywordLibrary = serde_json::from_str(&payload)?;
        library.validate()?;
        if id != 1 || library.revision == 0 {
            return Err(Error::Restore);
        }
        let tag_library = tags::read(canonical)?;
        if library
            .keywords
            .iter()
            .filter_map(|k| k.tag_id.as_deref())
            .any(|id| tag_library.resolve(id).is_none())
        {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO keyword_library(id,payload) VALUES(?1,?2)",
            params![id, payload],
        )?;
    }
    Ok(())
}
