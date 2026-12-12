//! Bounded source/evidence contract; no provider, persistence or clinical inference.
use crate::Slot;
use serde::{Deserialize, Serialize};
pub const SEMANTIC_FIELDS: usize = 12;
pub const SEMANTIC_BYTES: usize = 8_000;
pub const SEMANTIC_DATES: usize = 7;
pub const SEMANTIC_PASSAGES: usize = 256;
pub const SEMANTIC_CATALOGUE: &str = "semantic-passages-v1";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticFieldSelection {
    pub entry_id: String,
    pub revision: u32,
    pub field: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticSelection {
    pub keyword_id: String,
    pub keyword_revision: u32,
    pub from: String,
    pub to: String,
    pub fields: Vec<SemanticFieldSelection>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticSourceChoice {
    pub selection: SemanticFieldSelection,
    pub date: String,
    pub slot: Slot,
    pub label: String,
    pub bytes: usize,
    pub words: usize,
    pub preview: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticSource {
    pub id: String,
    pub choice: SemanticSourceChoice,
    pub text: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticPassage {
    pub id: String,
    pub source_id: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub quote: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticManifest {
    pub selection: SemanticSelection,
    pub topic_term: String,
    pub catalogue_version: String,
    pub tokenization: String,
    pub offsets: String,
    pub sources: Vec<SemanticSource>,
    pub passages: Vec<SemanticPassage>,
    pub words: usize,
    pub recorded_dates: usize,
    pub calendar_days: u32,
    pub fingerprint: String,
}
/// Stable original fragments; quotation and UTF-16 offsets are computed here, never by a model.
pub(crate) fn catalogue(sources: &[SemanticSource]) -> Vec<SemanticPassage> {
    let mut result = Vec::new();
    for source in sources {
        let mut start = 0;
        let mut utf16_start = 0;
        let mut count = 0;
        let mut chars = source.text.char_indices().peekable();
        while let Some((index, c)) = chars.next() {
            count += 1;
            let end = index + c.len_utf8();
            let boundary = c == '\n'
                || matches!(c, '。' | '！' | '？')
                || (matches!(c, '.' | '!' | '?')
                    && chars.peek().is_none_or(|(_, next)| next.is_whitespace()))
                || count == 280
                || chars.peek().is_none();
            if boundary {
                let quote = &source.text[start..end];
                let utf16_end = utf16_start + quote.encode_utf16().count();
                if !quote.trim().is_empty() {
                    result.push(SemanticPassage {
                        id: format!("passage-{}", result.len() + 1),
                        source_id: source.id.clone(),
                        start_offset: utf16_start,
                        end_offset: utf16_end,
                        quote: quote.into(),
                    });
                }
                start = end;
                utf16_start = utf16_end;
                count = 0;
            }
        }
    }
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SemanticRelation {
    Mention,
    Qualified,
    DeniedOrHypothetical,
    Uncertain,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SemanticConfidence {
    Supported,
    Tentative,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SemanticMode {
    Topics,
    InsufficientEvidence,
    UrgentHumanSupport,
    Pause,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticModelMatch {
    pub passage_id: String,
    pub relation: SemanticRelation,
    pub confidence: SemanticConfidence,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticModelReply {
    pub mode: SemanticMode,
    pub matches: Vec<SemanticModelMatch>,
}
impl SemanticModelReply {
    /// A model can select only finite labels and original catalogue identities, not fabricate text.
    pub fn validate(&self, manifest: &SemanticManifest) -> Result<(), crate::Error> {
        use crate::Error;
        if self.matches.len() > 32
            || (self.mode != SemanticMode::Topics && !self.matches.is_empty())
            || (self.mode == SemanticMode::Topics && self.matches.is_empty())
        {
            return Err(Error::Semantic);
        }
        let ids: std::collections::HashSet<_> =
            manifest.passages.iter().map(|p| p.id.as_str()).collect();
        let mut seen = std::collections::HashSet::new();
        for candidate in &self.matches {
            if !ids.contains(candidate.passage_id.as_str())
                || !seen.insert(&candidate.passage_id)
                || (candidate.relation == SemanticRelation::Uncertain
                    && candidate.confidence != SemanticConfidence::Tentative)
            {
                return Err(Error::Semantic);
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SemanticReview {
    Unreviewed,
    Accepted,
    Rejected,
}
