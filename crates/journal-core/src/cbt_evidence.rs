//! Read-only CBT projections shared by Weekly Review and the long-range timeline.
use crate::{CbtOutcome, CbtPlanKind, CbtStatus, Error, Journal, model::parse_date};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtEvidence {
    /// All eligible worksheets assigned to the requested dates, including completed ones.
    pub started: usize,
    pub completed: usize,
    pub worksheets: Vec<CbtWorksheetSource>,
    pub plans: Vec<CbtPlanSource>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtWorksheetSource {
    pub id: String,
    pub date: String,
    pub revision: u32,
    pub status: CbtStatus,
    pub situation: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub source_entry_id: Option<String>,
    pub source_entry_revision: Option<u32>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CbtPlanSource {
    pub id: String,
    pub date: String,
    pub revision: u32,
    pub kind: CbtPlanKind,
    pub step: String,
    pub prediction: String,
    pub outcome: Option<CbtOutcome>,
    pub observation: String,
    pub lesson: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub outcome_at: Option<i64>,
    pub review_time_zone: String,
    pub source_entry_id: Option<String>,
    pub source_entry_revision: Option<u32>,
    pub session_id: Option<String>,
    pub session_revision: Option<u32>,
}
fn excerpt(text: &str) -> String {
    text.chars().take(280).collect()
}
impl Journal {
    /// Current, authorised evidence on chosen record dates. Linked-source exclusions propagate
    /// even when the source falls outside the requested range. No history or AI payload is read.
    pub fn cbt_evidence(&self, from: &str, to: &str) -> Result<CbtEvidence, Error> {
        let start = parse_date(from)?;
        let end = parse_date(to)?;
        if !(1..=36600).contains(&(end.signed_duration_since(start).num_days() + 1)) {
            return Err(Error::Date);
        }
        let entries = self.list()?;
        let entries: HashMap<_, _> = entries
            .iter()
            .filter(|entry| entry.include_in_insights)
            .map(|entry| (entry.id.as_str(), entry))
            .collect();
        let source_allowed = |id: Option<&str>| id.is_none_or(|id| entries.contains_key(id));
        let in_range = |date: &str| parse_date(date).is_ok_and(|date| date >= start && date <= end);
        let sessions = self.cbt_sessions()?;
        let eligible: HashMap<_, _> = sessions
            .iter()
            .filter(|record| {
                record.include_in_insights && source_allowed(record.source_entry_id.as_deref())
            })
            .map(|record| (record.id.as_str(), record))
            .collect();
        let mut worksheets: Vec<_> = sessions
            .iter()
            .filter(|record| eligible.contains_key(record.id.as_str()) && in_range(&record.date))
            .map(|record| CbtWorksheetSource {
                id: record.id.clone(),
                date: record.date.clone(),
                revision: record.revision,
                status: record.status,
                situation: excerpt(&record.answers[0].text),
                created_at: record.created_at,
                updated_at: record.updated_at,
                completed_at: record.completed_at,
                source_entry_id: record.source_entry_id.clone(),
                source_entry_revision: record
                    .source_entry_id
                    .as_deref()
                    .and_then(|id| entries.get(id))
                    .map(|entry| entry.revision),
            })
            .collect();
        let mut plans: Vec<_> = self
            .cbt_action_plans()?
            .into_iter()
            .filter(|record| {
                record.include_in_insights
                    && in_range(&record.date)
                    && source_allowed(record.source_entry_id.as_deref())
                    && record
                        .session_id
                        .as_deref()
                        .is_none_or(|id| eligible.contains_key(id))
            })
            .map(|record| CbtPlanSource {
                id: record.id,
                date: record.date,
                revision: record.revision,
                kind: record.kind,
                step: excerpt(&record.step),
                prediction: excerpt(&record.prediction),
                outcome: record.outcome,
                observation: excerpt(&record.observation),
                lesson: excerpt(&record.lesson),
                created_at: record.created_at,
                updated_at: record.updated_at,
                outcome_at: record.outcome_at,
                review_time_zone: record.review_time_zone,
                source_entry_revision: record
                    .source_entry_id
                    .as_deref()
                    .and_then(|id| entries.get(id))
                    .map(|entry| entry.revision),
                source_entry_id: record.source_entry_id,
                session_revision: record
                    .session_id
                    .as_deref()
                    .and_then(|id| eligible.get(id))
                    .map(|session| session.revision),
                session_id: record.session_id,
            })
            .collect();
        worksheets.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        plans.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        let completed = worksheets
            .iter()
            .filter(|record| record.status == CbtStatus::Completed)
            .count();
        Ok(CbtEvidence {
            started: worksheets.len(),
            completed,
            worksheets,
            plans,
        })
    }
}
