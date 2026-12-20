//! Looking Back reuses the journal authority; IPC owns no source or persistence rules.
use super::*;
use journal_core::{MemoryCardView, MemoryQuery, MemoryResult, MemorySourceRef};

#[tauri::command]
pub async fn looking_back(
    app: AppHandle,
    query: MemoryQuery,
) -> Result<MemoryResult, CommandError> {
    with_journal(app, "looking_back", move |journal| {
        journal.looking_back(&query)
    })
    .await
}
#[tauri::command]
pub async fn pin_memory(
    app: AppHandle,
    id: String,
    title: String,
    source: MemorySourceRef,
) -> Result<MemoryCardView, CommandError> {
    with_journal(app, "pin_memory", move |journal| {
        journal.pin_memory(&id, &title, &source, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn get_memory_cards(
    app: AppHandle,
    include_hidden: bool,
) -> Result<Vec<MemoryCardView>, CommandError> {
    with_journal(app, "get_memory_cards", move |journal| {
        journal.memory_cards(include_hidden)
    })
    .await
}
#[tauri::command]
pub async fn update_memory_card(
    app: AppHandle,
    id: String,
    revision: u32,
    title: String,
    hidden: bool,
) -> Result<MemoryCardView, CommandError> {
    with_journal(app, "update_memory_card", move |journal| {
        journal.update_memory_card(&id, revision, &title, hidden)
    })
    .await
}
#[tauri::command]
pub async fn delete_memory_card(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "delete_memory_card", move |journal| {
        journal.delete_memory_card(&id, revision)
    })
    .await
}
