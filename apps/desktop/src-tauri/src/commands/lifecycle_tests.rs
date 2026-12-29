//! Actual preservation workflows with an isolated Tauri runtime, journal and provider.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "synthetic flow assertions"
)]

use crate::services::PreservationService;
use crate::{
    ai::{
        Ai, CorrectionRequest, CorrectionSurface, OpenRouter, Provider, http::fake::FakeTransport,
    },
    keychain::fake::FakeKeychain,
    paths::DataPaths,
    state::{AppState, ERASE_CONFIRMATION, RestoreSource, StartupState},
};
use chrono::Utc;
use journal_core::{Entry, Slot};
use serde_json::{Value, json};
use std::{
    fs,
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};
use tauri::{
    App, Manager,
    test::{MockRuntime, mock_builder, mock_context, noop_assets},
};
use tempfile::TempDir;
use zeroize::Zeroizing;

const MODEL: &str = "claude-native-lifecycle-synthetic";
const ROUTER_MODEL: &str = "example/synthetic-model";
const PASSPHRASE: &str = "synthetic native lifecycle backup passphrase";

struct Fixture {
    data: TempDir,
    backups: TempDir,
    keychain: FakeKeychain,
    transport: FakeTransport,
    router_transport: FakeTransport,
    app: App<MockRuntime>,
}

impl Fixture {
    fn new() -> Self {
        let data = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let keychain = FakeKeychain::default();
        let state = AppState::new(
            DataPaths::new(data.path().into()),
            Box::new(keychain.clone()),
        );
        state.launch(Utc::now());
        let transport = FakeTransport::default();
        transport.answer(200, &json!({"data":[{"id":MODEL,"display_name":"Synthetic model","max_input_tokens":10000}],"has_more":false}).to_string());
        let ai = Ai::new(
            data.path(),
            Box::new(FakeKeychain::default()),
            Arc::new(transport.clone()),
            vec![MODEL.into()],
        );
        ai.save_key(
            Zeroizing::new("synthetic-native-provider-key".into()),
            Utc::now(),
        )
        .unwrap();
        ai.select_model(MODEL).unwrap();
        let router_transport = FakeTransport::default();
        router_transport.answer(
            200,
            &json!({"data":[{"canonical_slug":ROUTER_MODEL,
            "context_length":65536,"supported_parameters":["structured_outputs"]}]})
            .to_string(),
        );
        let router = Ai::with_provider(
            data.path(),
            Box::new(FakeKeychain::default()),
            Arc::new(router_transport.clone()),
            vec![ROUTER_MODEL.into()],
            Provider::OpenRouter,
        );
        router
            .save_key(Zeroizing::new("synthetic-router-key".into()), Utc::now())
            .unwrap();
        let app = mock_builder()
            .manage(state)
            .manage(ai)
            .manage(OpenRouter(router))
            .build(mock_context(noop_assets()))
            .unwrap();
        Self {
            data,
            backups,
            keychain,
            transport,
            router_transport,
            app,
        }
    }

    fn start_router_correction(&self) -> (mpsc::Receiver<&'static str>, thread::JoinHandle<()>) {
        self.router_transport.hold();
        let handle = self.app.handle().clone();
        let (sent, received) = mpsc::channel();
        let requesting = thread::spawn(move || {
            let error = handle
                .state::<OpenRouter>()
                .0
                .request_corrections(
                    CorrectionRequest {
                        surface: CorrectionSurface::WeeklyNotes,
                        model: ROUTER_MODEL.into(),
                        segments: vec!["Synthetic notes.".into()],
                    },
                    Utc::now(),
                )
                .unwrap_err();
            sent.send(error.code).unwrap();
        });
        self.router_transport.wait_for_request();
        (received, requesting)
    }

    fn start_correction(
        &self,
    ) -> (
        mpsc::Receiver<Result<crate::ai::CorrectionsResult, crate::error::CommandError>>,
        thread::JoinHandle<()>,
    ) {
        self.transport.answer(200, &json!({"content":[{"type":"text","text":"{\"corrections\":[]}"}],"stop_reason":"end_turn"}).to_string());
        self.transport.hold();
        let handle = self.app.handle().clone();
        let (sent, received) = mpsc::channel();
        let requesting = thread::spawn(move || {
            let result = handle.state::<Ai>().request_corrections(
                CorrectionRequest {
                    surface: CorrectionSurface::TodayWriting,
                    model: MODEL.into(),
                    segments: vec!["Synthetic writing for the abandoned correction.".into()],
                },
                Utc::now(),
            );
            sent.send(result).unwrap();
        });
        self.transport.wait_for_request();
        (received, requesting)
    }
}

