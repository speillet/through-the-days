//! Selection from the existing journal authority. Nothing is stored or sent by this module.
use super::model::*;
use crate::{
    Entry, Error, Journal,
    domains::{
        exploration::{
            keyword_calculation::{count_words, fields},
            keywords::{KEYWORD_OFFSETS, KEYWORD_TOKENIZATION},
        },
        ports::EntryReader,
    },
    model::parse_date,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
pub(super) fn days(from: &str, to: &str) -> Result<u32, Error> {
    let days = (parse_date(to)? - parse_date(from)?).num_days() + 1;
    if !(1..=90).contains(&days) {
        return Err(Error::Semantic);
    }
    u32::try_from(days).map_err(|_| Error::Semantic)
}
fn choice(entry: &Entry, field: String, label: String, text: &str) -> SemanticSourceChoice {
    SemanticSourceChoice {
        selection: SemanticFieldSelection {
            entry_id: entry.id.clone(),
            revision: entry.revision,
            field,
        },
        date: entry.date.clone(),
        slot: entry.slot,
        label,
        bytes: text.len(),
        words: count_words(text),
        preview: text.chars().take(120).collect(),
    }
}
impl Journal {
    /// Local candidates only. Their short previews do not authorize a remote request.
    pub fn semantic_source_choices(
        &self,
        from: &str,
        to: &str,
    ) -> Result<Vec<SemanticSourceChoice>, Error> {
        days(from, to)?;
        let mut entries = EntryReader::active_entries(self)?;
        entries.sort_by(|a, b| {
            (&a.date, a.slot.as_str(), &a.id).cmp(&(&b.date, b.slot.as_str(), &b.id))
        });
        let mut result = Vec::new();
        for entry in entries
            .iter()
            .filter(|e| e.include_in_insights && e.date.as_str() >= from && e.date.as_str() <= to)
        {
            for (field, label, text) in fields(entry)
                .into_iter()
                .filter(|(_, _, text)| !text.trim().is_empty())
            {
                result.push(choice(entry, field, label, &text));
            }
        }
        Ok(result)
    }
    /// Builds the precise current context; oversize or changed selections are refused atomically.
    pub fn semantic_sources(
        &self,
        selection: &SemanticSelection,
    ) -> Result<SemanticManifest, Error> {
        let calendar_days = days(&selection.from, &selection.to)?;
        if selection.fields.is_empty() || selection.fields.len() > SEMANTIC_FIELDS {
            return Err(Error::Semantic);
        }
        // A manifest needs definitions, not published keyword-run statistics.
        // The latter read every active entry to check unrelated run freshness.
        let keyword = self
            .reading_keywords()?
            .into_iter()
            .find(|k| {
                k.id == selection.keyword_id
                    && !k.hidden
                    && k.revision == selection.keyword_revision
            })
            .ok_or(Error::Semantic)?;
        let mut sources = Vec::new();
        let mut dates = HashSet::new();
        let mut ids = HashSet::new();
        let mut bytes = 0_usize;
        let mut entries = BTreeMap::new();
        for selected in &selection.fields {
            if !ids.insert((&selected.entry_id, &selected.field)) {
                return Err(Error::Semantic);
            }
            if !entries.contains_key(&selected.entry_id) {
                entries.insert(
                    selected.entry_id.clone(),
                    EntryReader::active_entry(self, &selected.entry_id)?,
                );
            }
            let entry = entries.get(&selected.entry_id).ok_or(Error::NotFound)?;
            if !entry.include_in_insights
                || entry.revision != selected.revision
                || entry.date < selection.from
                || entry.date > selection.to
            {
                return Err(Error::Semantic);
            }
            let (field, label, text) = fields(entry)
                .into_iter()
                .find(|(field, _, text)| field == &selected.field && !text.trim().is_empty())
                .ok_or(Error::Semantic)?;
            bytes = bytes.checked_add(text.len()).ok_or(Error::Semantic)?;
            dates.insert(entry.date.clone());
            if bytes > SEMANTIC_BYTES || dates.len() > SEMANTIC_DATES {
                return Err(Error::Semantic);
            }
            sources.push(SemanticSource {
                id: format!("source-{}", sources.len() + 1),
                choice: choice(entry, field, label, &text),
                text,
            });
        }
        let passages = catalogue(&sources);
        if passages.is_empty() || passages.len() > SEMANTIC_PASSAGES {
            return Err(Error::Semantic);
        }
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(
                SEMANTIC_CATALOGUE,
                KEYWORD_TOKENIZATION,
                KEYWORD_OFFSETS,
                selection,
                &keyword.term,
                &sources
            ))?)
        );
        Ok(SemanticManifest {
            selection: selection.clone(),
            topic_term: keyword.term.clone(),
            catalogue_version: SEMANTIC_CATALOGUE.into(),
            tokenization: KEYWORD_TOKENIZATION.into(),
            offsets: KEYWORD_OFFSETS.into(),
            words: sources.iter().map(|s| s.choice.words).sum(),
            recorded_dates: dates.len(),
            calendar_days,
            sources,
            passages,
            fingerprint,
        })
    }
    /// Revalidate before dispatch, on completion and before any explicit retention.
    pub fn semantic_manifest_is_current(&self, manifest: &SemanticManifest) -> Result<bool, Error> {
        match self.semantic_sources(&manifest.selection) {
            Ok(current) => Ok(current == *manifest),
            Err(Error::Semantic | Error::NotFound | Error::Conflict | Error::Date) => Ok(false),
            Err(error) => Err(error),
        }
    }
}
