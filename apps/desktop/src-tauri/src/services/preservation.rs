use crate::{
    ai::{Ai, OpenAi},
    appearance,
    error::CommandError,
    state::{AppState, ERASE_CONFIRMATION, RestoreOutcome, RestoreSource, StartupStatus},
};
use chrono::Utc;
use tauri::{AppHandle, Manager};

pub(crate) struct PreservationService;

impl PreservationService {
    pub(crate) fn restore<R: tauri::Runtime>(
        app: &AppHandle<R>,
        state: &AppState,
        source: RestoreSource,
        passphrase: &str,
        without_safety_backup: bool,
    ) -> Result<RestoreOutcome, CommandError> {
        if let Some(ai) = app.try_state::<Ai>() {
            ai.cancel();
        }
        if let Some(ai) = app.try_state::<OpenAi>() {
            ai.0.cancel();
        }
        let outcome = state.restore_backup(source, passphrase, without_safety_backup, Utc::now)?;
        appearance::apply_stored(app, state);
        Ok(outcome)
    }

    pub(crate) fn erase<R: tauri::Runtime>(
        app: &AppHandle<R>,
        state: &AppState,
        confirmation: &str,
    ) -> Result<StartupStatus, CommandError> {
        state.lock().require_data_owner()?;
        if let Some(ai) = app.try_state::<Ai>() {
            ai.cancel();
        }
        if let Some(ai) = app.try_state::<OpenAi>() {
            ai.0.cancel();
        }
        let erased = state.erase_app_data(confirmation, Utc::now());
        appearance::apply_stored(app, state);
        let ai_erased = match app.try_state::<Ai>() {
            Some(ai) if confirmation == ERASE_CONFIRMATION => ai.erase(),
            _ => Ok(()),
        };
        let openai_erased = match app.try_state::<OpenAi>() {
            Some(ai) if confirmation == ERASE_CONFIRMATION => ai.0.erase(),
            _ => Ok(()),
        };
        let status = erased?;
        ai_erased.and(openai_erased).map(|()| status)
    }
}
