//! Native shell of Through the Days.
//!
//! The renderer reaches the journal only through the commands in `commands.rs`: it never sends
//! filesystem paths or SQL. The journal itself is `journal-core`. The application data folder,
//! its ownership lock and the backup Keychain item come from `journal-host`, shared with the
//! planned terminal journal. This crate adds a single running copy of the installed app,
//! startup and migration, the backup folder and passphrase (native dialogs and Keychain),
//! restore, erasure, the native appearance, metadata-only diagnostics, a quit that waits for
//! pending saves, and optional AI assistance through a provider the person connects with their
//! own key.

mod ai;
mod appearance;
mod commands;
mod diagnostics;
mod error;
mod exit;
mod keychain;
#[cfg(target_os = "macos")]
mod menu;
mod practice_commands;
mod services;
mod single_instance;
#[cfg(debug_assertions)]
mod smoke;
mod state;
#[cfg(test)]
mod testing;

use journal_host::paths;
use std::{error::Error, sync::mpsc, thread};
use tauri::{App, Manager};

/// Starts the application.
pub fn run() {
    // First: a second copy of the app must exit before anything else touches the data folder.
    let builder = single_instance::guard(tauri::Builder::default())
        .plugin(tauri_plugin_dialog::init())
        .manage(exit::ExitGate::default())
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            commands::looking_back,
            commands::personal_pattern_options,
            commands::personal_patterns,
            commands::topic_recall_options,
            commands::recall_topic,
            commands::journal_question_status,
            commands::prepare_journal_question,
            commands::send_journal_question,
            commands::save_question_answer,
            commands::get_question_answers,
            commands::review_question_interpretation,
            commands::delete_question_answer,
            commands::pin_memory,
            commands::get_memory_cards,
            commands::update_memory_card,
            commands::delete_memory_card,
            commands::semantic_topic_status,
            commands::semantic_topic_sources,
            commands::prepare_semantic_topics,
            commands::send_semantic_topics,
            commands::save_semantic_topics,
            commands::get_semantic_runs,
            commands::review_semantic_match,
            commands::delete_semantic_run,
            practice_commands::cbt_analysis_status,
            practice_commands::prepare_cbt_journal_analysis,
            practice_commands::send_cbt_journal_analysis,
            practice_commands::accept_cbt_journal_analysis,
            practice_commands::cancel_cbt_journal_analysis,
            practice_commands::create_cbt_practice,
            practice_commands::cbt_journal_sources,
            practice_commands::cbt_source_manifest,
            practice_commands::cbt_practices,
            practice_commands::cbt_practice,
            practice_commands::save_cbt_practice,
            practice_commands::clear_cbt_practice_analysis,
            practice_commands::cbt_practice_history,
            practice_commands::cbt_practice_attempts,
            practice_commands::create_cbt_practice_attempt,
            practice_commands::trash_cbt_practice,
            practice_commands::cbt_practice_trash,
            practice_commands::restore_cbt_practice,
            practice_commands::delete_cbt_practice_permanently,
            commands::cbt_evidence,
            commands::guided_exercises,
            commands::guided_exercise,
            commands::save_guided_exercise,
            commands::guided_exercise_history,
            commands::trash_guided_exercise,
            commands::guided_trash,
            commands::restore_guided_exercise,
            commands::delete_guided_exercise,
            commands::create_action_from_guided,
            commands::cbt_sessions,
            commands::cbt_session,
            commands::save_cbt_session,
            commands::cbt_session_history,
            commands::trash_cbt_session,
            commands::cbt_trash,
            commands::restore_cbt_session,
            commands::delete_cbt_session_permanently,
            commands::cbt_action_plans,
            commands::cbt_action_plan,
            commands::save_cbt_action_plan,
            commands::cbt_action_plan_history,
            commands::trash_cbt_action_plan,
            commands::cbt_plan_trash,
            commands::restore_cbt_action_plan,
            commands::delete_cbt_action_plan_permanently,
            commands::cbt_review_reminders,
            commands::dismiss_cbt_review_reminder,
            commands::startup_status,
            commands::retry_startup,
            commands::today,
            commands::get_preferences,
            commands::set_preferences,
            commands::entries_on,
            commands::list_entries,
            commands::search_entries,
            commands::get_tags,
            commands::get_goals,
            commands::change_goal,
            commands::delete_goal,
            commands::goal_reports,
            commands::get_keyword_library,
            commands::save_keyword,
            commands::delete_keyword,
            commands::analyse_keywords,
            commands::approve_keyword_tag,
            commands::change_tags,
            commands::reading_report,
            commands::weekly_review,
            commands::save_weekly_notes,
            commands::generate_weekly_summary,
            commands::clear_reading_summaries,
            commands::list_milestones,
            commands::save_milestone,
            commands::delete_milestone,
            commands::save_entry,
            commands::trash_entry,
            commands::list_trash,
            commands::restore_entry,
            commands::delete_entry_permanently,
            commands::purge_expired_trash,
            commands::backup_status,
            commands::choose_backup_folder,
            commands::set_backup_passphrase,
            commands::forget_backup_passphrase,
            commands::backup_now,
            commands::run_daily_backup,
            commands::list_backups,
            commands::choose_restore_file,
            commands::restore_backup,
            commands::migrate_journal,
            commands::erase_app_data,
            commands::openrouter_status,
            commands::save_openrouter_key,
            commands::check_openrouter_key,
            commands::remove_openrouter_key,
            commands::select_openrouter_model,
            commands::request_openrouter_corrections,
            commands::finish_openrouter_corrections,
            commands::cancel_openrouter_request,
            commands::openai_status,
            commands::save_openai_key,
            commands::check_openai_key,
            commands::remove_openai_key,
            commands::select_openai_model,
            commands::openai_correction_status,
            commands::select_openai_correction_model,
            commands::request_openai_corrections,
            commands::finish_openai_corrections,
            commands::request_cbt_suggestions,
            commands::cancel_openai_request,
            commands::ai_status,
            commands::save_ai_key,
            commands::check_ai_key,
            commands::remove_ai_key,
            commands::select_ai_model,
            commands::request_corrections,
            commands::finish_corrections,
            commands::cancel_ai_request,
            commands::confirm_exit,
            commands::cancel_exit,
        ]);
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::build).on_menu_event(menu::on_menu_event);
    #[cfg(debug_assertions)]
    let builder = builder.on_page_load(smoke::on_page_load);
    match builder.build(tauri::generate_context!()) {
        Ok(app) => app.run(exit::on_run_event),
        Err(_) => {
            diagnostics::record("start application", "unknown");
            std::process::exit(1);
        }
    }
}

