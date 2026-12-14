//! Read-only comparisons; the journal owns definitions, permissions and calculations.
use super::*;
use journal_core::{PatternOptions, PatternReport, PatternRequest};

#[tauri::command]
pub async fn personal_pattern_options(app: AppHandle) -> Result<PatternOptions, CommandError> {
    with_journal(app, "personal_pattern_options", |journal| {
        journal.personal_pattern_options()
    })
    .await
}
#[tauri::command]
pub async fn personal_patterns(
    app: AppHandle,
    request: PatternRequest,
) -> Result<PatternReport, CommandError> {
    with_journal(app, "personal_patterns", move |journal| {
        journal.personal_patterns(&request, Utc::now().timestamp())
    })
    .await
}
