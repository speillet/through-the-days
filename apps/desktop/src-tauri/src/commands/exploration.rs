use super::*;
use journal_core::{TagChange, TagLibrary};

#[tauri::command]
pub async fn get_tags(app: AppHandle) -> Result<TagLibrary, CommandError> {
    with_journal(app, "get_tags", Journal::tags).await
}

#[tauri::command]
pub async fn change_tags(
    app: AppHandle,
    change: TagChange,
    revision: u32,
) -> Result<TagLibrary, CommandError> {
    with_journal(app, "change_tags", move |journal| {
        journal.change_tags(change, revision)
    })
    .await
}
