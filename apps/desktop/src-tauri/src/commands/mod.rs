//! Tauri commands: thin adapters from the renderer's `invoke` calls to [`Core`].
//!
//! Names and camelCase arguments match the calls in `apps/desktop/src/api/tauri/`, which the tests
//! at the end of this file check. Every command except `confirm_exit` and `cancel_exit` runs on
//! the blocking thread pool, never on the main thread: journal work can wait for a restore or a
//! migration that holds the journal, scrypt takes about a second, a backup folder can be slow to
//! answer, and native dialogs and Keychain prompts block until they are answered. Backup commands
//! hold the journal only to take a snapshot and record its result (see [`AppState`]). A rejected
//! command is recorded in diagnostics by name and error code only.
//!
//! Passphrases arrive as `String` arguments and are moved into `Zeroizing` at once, which wipes
//! the shell's own copy when it is dropped. Known limit: the passphrase also passes through the
//! webview, the IPC request body and the JSON value Tauri parses it from; those copies are freed
//! without being wiped. Reading them requires access to the app's memory, which also exposes the
//! unencrypted live journal (D-004).

mod goals;
pub use goals::*;
mod ai;
mod exploration;
mod journal;
mod lifecycle;
mod practice;
mod preservation;
mod reading;

pub use ai::*;
pub use exploration::*;
pub use journal::*;
pub use lifecycle::*;
pub use practice::*;
pub use preservation::*;
pub use reading::*;

use crate::{
    ai::{
        Ai, AiStatus, CbtRequest, CbtResult, CorrectionRequest, CorrectionsResult, OpenAi,
        OpenRouter,
    },
    appearance, diagnostics,
    error::CommandError,
    exit,
    services::{JournalService, PreservationService, ReadingService},
    state::{
        AppState, BackupStatus, Core, PickedBackup, RestoreOutcome, RestoreSource, StartupStatus,
    },
};
use chrono::Utc;
use journal_core::{BackupRecord, Entry, Error, Journal, Preferences, TrashItem};
use journal_core::{Milestone, ReadingReport, SearchRequest, WeeklyReview};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
use zeroize::Zeroizing;

/// Runs `work` on the blocking pool with the application state.
pub(crate) async fn blocking<T, F>(
    app: AppHandle,
    operation: &'static str,
    work: F,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&AppHandle, &AppState) -> Result<T, CommandError> + Send + 'static,
{
    let result = tauri::async_runtime::spawn_blocking(move || {
        let state = app
            .try_state::<AppState>()
            .ok_or_else(CommandError::not_ready)?;
        work(&app, &state)
    })
    .await
    .unwrap_or_else(|_| Err(CommandError::unknown()));
    if let Err(error) = &result {
        diagnostics::record(operation, error.code);
    }
    result
}

/// Runs `work` on the blocking pool while holding [`Core`]. Every journal command waits until it
/// is done, so `work` never waits for anything outside the app, such as the backup folder.
async fn with_core<T, F>(
    app: AppHandle,
    operation: &'static str,
    work: F,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&mut Core) -> Result<T, CommandError> + Send + 'static,
{
    blocking(app, operation, move |_, state| work(&mut state.lock())).await
}

/// Runs `work` on the blocking pool with the open journal.
pub(crate) async fn with_journal<T, F>(
    app: AppHandle,
    operation: &'static str,
    work: F,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&Journal) -> Result<T, Error> + Send + 'static,
{
    with_core(app, operation, move |core| Ok(work(core.journal()?)?)).await
}

/// Runs `work` on the blocking pool with the AI state. Key checks and AI requests wait for the
/// network, and Keychain can wait for a prompt; neither holds the journal.
async fn with_ai<T, F>(app: AppHandle, operation: &'static str, work: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&Ai) -> Result<T, CommandError> + Send + 'static,
{
    blocking(app, operation, move |app, state| {
        state.lock().require_data_owner()?;
        let ai = app.try_state::<Ai>().ok_or_else(CommandError::not_ready)?;
        work(&ai)
    })
    .await
}

async fn with_openai<T, F>(
    app: AppHandle,
    operation: &'static str,
    work: F,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&Ai) -> Result<T, CommandError> + Send + 'static,
{
    blocking(app, operation, move |app, state| {
        state.lock().require_data_owner()?;
        let state = app
            .try_state::<OpenAi>()
            .ok_or_else(CommandError::not_ready)?;
        work(&state.0)
    })
    .await
}

async fn with_openrouter<T, F>(
    app: AppHandle,
    operation: &'static str,
    work: F,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&Ai) -> Result<T, CommandError> + Send + 'static,
{
    blocking(app, operation, move |app, state| {
        state.lock().require_data_owner()?;
        let state = app
            .try_state::<OpenRouter>()
            .ok_or_else(CommandError::not_ready)?;
        work(&state.0)
    })
    .await
}

use journal_core::{CbtActionPlan, CbtPlanTrashItem, CbtSession, CbtTrashItem};

/// A native file dialog attached to the journal window when it is open.
fn file_dialog(app: &AppHandle, title: &str) -> FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file().set_title(title);
    match app.get_webview_window(appearance::MAIN_WINDOW) {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

/// A guided-action request crosses the native IPC boundary as one camelCase payload.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedActionRequest {
    pub guided_id: String,
    pub revision: u32,
    pub operation_id: String,
    pub step: String,
}

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod lifecycle_tests;

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
#[path = "contract_tests.rs"]
mod tests;

mod semantic;
pub use semantic::*;
mod memories;
mod questions;
pub use memories::*;
pub use questions::*;

mod patterns;
pub use patterns::*;
mod topic_recall;
pub use topic_recall::*;
