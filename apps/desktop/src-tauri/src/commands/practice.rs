use super::*;

#[tauri::command]
pub async fn cbt_evidence(
    app: AppHandle,
    from: String,
    to: String,
) -> Result<journal_core::CbtEvidence, CommandError> {
    with_journal(app, "cbt_evidence", move |journal| {
        journal.cbt_evidence(&from, &to)
    })
    .await
}

#[tauri::command]
pub async fn cbt_sessions(app: AppHandle) -> Result<Vec<CbtSession>, CommandError> {
    with_journal(app, "cbt_sessions", move |journal| journal.cbt_sessions()).await
}

#[tauri::command]
pub async fn cbt_session(app: AppHandle, id: String) -> Result<CbtSession, CommandError> {
    with_journal(app, "cbt_session", move |journal| journal.cbt_session(&id)).await
}

#[tauri::command]
pub async fn save_cbt_session(
    app: AppHandle,
    session: CbtSession,
) -> Result<CbtSession, CommandError> {
    with_journal(app, "save_cbt_session", move |journal| {
        journal.save_cbt_session(session, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_session_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtSession>, CommandError> {
    with_journal(app, "cbt_session_history", move |journal| {
        journal.cbt_session_history(&id)
    })
    .await
}

#[tauri::command]
pub async fn trash_cbt_session(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_cbt_session", move |journal| {
        journal.trash_cbt_session(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_trash(app: AppHandle) -> Result<Vec<CbtTrashItem>, CommandError> {
    with_journal(app, "cbt_trash", move |journal| journal.cbt_trash()).await
}

#[tauri::command]
pub async fn restore_cbt_session(app: AppHandle, id: String) -> Result<CbtSession, CommandError> {
    with_journal(app, "restore_cbt_session", move |journal| {
        journal.restore_cbt_session(&id, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn delete_cbt_session_permanently(
    app: AppHandle,
    id: String,
) -> Result<(), CommandError> {
    with_journal(app, "delete_cbt_session_permanently", move |journal| {
        journal.permanently_delete_cbt_session(&id)
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plans(app: AppHandle) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_action_plans", move |journal| {
        journal.cbt_action_plans()
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plan(app: AppHandle, id: String) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "cbt_action_plan", move |journal| {
        journal.cbt_action_plan(&id)
    })
    .await
}

#[tauri::command]
pub async fn save_cbt_action_plan(
    app: AppHandle,
    plan: CbtActionPlan,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "save_cbt_action_plan", move |journal| {
        journal.save_cbt_action_plan(plan, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_action_plan_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_action_plan_history", move |journal| {
        journal.cbt_action_plan_history(&id)
    })
    .await
}

#[tauri::command]
pub async fn trash_cbt_action_plan(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_cbt_action_plan", move |journal| {
        journal.trash_cbt_action_plan(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn cbt_plan_trash(app: AppHandle) -> Result<Vec<CbtPlanTrashItem>, CommandError> {
    with_journal(app, "cbt_plan_trash", move |journal| {
        journal.cbt_plan_trash()
    })
    .await
}

#[tauri::command]
pub async fn restore_cbt_action_plan(
    app: AppHandle,
    id: String,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "restore_cbt_action_plan", move |journal| {
        journal.restore_cbt_action_plan(&id, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn delete_cbt_action_plan_permanently(
    app: AppHandle,
    id: String,
) -> Result<(), CommandError> {
    with_journal(app, "delete_cbt_action_plan_permanently", move |journal| {
        journal.permanently_delete_cbt_action_plan(&id)
    })
    .await
}

#[tauri::command]
pub async fn cbt_review_reminders(app: AppHandle) -> Result<Vec<CbtActionPlan>, CommandError> {
    with_journal(app, "cbt_review_reminders", move |journal| {
        journal.cbt_review_reminders(Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn dismiss_cbt_review_reminder(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<CbtActionPlan, CommandError> {
    with_journal(app, "dismiss_cbt_review_reminder", move |journal| {
        journal.dismiss_cbt_review_reminder(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn guided_exercises(
    app: AppHandle,
) -> Result<Vec<journal_core::GuidedExercise>, CommandError> {
    with_journal(app, "guided_exercises", |journal| {
        journal.guided_exercises()
    })
    .await
}

#[tauri::command]
pub async fn guided_exercise(
    app: AppHandle,
    id: String,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "guided_exercise", move |journal| {
        journal.guided_exercise(&id)
    })
    .await
}

#[tauri::command]
pub async fn save_guided_exercise(
    app: AppHandle,
    exercise: journal_core::GuidedExercise,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "save_guided_exercise", move |journal| {
        journal.save_guided_exercise(exercise, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn guided_exercise_history(
    app: AppHandle,
    id: String,
) -> Result<Vec<journal_core::GuidedExercise>, CommandError> {
    with_journal(app, "guided_exercise_history", move |journal| {
        journal.guided_exercise_history(&id)
    })
    .await
}

#[tauri::command]
pub async fn trash_guided_exercise(
    app: AppHandle,
    id: String,
    revision: u32,
) -> Result<(), CommandError> {
    with_journal(app, "trash_guided_exercise", move |journal| {
        journal.trash_guided_exercise(&id, revision, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn guided_trash(
    app: AppHandle,
) -> Result<Vec<journal_core::GuidedTrashItem>, CommandError> {
    with_journal(app, "guided_trash", |journal| journal.guided_trash()).await
}

#[tauri::command]
pub async fn restore_guided_exercise(
    app: AppHandle,
    id: String,
) -> Result<journal_core::GuidedExercise, CommandError> {
    with_journal(app, "restore_guided_exercise", move |journal| {
        journal.restore_guided_exercise(&id, Utc::now().timestamp())
    })
    .await
}

#[tauri::command]
pub async fn delete_guided_exercise(app: AppHandle, id: String) -> Result<(), CommandError> {
    with_journal(app, "delete_guided_exercise", move |journal| {
        journal.permanently_delete_guided_exercise(&id)
    })
    .await
}

#[tauri::command]
pub async fn create_action_from_guided(
    app: AppHandle,
    request: GuidedActionRequest,
) -> Result<journal_core::CbtActionPlan, CommandError> {
    with_journal(app, "create_action_from_guided", move |journal| {
        journal.create_action_from_guided(
            &request.guided_id,
            request.revision,
            &request.operation_id,
            &request.step,
            Utc::now().timestamp(),
        )
    })
    .await
}
