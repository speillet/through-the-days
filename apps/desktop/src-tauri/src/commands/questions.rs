//! Current journal evidence is checked around remote work without holding core locks.
use super::*;
use crate::ai::{
    OpenAi,
    journal_questions::{self, QuestionPreview, QuestionResult, QuestionStatus},
};
use journal_core::{
    MemoryQuery, MemorySourceRef, QuestionAnswerView, QuestionInterpretation, QuestionMethod,
    QuestionMode, QuestionModelReply, QuestionRetention, QuestionReview,
};
use serde::Deserialize;
use tauri::Manager;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionKeep {
    pub index: usize,
    pub review: QuestionReview,
}

#[tauri::command]
pub async fn journal_question_status(app: AppHandle) -> Result<QuestionStatus, CommandError> {
    blocking(app, "journal_question_status", |app, _| {
        Ok(app.state::<OpenAi>().0.question_status())
    })
    .await
}
#[tauri::command]
pub async fn prepare_journal_question(
    app: AppHandle,
    model: String,
    question: String,
    query: MemoryQuery,
    chosen: Vec<MemorySourceRef>,
) -> Result<QuestionPreview, CommandError> {
    blocking(app, "prepare_journal_question", move |app, state| {
        let manifest = state
            .lock()
            .journal()?
            .question_manifest(&question, &query, &chosen)?;
        app.state::<OpenAi>().0.prepare_question(model, manifest)
    })
    .await
}
fn current(state: &crate::state::AppState, preview: &QuestionPreview) -> Result<(), CommandError> {
    if !state
        .lock()
        .journal()?
        .question_manifest_is_current(&preview.manifest)?
    {
        return Err(journal_core::Error::Conflict.into());
    }
    Ok(())
}
#[tauri::command]
pub async fn send_journal_question(
    app: AppHandle,
    id: String,
) -> Result<QuestionResult, CommandError> {
    blocking(app, "send_journal_question", move |app, state| {
        let ai = app.state::<OpenAi>();
        let preview = ai.0.question_preview(&id)?;
        current(state, &preview)?;
        let result = ai.0.request_question(&id, Utc::now())?;
        current(state, &preview)?;
        ai.0.question_preview(&id)?;
        Ok(result)
    })
    .await
}
#[tauri::command]
pub async fn save_question_answer(
    app: AppHandle,
    id: String,
    operation_id: String,
    title: String,
    keep: Vec<QuestionKeep>,
) -> Result<QuestionAnswerView, CommandError> {
    blocking(app, "save_question_answer", move |app, state| {
        let ai = app.state::<OpenAi>();
        let (preview, output) = ai.0.question_completed(&id)?;
        let mut seen = std::collections::HashSet::new();
        if output.mode != QuestionMode::Answer || keep.is_empty() || keep.len() > 3 {
            return Err(journal_core::Error::Question.into());
        }
        let mut selected: Vec<QuestionInterpretation> = Vec::new();
        let mut reviews = Vec::new();
        for choice in keep {
            if !seen.insert(choice.index) {
                return Err(journal_core::Error::Question.into());
            }
            selected.push(
                output
                    .interpretations
                    .get(choice.index)
                    .cloned()
                    .ok_or(journal_core::Error::Question)?,
            );
            reviews.push(choice.review);
        }
        Ok(state.lock().journal()?.save_question_answer(
            &operation_id,
            &title,
            &preview.manifest,
            QuestionRetention {
                method: QuestionMethod {
                    model: preview.model,
                    prompt_version: journal_questions::PROMPT_VERSION.into(),
                    schema_version: journal_questions::SCHEMA_VERSION.into(),
                },
                output: QuestionModelReply {
                    mode: QuestionMode::Answer,
                    interpretations: selected,
                },
                reviews,
            },
            Utc::now().timestamp(),
        )?)
    })
    .await
}
#[tauri::command]
pub async fn get_question_answers(app: AppHandle) -> Result<Vec<QuestionAnswerView>, CommandError> {
    with_journal(app, "get_question_answers", |j| j.question_answers()).await
}
#[tauri::command]
pub async fn review_question_interpretation(
    app: AppHandle,
    id: String,
    revision: u32,
    index: usize,
    review: QuestionReview,
) -> Result<QuestionAnswerView, CommandError> {
    with_journal(app, "review_question_interpretation", move |j| {
        j.review_question_interpretation(&id, revision, index, review)
    })
    .await
}
#[tauri::command]
pub async fn delete_question_answer(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "delete_question_answer", move |j| {
        j.delete_question_answer(&id, revision)
    })
    .await
}
