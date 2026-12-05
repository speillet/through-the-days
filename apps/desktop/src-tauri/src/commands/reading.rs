use super::*;

#[tauri::command]
pub async fn search_entries(
    app: AppHandle,
    request: SearchRequest,
) -> Result<Vec<Entry>, CommandError> {
    with_journal(app, "search_entries", move |journal| {
        ReadingService::search(journal, &request)
    })
    .await
}

#[tauri::command]
pub async fn reading_report(
    app: AppHandle,
    request: SearchRequest,
) -> Result<ReadingReport, CommandError> {
    with_journal(app, "reading_report", move |journal| {
        ReadingService::report(journal, &request)
    })
    .await
}

#[tauri::command]
pub async fn weekly_review(app: AppHandle, date: String) -> Result<WeeklyReview, CommandError> {
    with_journal(app, "weekly_review", move |journal| {
        ReadingService::weekly_review(journal, &date)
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
        ReadingService::save_weekly_notes(journal, &date, &notes, revision)
    })
    .await
}

#[tauri::command]
pub async fn generate_weekly_summary(
    app: AppHandle,
    date: String,
) -> Result<WeeklyReview, CommandError> {
    with_journal(app, "generate_weekly_summary", move |journal| {
        ReadingService::generate_summary(journal, &date)
    })
    .await
}

#[tauri::command]
pub async fn clear_reading_summaries(app: AppHandle) -> Result<(), CommandError> {
    with_journal(app, "clear_reading_summaries", |journal| {
        ReadingService::clear_summaries(journal)
    })
    .await
}

#[tauri::command]
pub async fn list_milestones(app: AppHandle) -> Result<Vec<Milestone>, CommandError> {
    with_journal(app, "list_milestones", ReadingService::milestones).await
}

#[tauri::command]
pub async fn save_milestone(
    app: AppHandle,
    milestone: Milestone,
) -> Result<Milestone, CommandError> {
    with_journal(app, "save_milestone", move |journal| {
        ReadingService::save_milestone(journal, milestone)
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
        ReadingService::delete_milestone(journal, &id, revision)
    })
    .await
}
