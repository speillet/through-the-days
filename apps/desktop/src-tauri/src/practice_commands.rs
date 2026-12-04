//! Practice IPC keeps provider interpretation separate from authored journal operations.
use crate::{
    ai::{
        OpenAi,
        journal_analysis::{AnalysisPreview, AnalysisResult, AnalysisStatus},
    },
    commands::blocking,
};
use crate::{commands::with_journal, error::CommandError};
use chrono::Utc;
use journal_core::{
    CbtApproach, CbtExercise, CbtJournalSource, CbtPractice, CbtPracticeAttempt,
    CbtPracticeCreated, CbtPracticeStart, CbtPracticeTrash, CbtSourceManifest, CbtSourceSelection,
};
use serde::Deserialize;
use tauri::AppHandle;
use tauri::Manager;

fn checked_sources(
    state: &crate::state::AppState,
    manifest: &CbtSourceManifest,
) -> Result<(), CommandError> {
    let core = state.lock();
    let current = core
        .journal()?
        .cbt_source_manifest(&manifest.selections())?;
    if current.fingerprint != manifest.fingerprint {
        return Err(journal_core::Error::Conflict.into());
    }
    Ok(())
}
#[tauri::command]
pub async fn cbt_analysis_status(
    app: AppHandle,
    approach: Option<CbtApproach>,
) -> Result<AnalysisStatus, CommandError> {
    blocking(app, "cbt_analysis_status", move |app, _| {
        let ai = app.state::<OpenAi>();
        Ok(match approach.unwrap_or_default() {
            CbtApproach::Cbt => ai.0.journal_analysis_status(),
            approach => ai.0.journal_analysis_status_for(approach),
        })
    })
    .await
}
#[tauri::command]
pub async fn prepare_cbt_journal_analysis(
    app: AppHandle,
    model: String,
    selections: Vec<CbtSourceSelection>,
    approach: Option<CbtApproach>,
) -> Result<AnalysisPreview, CommandError> {
    blocking(app, "prepare_cbt_journal_analysis", move |app, state| {
        let manifest = {
            let core = state.lock();
            core.journal()?.cbt_source_manifest(&selections)?
        };
        let ai = app.state::<OpenAi>();
        match approach.unwrap_or_default() {
            CbtApproach::Cbt => ai.0.prepare_journal_analysis(model, manifest),
            approach => ai.0.prepare_journal_analysis_for(model, manifest, approach),
        }
    })
    .await
}
#[tauri::command]
pub async fn send_cbt_journal_analysis(
    app: AppHandle,
    id: String,
) -> Result<AnalysisResult, CommandError> {
    blocking(app, "send_cbt_journal_analysis", move |app, state| {
        let ai = app.state::<OpenAi>();
        let preview = ai.0.journal_analysis_preview(&id)?;
        checked_sources(state, &preview.manifest)?;
        let result = ai.0.request_journal_analysis(&id, Utc::now())?;
        checked_sources(state, &preview.manifest)?;
        ai.0.journal_analysis_preview(&id)?;
        Ok(result)
    })
    .await
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnalysisAcceptance {
    id: String,
    candidate: usize,
    target: String,
    date: String,
    exercise: CbtExercise,
    operation_id: String,
}
#[tauri::command]
pub async fn accept_cbt_journal_analysis(
    app: AppHandle,
    request: AnalysisAcceptance,
) -> Result<CbtPracticeCreated, CommandError> {
    blocking(app, "accept_cbt_journal_analysis", move |app, state| {
        let ai = app.state::<OpenAi>();
        let retained =
            ai.0.retained_journal_candidate(&request.id, request.candidate)?;
        let core = state.lock();
        Ok(core.journal()?.create_cbt_practice(
            CbtPracticeStart {
                operation_id: request.operation_id,
                target: request.target,
                date: request.date,
                exercise: request.exercise,
                analysis: Some(retained),
            },
            Utc::now().timestamp(),
        )?)
    })
    .await
}
#[tauri::command]
pub async fn cancel_cbt_journal_analysis(app: AppHandle) -> Result<(), CommandError> {
    blocking(app, "cancel_cbt_journal_analysis", |app, _| {
        app.state::<OpenAi>().0.cancel();
        Ok(())
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManualStart {
    operation_id: String,
    target: String,
    date: String,
    exercise: CbtExercise,
}
#[tauri::command]
pub async fn create_cbt_practice(
    app: AppHandle,
    request: ManualStart,
) -> Result<CbtPracticeCreated, CommandError> {
    with_journal(app, "create_cbt_practice", move |journal| {
        journal.create_cbt_practice(
            CbtPracticeStart {
                operation_id: request.operation_id,
                target: request.target,
                date: request.date,
                exercise: request.exercise,
                analysis: None,
            },
            Utc::now().timestamp(),
        )
    })
    .await
}
#[tauri::command]
pub async fn cbt_journal_sources(
    app: AppHandle,
    from: String,
    to: String,
) -> Result<Vec<CbtJournalSource>, CommandError> {
    with_journal(app, "cbt_journal_sources", move |j| {
        j.cbt_journal_sources(&from, &to)
    })
    .await
}
#[tauri::command]
pub async fn cbt_source_manifest(
    app: AppHandle,
    selections: Vec<CbtSourceSelection>,
) -> Result<CbtSourceManifest, CommandError> {
    with_journal(app, "cbt_source_manifest", move |j| {
        j.cbt_source_manifest(&selections)
    })
    .await
}
#[tauri::command]
pub async fn cbt_practices(app: AppHandle) -> Result<Vec<CbtPractice>, CommandError> {
    with_journal(app, "cbt_practices", |j| j.cbt_practices()).await
}
#[tauri::command]
pub async fn cbt_practice(app: AppHandle, id: String) -> Result<CbtPractice, CommandError> {
    with_journal(app, "cbt_practice", move |j| j.cbt_practice(&id)).await
}
#[tauri::command]
pub async fn save_cbt_practice(
    app: AppHandle,
    practice: CbtPractice,
) -> Result<CbtPractice, CommandError> {
    with_journal(app, "save_cbt_practice", move |j| {
        j.save_cbt_practice(practice, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn clear_cbt_practice_analysis(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<CbtPractice, CommandError> {
    with_journal(app, "clear_cbt_practice_analysis", move |j| {
        j.clear_cbt_practice_analysis(&id, revision, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn cbt_practice_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtPractice>, CommandError> {
    with_journal(app, "cbt_practice_history", move |j| {
        j.cbt_practice_history(&id)
    })
    .await
}
#[tauri::command]
pub async fn cbt_practice_attempts(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtPracticeAttempt>, CommandError> {
    with_journal(app, "cbt_practice_attempts", move |j| {
        j.cbt_practice_attempts(&id)
    })
    .await
}
#[tauri::command]
pub async fn create_cbt_practice_attempt(
    app: AppHandle,
    id: String,
    revision: u32,
    date: String,
    exercise: CbtExercise,
    operation_id: String,
) -> Result<CbtPracticeAttempt, CommandError> {
    with_journal(app, "create_cbt_practice_attempt", move |j| {
        j.create_cbt_practice_attempt(
            &id,
            revision,
            &date,
            exercise,
            &operation_id,
            Utc::now().timestamp(),
        )
    })
    .await
}
#[tauri::command]
pub async fn trash_cbt_practice(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_cbt_practice", move |j| {
        j.trash_cbt_practice(&id, revision, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn cbt_practice_trash(app: AppHandle) -> Result<Vec<CbtPracticeTrash>, CommandError> {
    with_journal(app, "cbt_practice_trash", |j| j.cbt_practice_trash()).await
}
#[tauri::command]
pub async fn restore_cbt_practice(app: AppHandle, id: String) -> Result<CbtPractice, CommandError> {
    with_journal(app, "restore_cbt_practice", move |j| {
        j.restore_cbt_practice(&id, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn delete_cbt_practice_permanently(
    app: AppHandle,
    id: String,
) -> Result<(), CommandError> {
    with_journal(app, "delete_cbt_practice_permanently", move |j| {
        j.permanently_delete_cbt_practice(&id)
    })
    .await
}
