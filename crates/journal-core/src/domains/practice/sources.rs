//! Exact, revision-bound journal inputs for the optional journal-analysis surface.
use crate::domains::ports::EntryReader;
use crate::{Entry, Error, Journal, Slot, document_text, model::parse_date};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

pub const CBT_SOURCE_BYTES: usize = 24_000;
pub const CBT_SOURCE_DAYS: i64 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtSourceField {
    Writing,
    Intention,
    ProudOf,
    Difficulty,
    NextStep,
    Helped,
    Learned,
}

impl CbtSourceField {
    pub fn text(self, entry: &Entry) -> String {
        match self {
            Self::Writing => document_text(&entry.document),
            Self::Intention => entry.reflection.intention.clone(),
            Self::ProudOf => entry.reflection.proud_of.clone(),
            Self::Difficulty => entry.reflection.difficulty.clone(),
            Self::NextStep => entry.reflection.next_step.clone(),
            Self::Helped => entry.reflection.helped.clone(),
            Self::Learned => entry.reflection.learned.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtSourceSelection {
    pub entry_id: String,
    pub revision: u32,
    pub field: CbtSourceField,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtJournalSource {
    pub entry_id: String,
    pub revision: u32,
    pub date: String,
    pub slot: Slot,
    pub field: CbtSourceField,
    pub text: String,
}
impl CbtJournalSource {
    pub fn selection(&self) -> CbtSourceSelection {
        CbtSourceSelection {
            entry_id: self.entry_id.clone(),
            revision: self.revision,
            field: self.field,
        }
    }
}

/// Only these previewed labels and words are eligible for the provider payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtRemoteSource {
    pub source: String,
    pub date: String,
    pub slot: Slot,
    pub field: CbtSourceField,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CbtSourceManifest {
    pub sources: Vec<CbtJournalSource>,
    pub fingerprint: String,
    pub characters: usize,
    pub days: usize,
    pub bytes: usize,
}
impl CbtSourceManifest {
    pub fn remote_sources(&self) -> Vec<CbtRemoteSource> {
        self.sources
            .iter()
            .enumerate()
            .map(|(index, source)| CbtRemoteSource {
                source: format!("source-{}", index + 1),
                date: source.date.clone(),
                slot: source.slot,
                field: source.field,
                text: source.text.clone(),
            })
            .collect()
    }
    pub fn selections(&self) -> Vec<CbtSourceSelection> {
        self.sources
            .iter()
            .map(CbtJournalSource::selection)
            .collect()
    }
}

fn bounds(from: &str, to: &str) -> Result<(), Error> {
    let distance = (parse_date(to)? - parse_date(from)?).num_days();
    if !(0..CBT_SOURCE_DAYS).contains(&distance) {
        return Err(Error::Cbt);
    }
    Ok(())
}

impl Journal {
    /// Nonempty fields from active included entries only. This never requests analysis.
    pub fn cbt_journal_sources(
        &self,
        from: &str,
        to: &str,
    ) -> Result<Vec<CbtJournalSource>, Error> {
        bounds(from, to)?;
        let mut sources = Vec::new();
        for entry in EntryReader::active_entries(self)?
            .into_iter()
            .filter(|entry| {
                entry.include_in_insights
                    && entry.date.as_str() >= from
                    && entry.date.as_str() <= to
            })
        {
            for field in [
                CbtSourceField::Writing,
                CbtSourceField::Intention,
                CbtSourceField::ProudOf,
                CbtSourceField::Difficulty,
                CbtSourceField::NextStep,
                CbtSourceField::Helped,
                CbtSourceField::Learned,
            ] {
                let text = field.text(&entry);
                if !text.trim().is_empty() {
                    sources.push(CbtJournalSource {
                        entry_id: entry.id.clone(),
                        revision: entry.revision,
                        date: entry.date.clone(),
                        slot: entry.slot,
                        field,
                        text,
                    });
                }
            }
        }
        sources.sort_by(|a, b| {
            (&a.date, a.slot == Slot::Evening, &a.entry_id, a.field).cmp(&(
                &b.date,
                b.slot == Slot::Evening,
                &b.entry_id,
                b.field,
            ))
        });
        Ok(sources)
    }

    /// Reconstructs exact fields from acknowledged revisions, with no silent truncation.
    pub fn cbt_source_manifest(
        &self,
        selections: &[CbtSourceSelection],
    ) -> Result<CbtSourceManifest, Error> {
        if selections.is_empty() || selections.len() > 196 {
            return Err(Error::Cbt);
        }
        let mut seen = HashSet::new();
        let mut sources = Vec::with_capacity(selections.len());
        for selected in selections {
            if !seen.insert((&selected.entry_id, selected.field)) {
                return Err(Error::Cbt);
            }
            let entry = EntryReader::active_entry(self, &selected.entry_id)?;
            if entry.revision != selected.revision {
                return Err(Error::Conflict);
            }
            if !entry.include_in_insights {
                return Err(Error::Cbt);
            }
            let text = selected.field.text(&entry);
            if text.trim().is_empty() {
                return Err(Error::Cbt);
            }
            sources.push(CbtJournalSource {
                entry_id: entry.id,
                revision: entry.revision,
                date: entry.date,
                slot: entry.slot,
                field: selected.field,
                text,
            });
        }
        // Field order is stable, independent of checkbox-click order.
        sources.sort_by(|a, b| {
            (&a.date, a.slot == Slot::Evening, &a.entry_id, a.field).cmp(&(
                &b.date,
                b.slot == Slot::Evening,
                &b.entry_id,
                b.field,
            ))
        });
        let from = sources.first().ok_or(Error::Cbt)?;
        let to = sources.last().ok_or(Error::Cbt)?;
        bounds(&from.date, &to.date)?;
        let days = sources
            .iter()
            .map(|s| &s.date)
            .collect::<HashSet<_>>()
            .len();
        let entries = sources
            .iter()
            .map(|s| &s.entry_id)
            .collect::<HashSet<_>>()
            .len();
        if entries > 28 {
            return Err(Error::Cbt);
        }
        let fingerprint = format!("{:x}", Sha256::digest(serde_json::to_vec(&sources)?));
        let characters = sources
            .iter()
            .map(|source| source.text.chars().count())
            .sum();
        let mut manifest = CbtSourceManifest {
            sources,
            fingerprint,
            characters,
            days,
            bytes: 0,
        };
        manifest.bytes = serde_json::to_vec(&manifest.remote_sources())?.len();
        if manifest.bytes > CBT_SOURCE_BYTES {
            return Err(Error::Cbt);
        }
        Ok(manifest)
    }
}
