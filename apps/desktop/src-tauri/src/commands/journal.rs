use super::*;

#[tauri::command]
pub async fn get_preferences(app: AppHandle) -> Result<Preferences, CommandError> {
    with_core(app, "get_preferences", JournalService::preferences).await
}

#[tauri::command]
pub async fn set_preferences(
    app: AppHandle,
    preferences: Value,
) -> Result<Preferences, CommandError> {
    blocking(app, "set_preferences", move |app, state| {
        let stored = JournalService::set_preferences(&mut state.lock(), preferences)?;
        appearance::apply(app, &stored.theme);
        Ok(stored)
    })
    .await
}

#[tauri::command]
pub async fn entries_on(app: AppHandle, date: String) -> Result<Vec<Entry>, CommandError> {
    with_core(app, "entries_on", move |core| {
        JournalService::entries_on(core, &date)
    })
    .await
}

#[tauri::command]
pub async fn list_entries(app: AppHandle) -> Result<Vec<Entry>, CommandError> {
    with_core(app, "list_entries", JournalService::list_entries).await
}

#[tauri::command]
pub async fn save_entry(app: AppHandle, entry: Value) -> Result<Entry, CommandError> {
    with_core(app, "save_entry", move |core| {
        JournalService::save_entry(core, entry)
    })
    .await
}

#[tauri::command]
pub async fn trash_entry(app: AppHandle, id: String, revision: u32) -> Result<(), CommandError> {
    with_core(app, "trash_entry", move |core| {
        JournalService::trash_entry(core, &id, revision, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn list_trash(app: AppHandle) -> Result<Vec<TrashItem>, CommandError> {
    with_core(app, "list_trash", JournalService::list_trash).await
}

#[tauri::command]
pub async fn restore_entry(app: AppHandle, id: String) -> Result<Entry, CommandError> {
    with_core(app, "restore_entry", move |core| {
        JournalService::restore_entry(core, &id, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn delete_entry_permanently(app: AppHandle, id: String) -> Result<(), CommandError> {
    with_core(app, "delete_entry_permanently", move |core| {
        JournalService::delete_entry(core, &id)
    })
    .await
}

#[tauri::command]
pub async fn purge_expired_trash(app: AppHandle) -> Result<(), CommandError> {
    with_core(app, "purge_expired_trash", |core| {
        JournalService::purge_expired(core, Utc::now())
    })
    .await
}
