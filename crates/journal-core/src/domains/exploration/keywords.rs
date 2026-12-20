//! Versioned local keyword definitions and reports. No persistence or inference lives here.
use crate::{Error, Slot, model::parse_date};
use serde::{Deserialize, Serialize};

pub const KEYWORD_ALGORITHM: &str = "journal-keywords-v1";
pub const KEYWORD_TOKENIZATION: &str = "journal-words-v1-graphemes-1.13.3";
pub const KEYWORD_OFFSETS: &str = "utf16-code-units-half-open-field-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeywordMethod {
    Exact,
    LexicalFamily,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Keyword {
    pub id: String,
    pub revision: u32,
    pub term: String,
    pub forms: Vec<String>,
    pub case_sensitive: bool,
    pub hidden: bool,
    pub tag_id: Option<String>,
}
impl Keyword {
    pub fn new(term: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            revision: 0,
            term: term.into(),
            forms: Vec::new(),
            case_sensitive: false,
            hidden: false,
            tag_id: None,
        }
    }
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if uuid::Uuid::parse_str(&self.id).is_err() || self.forms.len() > 64 {
            return Err(Error::Document);
        }
        validate_term(&self.term)?;
        let mut terms = std::collections::HashSet::new();
        for term in std::iter::once(&self.term).chain(self.forms.iter()) {
            validate_term(term)?;
            if !terms.insert(normalize(term, self.case_sensitive)) {
                return Err(Error::Document);
            }
        }
        if self
            .tag_id
            .as_ref()
            .is_some_and(|id| uuid::Uuid::parse_str(id).is_err())
        {
            return Err(Error::Document);
        }
        Ok(())
    }
    pub(crate) fn terms(&self, method: KeywordMethod) -> Vec<String> {
        std::iter::once(self.term.clone())
            .chain(
                self.forms
                    .iter()
                    .filter(|_| method == KeywordMethod::LexicalFamily)
                    .cloned(),
            )
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum KeywordSelection {
    Text { term: String, case_sensitive: bool },
    Saved { id: String, method: KeywordMethod },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordRequest {
    pub from: String,
    pub to: String,
    pub selection: KeywordSelection,
}
impl KeywordRequest {
    pub(crate) fn calendar_days(&self) -> Result<usize, Error> {
        let from = parse_date(&self.from)?;
        let to = parse_date(&self.to)?;
        if self.from.len() != 10 || self.to.len() != 10 || to < from {
            return Err(Error::Date);
        }
        Ok((to - from).num_days() as usize + 1)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordCounts {
    pub occurrences: usize,
    pub matching_entries: usize,
    pub matching_days: usize,
    pub words: usize,
    pub entries: usize,
    pub recorded_days: usize,
    pub calendar_days: usize,
    pub per_thousand: Option<f64>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordDay {
    pub date: String,
    pub occurrences: usize,
    pub words: usize,
    pub entries: usize,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordMatch {
    pub entry_id: String,
    pub entry_revision: u32,
    pub date: String,
    pub slot: Slot,
    pub field: String,
    pub label: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub quote: String,
    pub excerpt: String,
    pub excerpt_start_offset: usize,
    pub term: String,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordSourceRevision {
    pub entry_id: String,
    pub revision: u32,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordRun {
    pub id: String,
    pub keyword_id: String,
    pub keyword_revision: u32,
    pub method: KeywordMethod,
    pub from: String,
    pub to: String,
    pub created_at: i64,
    pub algorithm: String,
    pub tokenization: String,
    pub normalization: String,
    pub offsets: String,
    pub terms: Vec<String>,
    pub source_fingerprint: String,
    pub source_revisions: Vec<KeywordSourceRevision>,
    pub counts: Option<KeywordCounts>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordLibrary {
    pub revision: u32,
    pub keywords: Vec<Keyword>,
    pub runs: Vec<KeywordRun>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordTagSuggestion {
    pub keyword_id: String,
    pub keyword_revision: u32,
    pub method: KeywordMethod,
    pub tag_id: String,
    pub passage: KeywordMatch,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeywordReport {
    pub from: String,
    pub to: String,
    pub method: KeywordMethod,
    pub algorithm: String,
    pub tokenization: String,
    pub normalization: String,
    pub offsets: String,
    pub source: String,
    pub source_fingerprint: String,
    pub source_revisions: Vec<KeywordSourceRevision>,
    pub counts: KeywordCounts,
    pub days: Vec<KeywordDay>,
    pub matches: Vec<KeywordMatch>,
    pub suggestions: Vec<KeywordTagSuggestion>,
    pub run: Option<KeywordRun>,
}

pub(crate) fn normalize(term: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        term.into()
    } else {
        term.chars().flat_map(char::to_lowercase).collect()
    }
}
pub(crate) fn normalization(case_sensitive: bool) -> &'static str {
    if case_sensitive {
        "literal-case-sensitive-v1"
    } else {
        "unicode-scalar-lowercase-accents-preserved-v1"
    }
}
pub(crate) fn validate_term(term: &str) -> Result<(), Error> {
    if term.trim() != term
        || term.is_empty()
        || term.chars().count() > 160
        || term.chars().any(char::is_control)
        || !term.chars().any(char::is_alphanumeric)
    {
        return Err(Error::Document);
    }
    Ok(())
}

impl KeywordLibrary {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        let mut ids = std::collections::HashSet::new();
        for keyword in &self.keywords {
            keyword.validate()?;
            if keyword.revision == 0 || !ids.insert(&keyword.id) {
                return Err(Error::Document);
            }
        }
        let mut runs = std::collections::HashSet::new();
        for run in &self.runs {
            let keyword = self
                .keywords
                .iter()
                .find(|k| k.id == run.keyword_id)
                .ok_or(Error::Document)?;
            let days = (parse_date(&run.to)? - parse_date(&run.from)?).num_days();
            if uuid::Uuid::parse_str(&run.id).is_err()
                || !runs.insert(&run.id)
                || run.keyword_revision == 0
                || run.keyword_revision > keyword.revision
                || run.from.len() != 10
                || run.to.len() != 10
                || days < 0
                || run.terms.is_empty()
                || run.terms.len() > 65
                || (run.method == KeywordMethod::Exact && run.terms.len() != 1)
                || !(0..=253_402_300_799).contains(&run.created_at)
                || run.algorithm != KEYWORD_ALGORITHM
                || run.tokenization != KEYWORD_TOKENIZATION
                || run.offsets != KEYWORD_OFFSETS
                || ![normalization(true), normalization(false)]
                    .contains(&run.normalization.as_str())
                || run.source_fingerprint.len() != 64
                || !run
                    .source_fingerprint
                    .chars()
                    .all(|c| c.is_ascii_hexdigit())
            {
                return Err(Error::Document);
            }
            let mut sources = std::collections::HashSet::new();
            for source in &run.source_revisions {
                if source.revision == 0
                    || uuid::Uuid::parse_str(&source.entry_id).is_err()
                    || !sources.insert(&source.entry_id)
                {
                    return Err(Error::Document);
                }
            }
            if let Some(c) = &run.counts {
                let expected =
                    (c.words > 0).then(|| c.occurrences as f64 * 1000.0 / c.words as f64);
                if c.calendar_days != days as usize + 1
                    || c.entries != sources.len()
                    || c.matching_entries > c.entries
                    || c.matching_days > c.recorded_days
                    || c.recorded_days > c.calendar_days
                    || c.recorded_days > c.entries
                    || c.matching_days > c.matching_entries
                    || c.matching_entries > c.occurrences
                    || c.per_thousand != expected
                {
                    return Err(Error::Document);
                }
            }
            for term in &run.terms {
                validate_term(term)?;
            }
        }
        Ok(())
    }
}
