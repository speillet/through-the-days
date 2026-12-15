//! Local read-only topic recall delegates to the existing journal authority.
use super::*;
use journal_core::{TopicRecallChoice, TopicRecallQuery, TopicRecallReport};
#[tauri::command]
pub async fn topic_recall_options(app: AppHandle) -> Result<Vec<TopicRecallChoice>, CommandError> {
    with_journal(app, "topic_recall_options", Journal::topic_recall_options).await
}
#[tauri::command]
pub async fn recall_topic(
    app: AppHandle,
    query: TopicRecallQuery,
) -> Result<TopicRecallReport, CommandError> {
    with_journal(app, "recall_topic", move |journal| {
        journal.recall_topic(&query)
    })
    .await
}
