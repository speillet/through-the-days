//! Tauri commands: thin adapters from the renderer's `invoke` calls to [`Core`].
//!
//! Names and camelCase arguments match the calls in `apps/desktop/src/api/tauri.ts`, which the
//! tests at the end of this file check. Every command except `confirm_exit` and `cancel_exit` runs on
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

use crate::{
    ai::{Ai, AiStatus, CbtRequest, CbtResult, CorrectionRequest, CorrectionsResult, OpenAi},
    appearance, diagnostics,
    error::CommandError,
    exit,
    state::{
        AppState, BackupStatus, Core, ERASE_CONFIRMATION, PickedBackup, RestoreOutcome,
        RestoreSource, StartupStatus,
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
#[tauri::command]
pub async fn openai_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "openai_status", |ai| Ok(ai.status())).await
}
#[tauri::command]
pub async fn save_openai_key(app: AppHandle, key: String) -> Result<AiStatus, CommandError> {
    let key = Zeroizing::new(key);
    with_openai(app, "save_openai_key", move |ai| {
        ai.save_key(key, Utc::now())
    })
    .await
}
#[tauri::command]
pub async fn check_openai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "check_openai_key", |ai| ai.check_key(Utc::now())).await
}
#[tauri::command]
pub async fn remove_openai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "remove_openai_key", |ai| ai.remove_key()).await
}
#[tauri::command]
pub async fn select_openai_model(app: AppHandle, model: String) -> Result<AiStatus, CommandError> {
    with_openai(app, "select_openai_model", move |ai| {
        ai.select_model(&model)
    })
    .await
}
#[tauri::command]
pub async fn request_cbt_suggestions(
    app: AppHandle,
    request: CbtRequest,
) -> Result<CbtResult, CommandError> {
    with_openai(app, "request_cbt_suggestions", move |ai| {
        ai.request_cbt(request, Utc::now())
    })
    .await
}
#[tauri::command]
pub async fn cancel_openai_request(app: AppHandle) -> Result<(), CommandError> {
    with_openai(app, "cancel_openai_request", |ai| {
        ai.cancel();
        Ok(())
    })
    .await
}

use journal_core::{CbtActionPlan, CbtPlanTrashItem, CbtSession, CbtTrashItem};

#[tauri::command]
pub async fn cbt_evidence(
    app: AppHandle,
    from: String,
    to: String,
) -> Result<journal_core::CbtEvidence, CommandError> {
    with_journal(app, "cbt_evidence", move |journal| {
        journal.cbt_evidence(&from, &to)
    })
    .await
}

#[tauri::command]
pub async fn cbt_sessions(app: AppHandle) -> Result<Vec<CbtSession>, CommandError> {
    with_journal(app, "cbt_sessions", move |journal| journal.cbt_sessions()).await
}

#[tauri::command]
pub async fn cbt_session(app: AppHandle, id: String) -> Result<CbtSession, CommandError> {
    with_journal(app, "cbt_session", move |journal| journal.cbt_session(&id)).await
}

