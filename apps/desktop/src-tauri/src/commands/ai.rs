use super::*;

#[tauri::command]
pub async fn openai_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "openai_status", |ai| Ok(ai.status())).await
}

#[tauri::command]
pub async fn save_openai_key(app: AppHandle, key: String) -> Result<AiStatus, CommandError> {
    let key = Zeroizing::new(key);
    with_openai(app, "save_openai_key", move |ai| {
        ai.save_key(key, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn check_openai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "check_openai_key", |ai| ai.check_key(Utc::now())).await
}

#[tauri::command]
pub async fn remove_openai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "remove_openai_key", |ai| ai.remove_key()).await
}

#[tauri::command]
pub async fn select_openai_model(app: AppHandle, model: String) -> Result<AiStatus, CommandError> {
    with_openai(app, "select_openai_model", move |ai| {
        ai.select_model(&model)
    })
    .await
}

#[tauri::command]
pub async fn openai_correction_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openai(app, "openai_correction_status", |ai| {
        Ok(ai.correction_status())
    })
    .await
}

#[tauri::command]
pub async fn select_openai_correction_model(
    app: AppHandle,
    model: String,
) -> Result<AiStatus, CommandError> {
    with_openai(app, "select_openai_correction_model", move |ai| {
        ai.select_correction_model(&model)
    })
    .await
}

#[tauri::command]
pub async fn request_openai_corrections(
    app: AppHandle,
    request: CorrectionRequest,
) -> Result<CorrectionsResult, CommandError> {
    with_openai(app, "request_openai_corrections", move |ai| {
        ai.request_corrections(request, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn finish_openai_corrections(
    app: AppHandle,
    request_id: String,
    accepted: u32,
) -> Result<(), CommandError> {
    with_openai(app, "finish_openai_corrections", move |ai| {
        ai.finish_corrections(&request_id, accepted);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn request_cbt_suggestions(
    app: AppHandle,
    request: CbtRequest,
) -> Result<CbtResult, CommandError> {
    with_openai(app, "request_cbt_suggestions", move |ai| {
        ai.request_cbt(request, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn cancel_openai_request(app: AppHandle) -> Result<(), CommandError> {
    with_openai(app, "cancel_openai_request", |ai| {
        ai.cancel();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn ai_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "ai_status", |ai| Ok(ai.status())).await
}

#[tauri::command]
pub async fn save_ai_key(app: AppHandle, key: String) -> Result<AiStatus, CommandError> {
    let key = Zeroizing::new(key);
    with_ai(app, "save_ai_key", move |ai| ai.save_key(key, Utc::now())).await
}

#[tauri::command]
pub async fn check_ai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "check_ai_key", |ai| ai.check_key(Utc::now())).await
}

#[tauri::command]
pub async fn remove_ai_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_ai(app, "remove_ai_key", |ai| ai.remove_key()).await
}

#[tauri::command]
pub async fn select_ai_model(app: AppHandle, model: String) -> Result<AiStatus, CommandError> {
    with_ai(app, "select_ai_model", move |ai| ai.select_model(&model)).await
}

#[tauri::command]
pub async fn request_corrections(
    app: AppHandle,
    request: CorrectionRequest,
) -> Result<CorrectionsResult, CommandError> {
    with_ai(app, "request_corrections", move |ai| {
        ai.request_corrections(request, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn finish_corrections(
    app: AppHandle,
    request_id: String,
    accepted: u32,
) -> Result<(), CommandError> {
    with_ai(app, "finish_corrections", move |ai| {
        ai.finish_corrections(&request_id, accepted);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn cancel_ai_request(app: AppHandle) -> Result<(), CommandError> {
    with_ai(app, "cancel_ai_request", |ai| {
        ai.cancel();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn openrouter_status(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openrouter(app, "openrouter_status", |ai| Ok(ai.status())).await
}

#[tauri::command]
pub async fn save_openrouter_key(app: AppHandle, key: String) -> Result<AiStatus, CommandError> {
    let key = Zeroizing::new(key);
    with_openrouter(app, "save_openrouter_key", move |ai| {
        ai.save_key(key, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn check_openrouter_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openrouter(app, "check_openrouter_key", |ai| ai.check_key(Utc::now())).await
}

#[tauri::command]
pub async fn remove_openrouter_key(app: AppHandle) -> Result<AiStatus, CommandError> {
    with_openrouter(app, "remove_openrouter_key", |ai| ai.remove_key()).await
}

#[tauri::command]
pub async fn select_openrouter_model(
    app: AppHandle,
    model: String,
) -> Result<AiStatus, CommandError> {
    with_openrouter(app, "select_openrouter_model", move |ai| {
        ai.select_model(&model)
    })
    .await
}

#[tauri::command]
pub async fn request_openrouter_corrections(
    app: AppHandle,
    request: CorrectionRequest,
) -> Result<CorrectionsResult, CommandError> {
    with_openrouter(app, "request_openrouter_corrections", move |ai| {
        ai.request_corrections(request, Utc::now())
    })
    .await
}

#[tauri::command]
pub async fn finish_openrouter_corrections(
    app: AppHandle,
    request_id: String,
    accepted: u32,
) -> Result<(), CommandError> {
    with_openrouter(app, "finish_openrouter_corrections", move |ai| {
        ai.finish_corrections(&request_id, accepted);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn cancel_openrouter_request(app: AppHandle) -> Result<(), CommandError> {
    with_openrouter(app, "cancel_openrouter_request", |ai| {
        ai.cancel();
        Ok(())
    })
    .await
}