#[test]
fn restore_cancels_claude_and_openrouter_before_waiting_to_replace_the_journal() {
    let fixture = Fixture::new();
    let state = fixture.app.state::<AppState>();
    state
        .choose_backup_folder(fixture.backups.path().into(), Utc::now())
        .unwrap();
    state
        .set_backup_passphrase(Zeroizing::new(PASSPHRASE.into()), false, Utc::now())
        .unwrap();
    let entry = state
        .lock()
        .save_entry(serde_json::to_value(Entry::draft("2026-12-04", Slot::Morning)).unwrap())
        .unwrap();
    state.backup_now(Utc::now).unwrap();
    let backup = state.list_backups().unwrap().remove(0);
    state
        .lock()
        .pick_restore_file(Some(fixture.backups.path().join(backup.name)));
    state
        .lock()
        .save_entry(serde_json::to_value(Entry::draft("2026-12-04", Slot::Evening)).unwrap())
        .unwrap();
    let (received, requesting) = fixture.start_correction();
    let (router_received, router_requesting) = fixture.start_router_correction();
    // Replacement must wait for the journal, but cancellation must already have happened.
    let held = state.lock();
    let handle = fixture.app.handle().clone();
    let restoring = thread::spawn(move || {
        PreservationService::restore(
            &handle,
            &handle.state::<AppState>(),
            RestoreSource::Picked,
            PASSPHRASE,
            false,
        )
    });
    let cancelled = received.recv_timeout(Duration::from_secs(5));
    let router_cancelled = router_received.recv_timeout(Duration::from_secs(5));
    drop(held);
    fixture.transport.release();
    fixture.router_transport.release();
    restoring.join().unwrap().unwrap();
    requesting.join().unwrap();
    router_requesting.join().unwrap();
    assert_eq!(router_cancelled.unwrap(), "aiCancelled");
    assert_eq!(
        cancelled
            .expect("restore waited to cancel Claude")
            .unwrap_err()
            .code,
        "aiCancelled"
    );
    assert!(fixture.app.state::<OpenRouter>().0.status().ready);
    assert_eq!(state.lock().list_entries().unwrap(), vec![entry]);
    let records = fs::read_to_string(fixture.data.path().join("ai-requests.jsonl")).unwrap();
    let last: Value = serde_json::from_str(records.lines().last().unwrap()).unwrap();
    assert_eq!(last["outcome"], "cancelled");
    assert!(last["correctionsOffered"].is_null());
}

#[test]
fn erase_cancels_claude_and_openrouter_before_keychain_or_journal_erasure() {
    let fixture = Fixture::new();
    let (received, requesting) = fixture.start_correction();
    let (router_received, router_requesting) = fixture.start_router_correction();
    fixture.keychain.show_prompt();
    let handle = fixture.app.handle().clone();
    let erasing = thread::spawn(move || {
        PreservationService::erase(&handle, &handle.state::<AppState>(), ERASE_CONFIRMATION)
    });
    fixture.keychain.wait_for_prompt();
    let cancelled = received.recv_timeout(Duration::from_secs(5));
    let router_cancelled = router_received.recv_timeout(Duration::from_secs(5));
    fixture.keychain.answer();
    fixture.transport.release();
    fixture.router_transport.release();
    assert_eq!(erasing.join().unwrap().unwrap().state, StartupState::Ready);
    requesting.join().unwrap();
    router_requesting.join().unwrap();
    assert_eq!(router_cancelled.unwrap(), "aiCancelled");
    assert_eq!(
        cancelled
            .expect("erasure waited to cancel Claude")
            .unwrap_err()
            .code,
        "aiCancelled"
    );
    assert!(
        fixture
            .app
            .state::<AppState>()
            .lock()
            .list_entries()
            .unwrap()
            .is_empty()
    );
    assert!(!fixture.data.path().join("ai-requests.jsonl").exists());
    assert!(!fixture.data.path().join("ai-settings.json").exists());
    assert!(!fixture.app.state::<OpenRouter>().0.status().key_saved);
    assert!(
        !fixture
            .data
            .path()
            .join("ai-openrouter-settings.json")
            .exists()
    );
    assert!(
        !fixture
            .data
            .path()
            .join("ai-openrouter-requests.jsonl")
            .exists()
    );
}
