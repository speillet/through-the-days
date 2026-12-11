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

use journal_core::{Keyword, KeywordLibrary, KeywordReport, KeywordRequest, KeywordTagSuggestion};

#[tauri::command]
pub async fn get_keyword_library(app: AppHandle) -> Result<KeywordLibrary, CommandError> {
    with_journal(app, "get_keyword_library", Journal::keyword_library).await
}
#[tauri::command]
pub async fn save_keyword(
    app: AppHandle,
    keyword: Keyword,
    revision: u32,
) -> Result<KeywordLibrary, CommandError> {
    with_journal(app, "save_keyword", move |journal| {
        journal.save_keyword(keyword, revision)
    })
    .await
}
#[tauri::command]
pub async fn delete_keyword(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<KeywordLibrary, CommandError> {
    with_journal(app, "delete_keyword", move |journal| {
        journal.delete_keyword(&id, revision)
    })
    .await
}
#[tauri::command]
pub async fn analyse_keywords(
    app: AppHandle,
    request: KeywordRequest,
) -> Result<KeywordReport, CommandError> {
    with_journal(app, "analyse_keywords", move |journal| {
        journal.analyse_keywords(&request, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn approve_keyword_tag(
    app: AppHandle,
    suggestion: KeywordTagSuggestion,
    revision: u32,
) -> Result<TagLibrary, CommandError> {
    with_journal(app, "approve_keyword_tag", move |journal| {
        journal.approve_keyword_tag(&suggestion, revision)
    })
    .await
}