fn launch_secret_store(item: keychain::Item, _fixture: bool) -> Box<dyn keychain::SecretStore> {
    #[cfg(debug_assertions)]
    if _fixture {
        return smoke::memory_secret_store();
    }
    keychain::platform_store(item)
}

fn launch_openai(data_dir: &std::path::Path, _fixture: bool) -> ai::OpenAi {
    #[cfg(debug_assertions)]
    if _fixture {
        return smoke::fixture_openai(data_dir);
    }
    ai::Ai::openai_for_platform(
        data_dir,
        launch_secret_store(keychain::OPENAI_KEY, _fixture),
    )
}

fn launch_openrouter(data_dir: &std::path::Path, _fixture: bool) -> ai::OpenRouter {
    #[cfg(debug_assertions)]
    if _fixture {
        return smoke::fixture_openrouter(data_dir);
    }
    ai::Ai::openrouter_for_platform(
        data_dir,
        launch_secret_store(keychain::OPENROUTER_KEY, _fixture),
    )
}

fn launch_claude(data_dir: &std::path::Path, _fixture: bool) -> ai::Ai {
    #[cfg(debug_assertions)]
    if _fixture {
        return smoke::fixture_claude(data_dir);
    }
    ai::Ai::for_platform(
        data_dir,
        launch_secret_store(keychain::CLAUDE_KEY, _fixture),
    )
}

/// Manages the application state and launches the journal on a background thread.
///
/// The launch thread takes the state's lock before `setup` returns and opens the journal, so
/// every command waits for the journal instead of seeing it half-open. Only then is a remembered
/// passphrase read from Keychain, without holding the journal: a Keychain prompt never keeps
/// the journal from opening or writing from continuing. Publishing a pre-migration backup can
/// also take a while, so the launch never runs on the main thread.
///
/// Release activation normally hands a second launch to the open copy before setup. If that
/// handover fails, startup still requires the synchronous exclusive data-folder lock.
fn setup(app: &mut App) -> Result<(), Box<dyn Error>> {
    let platform_dir = app.path().app_data_dir().ok();
    let Some(data_dir) =
        paths::resolve_data_dir(std::env::var_os(paths::DATA_DIR_OVERRIDE), || platform_dir)
    else {
        diagnostics::record("resolve data folder", "storage");
        return Err("The application data folder could not be determined.".into());
    };
    #[cfg(debug_assertions)]
    let fixture = smoke::fixture_enabled(&data_dir)?;
    #[cfg(not(debug_assertions))]
    let fixture = false;
    app.manage(launch_claude(&data_dir, fixture));
    app.manage(launch_openai(&data_dir, fixture));
    app.manage(launch_openrouter(&data_dir, fixture));
    app.manage(state::AppState::new(
        paths::DataPaths::new(data_dir),
        launch_secret_store(keychain::BACKUP_PASSPHRASE, fixture),
    ));
    let handle = app.handle().clone();
    let (locked, wait_until_locked) = mpsc::channel();
    thread::Builder::new()
        .name("journal-launch".into())
        .spawn(move || {
            let state = handle.state::<state::AppState>();
            let pending = state.open_at_launch(chrono::Utc::now(), || {
                let _ = locked.send(());
            });
            appearance::apply_stored(&handle, &state);
            state.finish_launch(pending, chrono::Utc::now());
            // A remembered passphrase may have upgraded an older journal, opening its preferences.
            appearance::apply_stored(&handle, &state);
        })?;
    let _ = wait_until_locked.recv();
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use serde_json::{Value, json};

    /// The renderer listens for events (the quit request and the window's close request) and
    /// destroys its window after flushing; it needs no other Tauri permission. Everything else
    /// goes through the app's own commands.
    #[test]
    fn the_window_may_only_listen_for_events_and_destroy_itself() {
        let capability: Value =
            serde_json::from_str(include_str!("../capabilities/main.json")).unwrap();
        assert_eq!(
            capability["permissions"],
            json!(["core:event:default", "core:window:allow-destroy"])
        );
        assert_eq!(capability["windows"], json!(["main"]));
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["app"]["security"]["capabilities"], json!(["main"]));
    }
    /// terminal-journal — Development isolation: every program resolves the installed app's data
    /// folder from the identifier that `journal-host` shares with this app.
    #[test]
    fn the_shared_identifier_names_the_data_folder_tauri_resolves() {
        use journal_host::paths::{APP_IDENTIFIER, platform_data_dir};
        use tauri::{
            Manager,
            test::{mock_builder, mock_context, noop_assets},
        };
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["identifier"], json!(APP_IDENTIFIER));
        let mut context = mock_context(noop_assets());
        context.config_mut().identifier = APP_IDENTIFIER.into();
        let app = mock_builder().build(context).unwrap();
        assert_eq!(app.path().app_data_dir().ok(), platform_data_dir());
    }
}
