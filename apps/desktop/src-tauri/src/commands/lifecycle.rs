use super::*;

#[tauri::command]
pub async fn startup_status(app: AppHandle) -> Result<StartupStatus, CommandError> {
    blocking(app, "startup_status", |_, state| Ok(state.startup_status())).await
}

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
pub fn confirm_exit(app: AppHandle) {
    exit::confirm_and_exit(&app);
}

#[tauri::command]
pub fn cancel_exit(app: AppHandle) {
    exit::cancel(&app);
}
