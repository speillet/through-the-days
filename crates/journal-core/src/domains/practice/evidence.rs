//! Read-only CBT projections shared by Weekly Review and the long-range timeline.
use crate::domains::ports::EntryReader;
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
    pub guided: Vec<GuidedSource>,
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
pub struct GuidedSource {
    pub id: String,
    pub date: String,
    pub revision: u32,
    pub template_id: String,
    pub title: String,
    pub excerpt: String,
    pub status: CbtStatus,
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
    pub guided_exercise_id: Option<String>,
    pub guided_exercise_revision: Option<u32>,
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
        let entries = EntryReader::active_entries(self)?;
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
        let all_guided = self.guided_exercises()?;
        let eligible_guided: HashMap<_, _> = all_guided
            .iter()
            .filter(|record| {
                record.include_in_insights && source_allowed(record.source_entry_id.as_deref())
            })
            .map(|record| (record.id.as_str(), record))
            .collect();
        let mut guided: Vec<_> = all_guided
            .iter()
            .filter(|record| {
                eligible_guided.contains_key(record.id.as_str()) && in_range(&record.date)
            })
            .map(|record| {
                let template = crate::guided_catalog()
                    .template(&record.template_id)
                    .ok_or(Error::Cbt)?;
                let key = match template.exercise {
                    crate::CbtExercise::ActDefusion => "thought",
                    crate::CbtExercise::ActPresentMoment => "noticed",
                    crate::CbtExercise::ActAcceptance => "experience",
                    crate::CbtExercise::ActValuesAction => "value",
                    crate::CbtExercise::CopingEstimate => "concern",
                    crate::CbtExercise::PositiveEvidence => "observation",
                    _ => return Err(Error::Cbt),
                };
                let text = record
                    .answers
                    .get(key)
                    .filter(|text| !text.trim().is_empty())
                    .or_else(|| {
                        template
                            .steps
                            .iter()
                            .filter_map(|step| record.answers.get(&step.key))
                            .find(|text| !text.trim().is_empty())
                    })
                    .map_or("", String::as_str);
                Ok(GuidedSource {
                    id: record.id.clone(),
                    date: record.date.clone(),
                    revision: record.revision,
                    template_id: record.template_id.clone(),
                    title: template.title.clone(),
                    excerpt: excerpt(text),
                    status: record.status,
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
            })
            .collect::<Result<_, Error>>()?;
        let mut plans: Vec<_> = self
            .cbt_action_plans()?
            .into_iter()
            .filter(|record| {
                record.include_in_insights
                    && in_range(&record.date)
                    && source_allowed(record.source_entry_id.as_deref())
                    && record
                        .guided_exercise_id
                        .as_deref()
                        .is_none_or(|id| eligible_guided.contains_key(id))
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
                guided_exercise_revision: record
                    .guided_exercise_id
                    .as_deref()
                    .and_then(|id| eligible_guided.get(id))
                    .map(|exercise| exercise.revision),
                guided_exercise_id: record.guided_exercise_id,
                session_id: record.session_id,
            })
            .collect();
        worksheets.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        guided.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        plans.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        let completed = worksheets
            .iter()
            .filter(|record| record.status == CbtStatus::Completed)
            .count()
            + guided
                .iter()
                .filter(|record| record.status == CbtStatus::Completed)
                .count();
        Ok(CbtEvidence {
            started: worksheets.len() + guided.len(),
            completed,
            worksheets,
            guided,
            plans,
        })
    }
}
