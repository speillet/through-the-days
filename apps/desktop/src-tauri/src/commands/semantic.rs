//! Topic IPC validates authoritative source revisions around remote work without core locks.
use super::*;
use crate::ai::{
    OpenAi,
    semantic_topics::{TopicPreview, TopicResult, TopicStatus},
};
use journal_core::{
    SemanticMethod, SemanticReview, SemanticRunView, SemanticSelection, SemanticSourceChoice,
};
use tauri::Manager;
#[tauri::command]
pub async fn semantic_topic_status(app: AppHandle) -> Result<TopicStatus, CommandError> {
    blocking(app, "semantic_topic_status", |app, _| {
        Ok(app.state::<OpenAi>().0.semantic_status())
    })
    .await
}
#[tauri::command]
pub async fn semantic_topic_sources(
    app: AppHandle,
    from: String,
    to: String,
) -> Result<Vec<SemanticSourceChoice>, CommandError> {
    with_journal(app, "semantic_topic_sources", move |j| {
        j.semantic_source_choices(&from, &to)
    })
    .await
}
#[tauri::command]
pub async fn prepare_semantic_topics(
    app: AppHandle,
    model: String,
    selection: SemanticSelection,
) -> Result<TopicPreview, CommandError> {
    blocking(app, "prepare_semantic_topics", move |app, state| {
        let manifest = {
            let core = state.lock();
            core.journal()?.semantic_sources(&selection)?
        };
        app.state::<OpenAi>().0.prepare_semantic(model, manifest)
    })
    .await
}
fn current(state: &crate::state::AppState, preview: &TopicPreview) -> Result<(), CommandError> {
    if !state
        .lock()
        .journal()?
        .semantic_manifest_is_current(&preview.manifest)?
    {
        return Err(journal_core::Error::Conflict.into());
    }
    Ok(())
}
#[tauri::command]
pub async fn send_semantic_topics(app: AppHandle, id: String) -> Result<TopicResult, CommandError> {
    blocking(app, "send_semantic_topics", move |app, state| {
        let ai = app.state::<OpenAi>();
        let preview = ai.0.semantic_preview(&id)?;
        current(state, &preview)?;
        let result = ai.0.request_semantic(&id, Utc::now())?;
        current(state, &preview)?;
        ai.0.semantic_preview(&id)?;
        Ok(result)
    })
    .await
}
#[tauri::command]
pub async fn save_semantic_topics(
    app: AppHandle,
    id: String,
    operation_id: String,
) -> Result<SemanticRunView, CommandError> {
    blocking(app, "save_semantic_topics", move |app, state| {
        let ai = app.state::<OpenAi>();
        let (preview, output) = ai.0.semantic_completed(&id)?;
        let core = state.lock();
        Ok(core.journal()?.save_semantic_run(
            &operation_id,
            &preview.manifest,
            SemanticMethod {
                model: preview.model,
                prompt_version: crate::ai::semantic_topics::PROMPT_VERSION.into(),
                schema_version: crate::ai::semantic_topics::SCHEMA_VERSION.into(),
            },
            output,
            Utc::now().timestamp(),
        )?)
    })
    .await
}
#[tauri::command]
pub async fn get_semantic_runs(
    app: AppHandle,
    keyword_id: String,
) -> Result<Vec<SemanticRunView>, CommandError> {
    with_journal(app, "get_semantic_runs", move |j| {
        j.semantic_runs(&keyword_id)
    })
    .await
}
#[tauri::command]
pub async fn review_semantic_match(
    app: AppHandle,
    id: String,
    revision: u32,
    passage_id: String,
    review: SemanticReview,
) -> Result<SemanticRunView, CommandError> {
    with_journal(app, "review_semantic_match", move |j| {
        j.review_semantic_match(&id, revision, &passage_id, review)
    })
    .await
}
#[tauri::command]
pub async fn delete_semantic_run(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "delete_semantic_run", move |j| {
        j.delete_semantic_run(&id, revision)
    })
    .await
}
