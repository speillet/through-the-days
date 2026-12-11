use super::with_journal;
use crate::error::CommandError;
use chrono::Utc;
use journal_core::{Goal, GoalChange, GoalReport, GoalSurface, Journal};
use tauri::AppHandle;
#[tauri::command]
pub async fn get_goals(app: AppHandle) -> Result<Vec<Goal>, CommandError> {
    with_journal(app, "get_goals", Journal::goals).await
}
#[tauri::command]
pub async fn change_goal(app: AppHandle, change: GoalChange) -> Result<Goal, CommandError> {
    with_journal(app, "change_goal", move |j| {
        j.change_goal(change, Utc::now().timestamp())
    })
    .await
}
#[tauri::command]
pub async fn delete_goal(app: AppHandle, id: String, revision: u32) -> Result<(), CommandError> {
    with_journal(app, "delete_goal", move |j| j.delete_goal(&id, revision)).await
}
#[tauri::command]
pub async fn goal_reports(
    app: AppHandle,
    surface: GoalSurface,
    date: Option<String>,
) -> Result<Vec<GoalReport>, CommandError> {
    with_journal(app, "goal_reports", move |j| {
        j.goal_reports(surface, date.as_deref(), Utc::now().timestamp())
    })
    .await
}
