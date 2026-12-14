//! Temporary read-only comparisons over canonical, currently permitted observations.
use super::queries::{Measure, report_entries};
use crate::domains::ports::{GoalEvidenceReader, KeywordEvidenceReader, PracticeEvidenceReader};
use crate::{Entry, Error, Journal, KeywordMethod, Slot};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const PATTERN_METHOD: &str = "personal-patterns-v1";
pub const PATTERN_MINIMUM_DATES: usize = 14;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatternRange {
    pub from: String,
    pub to: String,
}
impl PatternRange {
    fn dates(&self) -> Result<(NaiveDate, NaiveDate), Error> {
        super::memory::valid_memory_date(&self.from)?;
        super::memory::valid_memory_date(&self.to)?;
        let from = crate::model::parse_date(&self.from)?;
        let to = crate::model::parse_date(&self.to)?;
        if !(1..=36600).contains(&((to - from).num_days() + 1)) {
            return Err(Error::Date);
        }
        Ok((from, to))
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum PatternGrouping {
    Periods {
        first: PatternRange,
        second: PatternRange,
    },
    Activity {
        range: PatternRange,
        category: String,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatternSelection {
    pub id: String,
    pub revision: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatternKeywordSelection {
    pub id: String,
    pub revision: u32,
    pub method: KeywordMethod,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatternRequest {
    pub grouping: PatternGrouping,
    #[serde(default)]
    pub keyword: Option<PatternKeywordSelection>,
    #[serde(default)]
    pub goal: Option<PatternSelection>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternSource {
    pub id: String,
    pub date: String,
    pub slot: Slot,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternSlot {
    pub slot: Slot,
    pub entries: usize,
    pub recorded_dates: usize,
    pub calendar_days: usize,
    pub actions: usize,
    pub wins: usize,
    pub mood: Measure,
    pub energy: Measure,
    pub pride: Measure,
    pub progress: Measure,
    pub first_source: Option<PatternSource>,
    pub keyword: Option<PatternKeywordCounts>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternGroup {
    pub range: PatternRange,
    pub slots: [PatternSlot; 2],
    pub goal: Option<crate::GoalReport>,
    pub outcomes: Option<PatternOutcomes>,
}
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternOutcomes {
    pub plans: usize,
    pub recorded_dates: usize,
    pub done: usize,
    pub partly: usize,
    pub not_yet: usize,
    pub no_longer_relevant: usize,
    pub unknown: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PatternMetric {
    Mood,
    Energy,
    Pride,
    Progress,
    KeywordRate,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternDifference {
    pub slot: Slot,
    pub metric: PatternMetric,
    pub first_dates: usize,
    pub second_dates: usize,
    pub difference: Option<f64>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternReport {
    pub method: &'static str,
    pub minimum_recorded_days: usize,
    pub source_fingerprint: String,
    pub groups: [PatternGroup; 2],
    pub differences: Vec<PatternDifference>,
    pub keyword: Option<PatternKeywordMeta>,
    pub generated_at: i64,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternKeywordChoice {
    pub id: String,
    pub revision: u32,
    pub term: String,
    pub has_family: bool,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternGoalChoice {
    pub id: String,
    pub revision: u32,
    pub title: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternOptions {
    pub keywords: Vec<PatternKeywordChoice>,
    pub goals: Vec<PatternGoalChoice>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternKeywordCounts {
    pub counts: crate::KeywordCounts,
    pub word_dates: usize,
    pub algorithm: String,
    pub tokenization: String,
    pub normalization: String,
    pub offsets: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternKeywordMeta {
    pub id: String,
    pub revision: u32,
    pub term: String,
    pub method: KeywordMethod,
    pub terms: Vec<String>,
}
fn slot_report(
    journal: &Journal,
    entries: Vec<Entry>,
    range: &PatternRange,
    slot: Slot,
    selected: Option<&PatternKeywordSelection>,
) -> Result<PatternSlot, Error> {
    let (from, to) = range.dates()?;
    let r = report_entries(&entries, from, to)?;
    let first_source = entries.first().map(|e| PatternSource {
        id: e.id.clone(),
        date: e.date.clone(),
        slot: e.slot,
    });
    let keyword = selected
        .map(|s| {
            let report = journal.keyword_evidence(
                entries,
                &crate::KeywordRequest {
                    from: range.from.clone(),
                    to: range.to.clone(),
                    selection: crate::KeywordSelection::Saved {
                        id: s.id.clone(),
                        method: s.method,
                    },
                },
                s.revision,
            )?;
            Ok::<_, Error>(PatternKeywordCounts {
                word_dates: report.days.iter().filter(|d| d.words > 0).count(),
                counts: report.counts,
                algorithm: report.algorithm,
                tokenization: report.tokenization,
                normalization: report.normalization,
                offsets: report.offsets,
            })
        })
        .transpose()?;
    Ok(PatternSlot {
        slot,
        entries: r.entries,
        recorded_dates: r.recorded_days,
        calendar_days: r.calendar_days,
        actions: r.actions,
        wins: r.wins,
        mood: r.mood,
        energy: r.energy,
        pride: r.pride,
        progress: r.progress,
        first_source,
        keyword,
    })
}
fn group(
    journal: &Journal,
    entries: Vec<Entry>,
    range: &PatternRange,
    selected: Option<&PatternKeywordSelection>,
) -> Result<PatternGroup, Error> {
    let (morning, evening): (Vec<_>, Vec<_>) =
        entries.into_iter().partition(|e| e.slot == Slot::Morning);
    Ok(PatternGroup {
        range: range.clone(),
        goal: None,
        outcomes: None,
        slots: [
            slot_report(journal, morning, range, Slot::Morning, selected)?,
            slot_report(journal, evening, range, Slot::Evening, selected)?,
        ],
    })
}
fn observed(value: &PatternSlot, metric: PatternMetric) -> (usize, Option<f64>) {
    let measure = match metric {
        PatternMetric::Mood => &value.mood,
        PatternMetric::Energy => &value.energy,
        PatternMetric::Pride => &value.pride,
        PatternMetric::Progress => &value.progress,
        PatternMetric::KeywordRate => {
            return value
                .keyword
                .as_ref()
                .map_or((0, None), |k| (k.word_dates, k.counts.per_thousand));
        }
    };
    (measure.recorded_days, measure.mean)
}
impl Journal {
    pub fn personal_pattern_options(&self) -> Result<PatternOptions, Error> {
        Ok(PatternOptions {
            keywords: self
                .visible_keywords()?
                .into_iter()
                .map(|k| PatternKeywordChoice {
                    id: k.id,
                    revision: k.revision,
                    term: k.term,
                    has_family: !k.forms.is_empty(),
                })
                .collect(),
            goals: self
                .visible_goals()?
                .into_iter()
                .map(|g| PatternGoalChoice {
                    id: g.definition.id,
                    revision: g.revision,
                    title: g.definition.title,
                })
                .collect(),
        })
    }
    pub fn personal_patterns(
        &self,
        request: &PatternRequest,
        now: i64,
    ) -> Result<PatternReport, Error> {
        let keyword = request
            .keyword
            .as_ref()
            .map(|s| {
                let k = self
                    .visible_keywords()?
                    .into_iter()
                    .find(|k| k.id == s.id)
                    .ok_or(Error::NotFound)?;
                if k.revision != s.revision {
                    return Err(Error::Conflict);
                }
                let terms = k.terms(s.method);
                Ok::<_, Error>(PatternKeywordMeta {
                    id: k.id,
                    revision: k.revision,
                    term: k.term,
                    method: s.method,
                    terms,
                })
            })
            .transpose()?;
        let eligible = |range: &PatternRange| {
            range.dates()?;
            crate::domains::ports::ReadingReader::reading_entries(
                self,
                &crate::SearchRequest {
                    from: Some(range.from.clone()),
                    to: Some(range.to.clone()),
                    ..Default::default()
                },
            )
            .map(|(_, entries)| entries)
        };
        let (first, second, a, b) = match &request.grouping {
            PatternGrouping::Periods { first, second } => {
                first.dates()?;
                second.dates()?;
                if !(first.to < second.from || second.to < first.from) {
                    return Err(Error::Date);
                }
                (first, second, eligible(first)?, eligible(second)?)
            }
            PatternGrouping::Activity { range, category } => {
                if request.goal.is_some() {
                    return Err(Error::Document);
                }
                if category.chars().count() > 80 || category.chars().any(char::is_control) {
                    return Err(Error::Document);
                }
                let (reported, unreported) = eligible(range)?.into_iter().partition(|e| {
                    e.actions
                        .iter()
                        .any(|a| category.is_empty() || &a.category == category)
                });
                (range, range, reported, unreported)
            }
        };
        let sources: Vec<_> = a
            .iter()
            .chain(&b)
            .map(|e| (e.id.clone(), e.revision))
            .collect();
        let mut plan_sources = Vec::new();
        let mut groups = [
            group(self, a, first, request.keyword.as_ref())?,
            group(self, b, second, request.keyword.as_ref())?,
        ];
        if let Some(selected) = &request.goal {
            for group in &mut groups {
                group.goal =
                    self.goal_evidence(&selected.id, selected.revision, &group.range.to, now)?;
            }
        }
        if matches!(request.grouping, PatternGrouping::Periods { .. }) {
            for group in &mut groups {
                let evidence = self.practice_evidence(&group.range.from, &group.range.to)?;
                let mut counts = PatternOutcomes::default();
                let mut ids = std::collections::HashSet::new();
                let mut dates = std::collections::HashSet::new();
                for plan in evidence.plans {
                    plan_sources.push((
                        plan.id.clone(),
                        plan.revision,
                        plan.source_entry_revision,
                        plan.session_revision,
                        plan.guided_exercise_revision,
                    ));
                    if !ids.insert(plan.id) {
                        continue;
                    }
                    dates.insert(plan.date);
                    counts.plans += 1;
                    match plan.outcome {
                        Some(crate::CbtOutcome::Done) => counts.done += 1,
                        Some(crate::CbtOutcome::Partly) => counts.partly += 1,
                        Some(crate::CbtOutcome::NotYet) => counts.not_yet += 1,
                        Some(crate::CbtOutcome::NoLongerRelevant) => counts.no_longer_relevant += 1,
                        None => counts.unknown += 1,
                    }
                }
                counts.recorded_dates = dates.len();
                group.outcomes = Some(counts);
            }
        }
        let mut differences = Vec::new();
        for i in 0..2 {
            for metric in [
                PatternMetric::Mood,
                PatternMetric::Energy,
                PatternMetric::Pride,
                PatternMetric::Progress,
                PatternMetric::KeywordRate,
            ] {
                if metric == PatternMetric::KeywordRate && keyword.is_none() {
                    continue;
                }
                let (first_dates, a) = observed(&groups[0].slots[i], metric);
                let (second_dates, b) = observed(&groups[1].slots[i], metric);
                differences.push(PatternDifference {
                    slot: groups[0].slots[i].slot,
                    metric,
                    first_dates,
                    second_dates,
                    difference: if first_dates >= PATTERN_MINIMUM_DATES
                        && second_dates >= PATTERN_MINIMUM_DATES
                    {
                        a.zip(b).map(|(a, b)| b - a)
                    } else {
                        None
                    },
                });
            }
        }
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(
                PATTERN_METHOD,
                request,
                sources,
                plan_sources,
                &groups
            ))?)
        );
        Ok(PatternReport {
            method: PATTERN_METHOD,
            minimum_recorded_days: PATTERN_MINIMUM_DATES,
            source_fingerprint: fingerprint,
            groups,
            differences,
            keyword,
            generated_at: now,
        })
    }
}
