//! Local source-backed recollection. Stored journal entries remain the only text authority.
use super::full_text::TextIndex;
use crate::{
    Entry, Error, Journal, Slot, domains::journal::source_fields::fields, model::parse_date,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

pub const MEMORY_METHOD: &str = "looking-back-fts5-v1";
pub const MEMORY_OFFSETS: &str = "utf16-code-units-half-open-field-v1";
pub const MEMORY_FIELDS: usize = 4096;
pub const MEMORY_BYTES: usize = 8 * 1024 * 1024;
pub const MEMORY_EXCERPT: usize = 384;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoryQuery {
    pub text: String,
    pub from: String,
    pub to: String,
    pub slot: Option<Slot>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemorySourceRef {
    pub entry_id: String,
    pub entry_revision: u32,
    pub field: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub fingerprint: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoryExcerpt {
    pub source: MemorySourceRef,
    pub date: String,
    pub slot: Slot,
    pub label: String,
    pub quote: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoryCoverage {
    pub calendar_days: usize,
    pub eligible_entries: usize,
    pub recorded_dates: usize,
    pub matching_fields: usize,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryResult {
    pub query: MemoryQuery,
    pub method: String,
    pub offsets: String,
    pub coverage: MemoryCoverage,
    pub excerpts: Vec<MemoryExcerpt>,
}
impl MemoryQuery {
    fn validate(&self) -> Result<usize, Error> {
        valid_memory_date(&self.from)?;
        valid_memory_date(&self.to)?;
        let days = (parse_date(&self.to)? - parse_date(&self.from)?).num_days() + 1;
        if !(1..=36600).contains(&days) {
            return Err(Error::Date);
        }
        if self.text.trim().is_empty()
            || self.text.len() > 256
            || self
                .text
                .chars()
                .any(|c| c.is_control() && !c.is_whitespace())
        {
            return Err(Error::Memory);
        }
        usize::try_from(days).map_err(|_| Error::Date)
    }
}

pub(super) fn valid_memory_date(value: &str) -> Result<(), Error> {
    if value.len() != 10 || !("0001-01-01"..="9999-12-31").contains(&value) {
        return Err(Error::Date);
    }
    parse_date(value).map(|_| ())
}

struct Field {
    id: String,
    revision: u32,
    date: String,
    slot: Slot,
    field: String,
    label: String,
    text: String,
}
fn selected(entries: Vec<Entry>, query: &MemoryQuery) -> Result<Vec<Field>, Error> {
    let mut entries: Vec<_> = entries
        .into_iter()
        .filter(|e| {
            e.include_in_insights
                && e.date >= query.from
                && e.date <= query.to
                && query.slot.is_none_or(|slot| e.slot == slot)
        })
        .collect();
    entries.sort_by(|a, b| {
        b.date
            .cmp(&a.date)
            .then((a.slot == Slot::Evening).cmp(&(b.slot == Slot::Evening)))
            .then(a.id.cmp(&b.id))
    });
    let mut selected = Vec::new();
    let mut bytes = 0;
    for entry in entries {
        let mut source_fields = fields(&entry);
        source_fields.sort_by(|a, b| a.0.cmp(&b.0));
        for (field, label, text) in source_fields
            .into_iter()
            .filter(|(_, _, s)| !s.trim().is_empty())
        {
            bytes += text.len();
            if bytes > MEMORY_BYTES || selected.len() >= MEMORY_FIELDS {
                return Err(Error::Memory);
            }
            selected.push(Field {
                id: entry.id.clone(),
                revision: entry.revision,
                date: entry.date.clone(),
                slot: entry.slot,
                field,
                label,
                text,
            });
        }
    }
    Ok(selected)
}
fn excerpt(field: &Field, hit: std::ops::Range<usize>) -> MemoryExcerpt {
    let before = field.text[..hit.start]
        .char_indices()
        .rev()
        .take(64)
        .last()
        .map_or(hit.start, |(i, _)| i);
    let after = field.text[hit.end..]
        .char_indices()
        .take(64)
        .last()
        .map_or(hit.end, |(i, c)| hit.end + i + c.len_utf8());
    let end = field.text[before..]
        .char_indices()
        .nth(MEMORY_EXCERPT)
        .map_or(after, |(i, _)| after.min(before + i));
    MemoryExcerpt {
        source: MemorySourceRef {
            entry_id: field.id.clone(),
            entry_revision: field.revision,
            field: field.field.clone(),
            start_offset: field.text[..before].encode_utf16().count(),
            end_offset: field.text[..end].encode_utf16().count(),
            fingerprint: format!("{:x}", Sha256::digest(field.text.as_bytes())),
        },
        date: field.date.clone(),
        slot: field.slot,
        label: field.label.clone(),
        quote: field.text[before..end].into(),
    }
}
impl Journal {
    pub fn looking_back(&self, query: &MemoryQuery) -> Result<MemoryResult, Error> {
        let calendar_days = query.validate()?;
        let fields = selected(self.list()?, query)?;
        let eligible_entries = fields.iter().map(|f| &f.id).collect::<HashSet<_>>().len();
        let recorded_dates = fields.iter().map(|f| &f.date).collect::<HashSet<_>>().len();
        let index = TextIndex::new(
            fields
                .iter()
                .enumerate()
                .map(|(i, f)| (i.to_string(), f.text.clone()))
                .collect(),
        )?;
        let (matching_fields, hits) = index.excerpt_hits(&query.text, 5)?;
        let mut excerpts = Vec::new();
        for hit in hits {
            let position: usize = hit.id.parse().map_err(|_| Error::Memory)?;
            excerpts.push(excerpt(
                fields.get(position).ok_or(Error::Memory)?,
                hit.bytes,
            ));
        }
        Ok(MemoryResult {
            query: query.clone(),
            method: MEMORY_METHOD.into(),
            offsets: MEMORY_OFFSETS.into(),
            coverage: MemoryCoverage {
                calendar_days,
                eligible_entries,
                recorded_dates,
                matching_fields,
            },
            excerpts,
        })
    }
}