#[tauri::command]
pub async fn save_cbt_session(
    app: AppHandle,
    session: CbtSession,
) -> Result<CbtSession, CommandError> {
    with_journal(app, "save_cbt_session", move |journal| {
        journal.save_cbt_session(session, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_session_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtSession>, CommandError> {
    with_journal(app, "cbt_session_history", move |journal| {
        journal.cbt_session_history(&id)
    })
    .await
}

#[tauri::command]
pub async fn trash_cbt_session(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_cbt_session", move |journal| {
        journal.trash_cbt_session(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_trash(app: AppHandle) -> Result<Vec<CbtTrashItem>, CommandError> {
    with_journal(app, "cbt_trash", move |journal| journal.cbt_trash()).await
}

#[tauri::command]
pub async fn restore_cbt_session(app: AppHandle, id: String) -> Result<CbtSession, CommandError> {
    with_journal(app, "restore_cbt_session", move |journal| {
        journal.restore_cbt_session(&id, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn delete_cbt_session_permanently(
    app: AppHandle,
    id: String,
) -> Result<(), CommandError> {
    with_journal(app, "delete_cbt_session_permanently", move |journal| {
        journal.permanently_delete_cbt_session(&id)
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plans(app: AppHandle) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_action_plans", move |journal| {
        journal.cbt_action_plans()
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plan(app: AppHandle, id: String) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "cbt_action_plan", move |journal| {
        journal.cbt_action_plan(&id)
    })
    .await
}

#[tauri::command]
pub async fn save_cbt_action_plan(
    app: AppHandle,
    plan: CbtActionPlan,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "save_cbt_action_plan", move |journal| {
        journal.save_cbt_action_plan(plan, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plan_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_action_plan_history", move |journal| {
        journal.cbt_action_plan_history(&id)
    })
    .await
}

#[tauri::command]
pub async fn trash_cbt_action_plan(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_cbt_action_plan", move |journal| {
        journal.trash_cbt_action_plan(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_plan_trash(app: AppHandle) -> Result<Vec<CbtPlanTrashItem>, CommandError> {
    with_journal(app, "cbt_plan_trash", move |journal| {
        journal.cbt_plan_trash()
    })
    .await
}

#[tauri::command]
pub async fn restore_cbt_action_plan(
    app: AppHandle,
    id: String,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "restore_cbt_action_plan", move |journal| {
        journal.restore_cbt_action_plan(&id, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn delete_cbt_action_plan_permanently(
    app: AppHandle,
    id: String,
) -> Result<(), CommandError> {
    with_journal(app, "delete_cbt_action_plan_permanently", move |journal| {
        journal.permanently_delete_cbt_action_plan(&id)
    })
    .await
}

#[tauri::command]
pub async fn cbt_review_reminders(app: AppHandle) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_review_reminders", move |journal| {
        journal.cbt_review_reminders(Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn dismiss_cbt_review_reminder(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "dismiss_cbt_review_reminder", move |journal| {
        journal.dismiss_cbt_review_reminder(&id, revision, Utc::now().timestamp())
    })
    .await
}

/// A native file dialog attached to the journal window when it is open.
fn file_dialog(app: &AppHandle, title: &str) -> FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file().set_title(title);
    match app.get_webview_window(appearance::MAIN_WINDOW) {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

/// The startup outcome, once the launch has decided it.
#[tauri::command]
pub async fn startup_status(app: AppHandle) -> Result<StartupStatus, CommandError> {
    blocking(app, "startup_status", |_, state| Ok(state.startup_status())).await
}

/// Opens the journal again after a failed or unsupported start.
#[tauri::command]
pub async fn retry_startup(app: AppHandle) -> Result<StartupStatus, CommandError> {
    blocking(app, "retry_startup", |app, state| {
        let status = state.retry_startup(Utc::now());
        appearance::apply_stored(app, state);
        Ok(status)
    })
    .await
}

#[tauri::command]
pub async fn today(app: AppHandle) -> Result<String, CommandError> {
    with_core(app, "today", |core| core.today(Utc::now())).await
}

#[tauri::command]
pub async fn get_preferences(app: AppHandle) -> Result<Preferences, CommandError> {
    with_core(app, "get_preferences", |core| core.preferences()).await
}

/// Stores the preferences, then gives the native window the chosen theme.
#[tauri::command]
pub async fn set_preferences(
    app: AppHandle,
    preferences: Value,
) -> Result<Preferences, CommandError> {
    blocking(app, "set_preferences", move |app, state| {
        let stored = state.lock().set_preferences(preferences)?;
        appearance::apply(app, &stored.theme);
        Ok(stored)
    })
    .await
}

#[tauri::command]
pub async fn entries_on(app: AppHandle, date: String) -> Result<Vec<Entry>, CommandError> {
    with_core(app, "entries_on", move |core| core.entries_on(&date)).await
}

#[tauri::command]
pub async fn list_entries(app: AppHandle) -> Result<Vec<Entry>, CommandError> {
    with_core(app, "list_entries", |core| core.list_entries()).await
}

#[tauri::command]
pub async fn search_entries(
    app: AppHandle,
    request: SearchRequest,
) -> Result<Vec<Entry>, CommandError> {
    with_journal(app, "search_entries", move |journal| {
        journal.search(&request)
    })
    .await
}
#[tauri::command]
pub async fn reading_report(
    app: AppHandle,
    request: SearchRequest,
) -> Result<ReadingReport, CommandError> {
    with_journal(app, "reading_report", move |journal| {
        journal.reading_report(&request)
    })
    .await
}
#[tauri::command]
pub async fn weekly_review(app: AppHandle, date: String) -> Result<WeeklyReview, CommandError> {
    with_journal(app, "weekly_review", move |journal| {
        journal.weekly_review(&date)
    })
    .await
}
#[tauri::command]
pub async fn save_weekly_notes(
    app: AppHandle,
    date: String,
    notes: String,
    revision: u32,
) -> Result<WeeklyReview, CommandError> {
    with_journal(app, "save_weekly_notes", move |journal| {
        journal.save_weekly_notes(&date, &notes, revision)
    })
    .await
}
#[tauri::command]
pub async fn generate_weekly_summary(
    app: AppHandle,
    date: String,
) -> Result<WeeklyReview, CommandError> {
    with_journal(app, "generate_weekly_summary", move |journal| {
        journal.generate_weekly_summary(&date)
    })
    .await
}
#[tauri::command]
pub async fn clear_reading_summaries(app: AppHandle) -> Result<(), CommandError> {
    with_journal(app, "clear_reading_summaries", |journal| {
        journal.clear_reading_summaries()
    })
    .await
}
#[tauri::command]
pub async fn list_milestones(app: AppHandle) -> Result<Vec<Milestone>, CommandError> {
    with_journal(app, "list_milestones", |journal| journal.milestones()).await
}
#[tauri::command]
pub async fn save_milestone(
    app: AppHandle,
    milestone: Milestone,
) -> Result<Milestone, CommandError> {
    with_journal(app, "save_milestone", move |journal| {
        journal.save_milestone(milestone)
    })
    .await
}
#[tauri::command]
pub async fn delete_milestone(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "delete_milestone", move |journal| {
        journal.delete_milestone(&id, revision)
    })
    .await
}

#[tauri::command]
pub async fn save_entry(app: AppHandle, entry: Value) -> Result<Entry, CommandError> {
    with_core(app, "save_entry", move |core| core.save_entry(entry)).await
}

#[tauri::command]
pub async fn trash_entry(app: AppHandle, id: String, revision: u32) -> Result<(), CommandError> {
    with_core(app, "trash_entry", move |core| {
        core.trash_entry(&id, revision, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn list_trash(app: AppHandle) -> Result<Vec<TrashItem>, CommandError> {
    with_core(app, "list_trash", |core| core.list_trash()).await
}

#[tauri::command]
pub async fn restore_entry(app: AppHandle, id: String) -> Result<Entry, CommandError> {
    with_core(app, "restore_entry", move |core| {
        core.restore_entry(&id, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn delete_entry_permanently(app: AppHandle, id: String) -> Result<(), CommandError> {
    with_core(app, "delete_entry_permanently", move |core| {
        core.delete_entry_permanently(&id)
    })
    .await
}

#[tauri::command]
pub async fn purge_expired_trash(app: AppHandle) -> Result<(), CommandError> {
    with_core(app, "purge_expired_trash", |core| {
        core.purge_expired_trash(Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn backup_status(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "backup_status", |_, state| {
        Ok(state.backup_status(Utc::now()))
    })
    .await
}

/// Opens the native folder dialog; cancelling leaves the status unchanged. The chosen folder is
/// refused when it is the data folder or inside it, or when a test file cannot be published.
#[tauri::command]
pub async fn choose_backup_folder(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "choose_backup_folder", |app, state| {
        // The dialog is answered without holding the journal.
        let picked = file_dialog(app, "Choose a backup folder").blocking_pick_folder();
        let folder = picked
            .map(|path| path.into_path())
            .transpose()
            .map_err(|_| Error::BackupFolder)?;
        match folder {
            Some(folder) => state.choose_backup_folder(folder, Utc::now()),
            None => Ok(state.backup_status(Utc::now())),
        }
    })
    .await
}

#[tauri::command]
pub async fn set_backup_passphrase(
    app: AppHandle,
    passphrase: String,
    remember: bool,
) -> Result<BackupStatus, CommandError> {
    let passphrase = Zeroizing::new(passphrase);
    blocking(app, "set_backup_passphrase", move |_, state| {
        state.set_backup_passphrase(passphrase, remember, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn forget_backup_passphrase(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "forget_backup_passphrase", |_, state| {
        state.forget_backup_passphrase(Utc::now())
    })
    .await
}

/// Backs up now. The clock is read once no other backup is being published.
#[tauri::command]
pub async fn backup_now(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "backup_now", |_, state| state.backup_now(Utc::now)).await
}

/// Runs the daily backup when it is due. The clock is read once no other backup is being
/// published.
#[tauri::command]
pub async fn run_daily_backup(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "run_daily_backup", |_, state| {
        state.run_daily_backup(Utc::now)
    })
    .await
}

#[tauri::command]
pub async fn list_backups(app: AppHandle) -> Result<Vec<BackupRecord>, CommandError> {
    blocking(app, "list_backups", |_, state| state.list_backups()).await
}

/// Opens the native open dialog for `.age` backups; native state keeps the chosen path.
#[tauri::command]
pub async fn choose_restore_file(app: AppHandle) -> Result<Option<PickedBackup>, CommandError> {
    blocking(app, "choose_restore_file", |app, state| {
        let start = state.lock().backup_folder();
        let mut dialog = file_dialog(app, "Choose a backup to restore")
            .add_filter("Through the Days backup", &["age"]);
        if let Some(folder) = start {
            dialog = dialog.set_directory(folder);
        }
        let picked = dialog
            .blocking_pick_file()
            .and_then(|path| path.into_path().ok());
        Ok(state.lock().pick_restore_file(picked))
    })
    .await
}

/// Replaces the journal with a verified backup. `without_safety_backup` is the person's
/// confirmation that a journal which cannot be backed up first may be replaced anyway. The
/// clock is read once no other backup is being published.
#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    source: RestoreSource,
    passphrase: String,
    without_safety_backup: bool,
) -> Result<RestoreOutcome, CommandError> {
    let passphrase = Zeroizing::new(passphrase);
    blocking(app, "restore_backup", move |app, state| {
        restore_journal(app, state, source, &passphrase, without_safety_backup)
    })
    .await
}

/// The restore workflow, shared by the command and its isolated native-runtime tests.
fn restore_journal<R: tauri::Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    source: RestoreSource,
    passphrase: &str,
    without_safety_backup: bool,
) -> Result<RestoreOutcome, CommandError> {
    if let Some(ai) = app.try_state::<Ai>() {
        ai.cancel();
    }
    if let Some(ai) = app.try_state::<OpenAi>() {
        ai.0.cancel();
    }
    let outcome = state.restore_backup(source, passphrase, without_safety_backup, Utc::now)?;
    // The restored journal brings its own preferences.
    appearance::apply_stored(app, state);
    Ok(outcome)
}

/// Upgrades an older journal; a `null` passphrase uses the one already in this session.
#[tauri::command]
pub async fn migrate_journal(
    app: AppHandle,
    passphrase: Option<String>,
    remember: bool,
) -> Result<StartupStatus, CommandError> {
    let passphrase = passphrase.map(Zeroizing::new);
    blocking(app, "migrate_journal", move |app, state| {
        let status = state.migrate_journal(passphrase, remember, Utc::now())?;
        appearance::apply_stored(app, state);
        Ok(status)
    })
    .await
}

/// Erases the journal and its backup settings, then the AI key, settings and request records.
/// A failure of the journal's erasure is reported first.
#[tauri::command]
pub async fn erase_app_data(
    app: AppHandle,
    confirmation: String,
) -> Result<StartupStatus, CommandError> {
    blocking(app, "erase_app_data", move |app, state| {
        erase_journal(app, state, &confirmation)
    })
    .await
}

/// The erasure workflow, shared by the command and its isolated native-runtime tests.
fn erase_journal<R: tauri::Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    confirmation: &str,
) -> Result<StartupStatus, CommandError> {
    state.lock().require_data_owner()?;
    if let Some(ai) = app.try_state::<Ai>() {
        ai.cancel();
    }
    if let Some(ai) = app.try_state::<OpenAi>() {
        ai.0.cancel();
    }
    let erased = state.erase_app_data(confirmation, Utc::now());
    // A fresh journal has the default, system appearance.
    appearance::apply_stored(app, state);
    let ai_erased = match app.try_state::<Ai>() {
        Some(ai) if confirmation == ERASE_CONFIRMATION => ai.erase(),
        _ => Ok(()),
    };
    let openai_erased = match app.try_state::<OpenAi>() {
        Some(ai) if confirmation == ERASE_CONFIRMATION => ai.0.erase(),
        _ => Ok(()),
    };
    let status = erased?;
    ai_erased.and(openai_erased).map(|()| status)
}

/// Whether AI assistance is connected, with the tested models offered. Never the key.
#[tauri::command]
pub async fn ai_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "ai_status", |ai| Ok(ai.status())).await
}

/// Saves the API key in Keychain, replacing any earlier one, and checks it without journal
/// content. The key arrives as a `String` and moves into `Zeroizing` at once.
#[tauri::command]
pub async fn save_ai_key(app: AppHandle, key: String) -> Result<AiStatus, CommandError> {
    let key = Zeroizing::new(key);
    with_ai(app, "save_ai_key", move |ai| ai.save_key(key, Utc::now())).await
}

/// Checks the saved key again.
#[tauri::command]
pub async fn check_ai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "check_ai_key", |ai| ai.check_key(Utc::now())).await
}

#[tauri::command]
pub async fn remove_ai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "remove_ai_key", |ai| ai.remove_key()).await
}

#[tauri::command]
pub async fn select_ai_model(app: AppHandle, model: String) -> Result<AiStatus, CommandError> {
    with_ai(app, "select_ai_model", move |ai| ai.select_model(&model)).await
}

/// Sends one field for corrections, after the person's consent in the send preview. The text
/// and the answer are never kept; only the request's metadata is recorded.
#[tauri::command]
pub async fn request_corrections(
    app: AppHandle,
    request: CorrectionRequest,
) -> Result<CorrectionsResult, CommandError> {
    with_ai(app, "request_corrections", move |ai| {
        ai.request_corrections(request, Utc::now())
    })
    .await
}

/// Records how many corrections of a request the person accepted, when the review closes.
#[tauri::command]
pub async fn finish_corrections(
    app: AppHandle,
    request_id: String,
    accepted: u32,
) -> Result<(), CommandError> {
    with_ai(app, "finish_corrections", move |ai| {
        ai.finish_corrections(&request_id, accepted);
        Ok(())
    })
    .await
}

/// Cancels the AI request in progress; its result is never applied.
#[tauri::command]
pub async fn cancel_ai_request(app: AppHandle) -> Result<(), CommandError> {
    with_ai(app, "cancel_ai_request", |ai| {
        ai.cancel();
        Ok(())
    })
    .await
}

/// Called by the renderer once pending saves are flushed after `app://flush-request`.
#[tauri::command]
pub fn confirm_exit(app: AppHandle) {
    exit::confirm_and_exit(&app);
}

/// Called by the renderer when a save still failed after `app://flush-request`: the app stays
/// open with the unsaved writing, and a later quit asks again.
#[tauri::command]
pub fn cancel_exit(app: AppHandle) {
    exit::cancel(&app);
}

/// The renderer and the shell are built separately, so a renamed command or argument would only
/// fail inside the running app. These checks read both sources and compare them.

#[tauri::command]
pub async fn guided_exercises(
    app: AppHandle,
) -> Result<Vec<journal_core::GuidedExercise>, CommandError> {
    with_journal(app, "guided_exercises", |journal| {
        journal.guided_exercises()
    })
    .await
}
#[tauri::command]
pub async fn guided_exercise(
    app: AppHandle,
    id: String,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "guided_exercise", move |journal| {
        journal.guided_exercise(&id)
    })
    .await
}
#[tauri::command]
pub async fn save_guided_exercise(
    app: AppHandle,
    exercise: journal_core::GuidedExercise,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "save_guided_exercise", move |journal| {
        journal.save_guided_exercise(exercise, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn guided_exercise_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<journal_core::GuidedExercise>, CommandError> {
    with_journal(app, "guided_exercise_history", move |journal| {
        journal.guided_exercise_history(&id)
    })
    .await
}
#[tauri::command]
pub async fn trash_guided_exercise(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_guided_exercise", move |journal| {
        journal.trash_guided_exercise(&id, revision, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn guided_trash(
    app: AppHandle,
) -> Result<Vec<journal_core::GuidedTrashItem>, CommandError> {
    with_journal(app, "guided_trash", |journal| journal.guided_trash()).await
}
#[tauri::command]
pub async fn restore_guided_exercise(
    app: AppHandle,
    id: String,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "restore_guided_exercise", move |journal| {
        journal.restore_guided_exercise(&id, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn delete_guided_exercise(app: AppHandle, id: String) -> Result<(), CommandError> {
    with_journal(app, "delete_guided_exercise", move |journal| {
        journal.permanently_delete_guided_exercise(&id)
    })
    .await
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedActionRequest {
    pub guided_id: String,
    pub revision: u32,
    pub operation_id: String,
    pub step: String,
}
#[tauri::command]
pub async fn create_action_from_guided(
    app: AppHandle,
    request: GuidedActionRequest,
) -> Result<journal_core::CbtActionPlan, CommandError> {
    with_journal(app, "create_action_from_guided", move |journal| {
        journal.create_action_from_guided(
            &request.guided_id,
            request.revision,
            &request.operation_id,
            &request.step,
            Utc::now().timestamp(),
        )
    })
    .await
}

#[cfg(test)]
#[path = "command_lifecycle_tests.rs"]
mod lifecycle_tests;

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    type Commands = BTreeMap<String, BTreeSet<String>>;

    /// Commands invoked by `apps/desktop/src/api/tauri.ts`, with their argument names.
    fn renderer_calls() -> Commands {
        let source = include_str!("../../src/api/tauri.ts");
        let mut calls = Commands::new();
        for (index, _) in source.match_indices("call<") {
            let rest = &source[index..];
            let paren = rest.find('(').unwrap();
            // Skip the helper's own definition, `call<T>(command, …)`.
            if !rest[..paren].ends_with('>') || !rest[paren + 1..].starts_with('\'') {
                continue;
            }
            let open = paren + 2;
            let close = open + rest[open..].find('\'').unwrap();
            let after = rest[close + 1..].trim_start();
            let arguments = match after.strip_prefix(',') {
                Some(object) => {
                    let object = object.trim_start().strip_prefix('{').unwrap();
                    object[..object.find('}').unwrap()]
                        .split(',')
                        .filter_map(|argument| argument.split(':').next())
                        .map(str::trim)
                        .filter(|argument| !argument.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                None => BTreeSet::new(),
            };
            calls.insert(rest[open..close].to_owned(), arguments);
        }
        calls
    }

    /// The shell's commands with their argument names as the renderer must send them.
    fn native_commands() -> Commands {
        [
            include_str!("commands.rs"),
            include_str!("practice_commands.rs"),
        ]
        .into_iter()
        .flat_map(|source| source.split(concat!("#[tauri::", "command]")).skip(1))
        .map(|segment| {
            let start = segment.find("fn ").unwrap() + 3;
            let open = start + segment[start..].find('(').unwrap();
            let close = open + segment[open..].find(')').unwrap();
            let arguments = segment[open + 1..close]
                .split(',')
                .filter_map(|parameter| parameter.split(':').next())
                .map(str::trim)
                .filter(|parameter| !parameter.is_empty() && *parameter != "app")
                .map(camel_case)
                .collect();
            (segment[start..open].trim().to_owned(), arguments)
        })
        .collect()
    }

    /// Commands registered with `generate_handler!` in `lib.rs`.
    fn registered() -> BTreeSet<String> {
        let source = include_str!("lib.rs");
        let start = source.find("generate_handler![").unwrap();
        let end = start + source[start..].find(']').unwrap();
        source[start..end]
            .split("commands::")
            .skip(1)
            .map(|item| {
                item.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .next()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    }

    /// Tauri's default mapping of a Rust parameter name to its JavaScript key.
    fn camel_case(name: &str) -> String {
        let mut words = name.split('_');
        let first = words.next().unwrap_or_default().to_owned();
        words.fold(first, |mut key, word| {
            let mut letters = word.chars();
            if let Some(initial) = letters.next() {
                key.extend(initial.to_uppercase());
                key.push_str(letters.as_str());
            }
            key
        })
    }

    #[test]
    fn every_command_is_registered_and_called_with_its_argument_names() {
        let native = native_commands();
        assert!(native.contains_key("startup_status"));
        assert_eq!(registered(), native.keys().cloned().collect());
        assert_eq!(renderer_calls(), native);
    }

    #[test]
    fn parameters_map_to_camel_case_keys() {
        assert_eq!(camel_case("passphrase"), "passphrase");
        assert_eq!(camel_case("without_safety_backup"), "withoutSafetyBackup");
    }
}
