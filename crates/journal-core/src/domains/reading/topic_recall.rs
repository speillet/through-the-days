//! Read-only recall of accepted associations, not a rescan or a new interpretation.
use crate::domains::ports::{KeywordEvidenceReader, SemanticEvidenceReader};
use crate::{
    Error, Journal, SemanticConfidence, SemanticMethod, SemanticRelation, SemanticReview, Slot,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TopicRecallQuery {
    pub keyword_id: String,
    pub from: String,
    pub to: String,
    pub slot: Option<Slot>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallChoice {
    pub id: String,
    pub revision: u32,
    pub term: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallSource {
    pub entry_id: String,
    pub entry_revision: u32,
    pub field: String,
    pub start_offset: usize,
    pub end_offset: usize,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallAnalysis {
    pub id: String,
    pub revision: u32,
    pub created_at: i64,
    pub method: SemanticMethod,
    pub relation: SemanticRelation,
    pub confidence: SemanticConfidence,
    pub review: SemanticReview,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallExcerpt {
    pub source: TopicRecallSource,
    pub date: String,
    pub slot: Slot,
    pub label: String,
    pub quote: String,
    pub analyses: Vec<TopicRecallAnalysis>,
}
#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallCoverage {
    pub calendar_days: usize,
    pub current_analyses: usize,
    pub unavailable_analyses: usize,
    pub selected_fields: usize,
    pub selected_entries: usize,
    pub selected_dates: usize,
    pub selected_words: usize,
    pub matching_passages: usize,
    pub matching_entries: usize,
    pub matching_dates: usize,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRecallReport {
    pub query: TopicRecallQuery,
    pub topic_term: String,
    pub topic_revision: u32,
    pub method: &'static str,
    pub offsets: &'static str,
    pub coverage: TopicRecallCoverage,
    pub excerpts: Vec<TopicRecallExcerpt>,
}
impl Journal {
    pub fn topic_recall_options(&self) -> Result<Vec<TopicRecallChoice>, Error> {
        self.topic_keywords().map(|keywords| {
            keywords
                .into_iter()
                .map(|k| TopicRecallChoice {
                    id: k.id,
                    revision: k.revision,
                    term: k.term,
                })
                .collect()
        })
    }
    pub fn recall_topic(&self, query: &TopicRecallQuery) -> Result<TopicRecallReport, Error> {
        super::memory::valid_memory_date(&query.from)?;
        super::memory::valid_memory_date(&query.to)?;
        let days = (crate::model::parse_date(&query.to)? - crate::model::parse_date(&query.from)?)
            .num_days()
            + 1;
        if !(1..=36600).contains(&days) {
            return Err(Error::Date);
        }
        uuid::Uuid::parse_str(&query.keyword_id).map_err(|_| Error::Memory)?;
        let topic = self
            .visible_keywords()?
            .into_iter()
            .find(|k| k.id == query.keyword_id)
            .ok_or(Error::NotFound)?;
        let mut coverage = TopicRecallCoverage {
            calendar_days: days as usize,
            ..Default::default()
        };
        let mut selected_fields = HashSet::new();
        let mut selected_entries = HashSet::new();
        let mut selected_dates = HashSet::new();
        let mut excerpts: Vec<TopicRecallExcerpt> = Vec::new();
        let mut spans = HashMap::new();
        for view in self.topic_runs(query)? {
            if view.run.selection.to < query.from || view.run.selection.from > query.to {
                continue;
            }
            if !view.current {
                coverage.unavailable_analyses += 1;
                continue;
            }
            let sources: Vec<_> = view
                .sources
                .iter()
                .filter(|(_, s)| {
                    s.date >= query.from
                        && s.date <= query.to
                        && query.slot.is_none_or(|slot| s.slot == slot)
                })
                .collect();
            if sources.is_empty() {
                continue;
            }
            coverage.current_analyses += 1;
            for (_, source) in &sources {
                let s = &source.selection;
                if selected_fields.insert((s.entry_id.clone(), s.revision, s.field.clone())) {
                    selected_entries.insert(s.entry_id.clone());
                    selected_dates.insert(source.date.clone());
                    coverage.selected_words += source.words;
                }
            }
            for passage in &view.passages {
                let Some(reviewed) = view.run.matches.iter().find(|m| {
                    m.interpretation.passage_id == passage.id
                        && m.review == SemanticReview::Accepted
                }) else {
                    continue;
                };
                let Some((_, source)) = sources.iter().find(|(id, _)| id == &passage.source_id)
                else {
                    continue;
                };
                let field = &source.selection;
                let analysis = TopicRecallAnalysis {
                    id: view.run.id.clone(),
                    revision: view.run.revision,
                    created_at: view.run.created_at,
                    method: view.run.method.clone(),
                    relation: reviewed.interpretation.relation,
                    confidence: reviewed.interpretation.confidence,
                    review: reviewed.review,
                };
                let key = (
                    field.entry_id.clone(),
                    field.revision,
                    field.field.clone(),
                    passage.start_offset,
                    passage.end_offset,
                );
                if let Some(&index) = spans.get(&key) {
                    let old: &mut TopicRecallExcerpt = &mut excerpts[index];
                    if old.quote != passage.quote {
                        return Err(Error::Semantic);
                    }
                    old.analyses.push(analysis);
                    continue;
                }
                spans.insert(key, excerpts.len());
                excerpts.push(TopicRecallExcerpt {
                    source: TopicRecallSource {
                        entry_id: field.entry_id.clone(),
                        entry_revision: field.revision,
                        field: field.field.clone(),
                        start_offset: passage.start_offset,
                        end_offset: passage.end_offset,
                    },
                    date: source.date.clone(),
                    slot: source.slot,
                    label: source.label.clone(),
                    quote: passage.quote.clone(),
                    analyses: vec![analysis],
                });
            }
        }
        coverage.selected_fields = selected_fields.len();
        coverage.selected_entries = selected_entries.len();
        coverage.selected_dates = selected_dates.len();
        coverage.matching_passages = excerpts.len();
        coverage.matching_entries = excerpts
            .iter()
            .map(|e| &e.source.entry_id)
            .collect::<HashSet<_>>()
            .len();
        coverage.matching_dates = excerpts
            .iter()
            .map(|e| &e.date)
            .collect::<HashSet<_>>()
            .len();
        excerpts.sort_by(|a, b| {
            b.date
                .cmp(&a.date)
                .then_with(|| (a.slot == Slot::Evening).cmp(&(b.slot == Slot::Evening)))
                .then_with(|| a.source.field.cmp(&b.source.field))
                .then(a.source.start_offset.cmp(&b.source.start_offset))
        });
        excerpts.truncate(5);
        Ok(TopicRecallReport {
            query: query.clone(),
            topic_term: topic.term,
            topic_revision: topic.revision,
            method: "reviewed-topics-v1",
            offsets: super::memory::MEMORY_OFFSETS,
            coverage,
            excerpts,
        })
    }
}
