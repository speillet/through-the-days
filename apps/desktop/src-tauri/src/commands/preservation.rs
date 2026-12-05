use super::*;

#[tauri::command]
pub async fn backup_status(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "backup_status", |_, state| {
        Ok(state.backup_status(Utc::now()))
    })
    .await
}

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

#[tauri::command]
pub async fn backup_now(app: AppHandle) -> Result<BackupStatus, CommandError> {
    blocking(app, "backup_now", |_, state| state.backup_now(Utc::now)).await
}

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

#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    source: RestoreSource,
    passphrase: String,
    without_safety_backup: bool,
) -> Result<RestoreOutcome, CommandError> {
    let passphrase = Zeroizing::new(passphrase);
    blocking(app, "restore_backup", move |app, state| {
        PreservationService::restore(app, state, source, &passphrase, without_safety_backup)
    })
    .await
}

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

#[tauri::command]
pub async fn erase_app_data(
    app: AppHandle,
    confirmation: String,
) -> Result<StartupStatus, CommandError> {
    blocking(app, "erase_app_data", move |app, state| {
        PreservationService::erase(app, state, &confirmation)
    })
    .await
}
