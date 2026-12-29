//! Flow tests of AI connection: the key in an in-memory Keychain, a scripted provider and a
//! temporary data folder. Nothing here reaches the network or the login Keychain, and every key
//! is synthetic.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a failed unwrap is a failed test"
)]

use super::{
    Ai, AiStatus, CorrectionRequest, CorrectionSurface, KeyCheck, OfferedModel,
    http::{
        Failure, Method, Request, Transport,
        fake::{FakeTransport, Sent},
    },
    records::{self, Outcome, RECORDS_KEPT, Record, Surface},
};
use crate::{keychain::fake::FakeKeychain, paths::DataPaths, state::AppState};
use chrono::{DateTime, TimeZone, Utc};
use journal_core::{Entry, Slot};
use serde_json::json;
use std::{fs, path::Path, sync::Arc, thread, time::Duration};
use tempfile::TempDir;
use zeroize::Zeroizing;

const KEY: &str = "synthetic-test-key-0001";
const OTHER_KEY: &str = "synthetic-test-key-0002";
const OPUS: &str = "claude-opus-5-5";
const SONNET: &str = "claude-sonnet-5-5";
const UNTESTED: &str = "claude-untested-synthetic";

struct Fixture {
    data: TempDir,
    keychain: FakeKeychain,
    transport: FakeTransport,
}

impl Fixture {
    fn new() -> Self {
        Self {
            data: tempfile::tempdir().unwrap(),
            keychain: FakeKeychain::default(),
            transport: FakeTransport::default(),
        }
    }

    /// The AI state of this data folder, with Opus and Sonnet tested.
    fn ai(&self) -> Ai {
        self.ai_testing(&[OPUS, SONNET])
    }

    fn ai_testing(&self, tested: &[&str]) -> Ai {
        Ai::new(
            self.data.path(),
            Box::new(self.keychain.clone()),
            Arc::new(self.transport.clone()),
            tested.iter().map(|model| (*model).to_owned()).collect(),
        )
    }

    /// Answers the next models listing with `models`, the last page.
    fn lists(&self, models: &[&str]) -> &Self {
        self.transport.answer(200, &page(models, None));
        self
    }

    fn keychain_item(&self) -> Option<String> {
        self.keychain.contents().item.clone()
    }

    fn settings_text(&self) -> String {
        fs::read_to_string(self.data.path().join("ai-settings.json")).unwrap_or_default()
    }

    fn records(&self) -> Vec<Record> {
        records::read(&self.data.path().join("ai-requests.jsonl")).unwrap()
    }
}

fn page(models: &[&str], next: Option<&str>) -> String {
    let data: Vec<_> = models
        .iter()
        .map(|id| json!({"type": "model", "id": id, "display_name": display_name(id), "max_input_tokens": 1_000_000}))
        .collect();
    json!({"data": data, "has_more": next.is_some(), "first_id": models.first(), "last_id": next})
        .to_string()
}

fn display_name(id: &str) -> &'static str {
    match id {
        OPUS => "Claude Opus 5.5",
        SONNET => "Claude Sonnet 5.5",
        _ => "Claude Synthetic",
    }
}

fn offered(ids: &[&str]) -> Vec<OfferedModel> {
    ids.iter()
        .map(|id| OfferedModel {
            id: (*id).to_owned(),
            name: display_name(id).to_owned(),
        })
        .collect()
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 22, 11, 0, 0).unwrap()
}

fn key(text: &str) -> Zeroizing<String> {
    Zeroizing::new(text.to_owned())
}

/// Every request went to the models listing and carried the key only in its header.
fn assert_only_key_checks(sent: &[Sent], key: &str) {
    assert!(!sent.is_empty());
    for request in sent {
        assert_eq!(request.method, Method::Get);
        assert!(request.path.starts_with("/v1/models?"), "{}", request.path);
        assert_eq!(request.key_header, "x-api-key");
        assert_eq!(request.key, key);
        assert_eq!(
            request.headers,
            vec![("anthropic-version".to_owned(), "2026-10-21".to_owned())]
        );
    }
}

#[test]
fn ai_is_off_until_a_key_is_saved() {
    let fixture = Fixture::new();
    let status = fixture.ai().status();
    assert_eq!(
        status,
        AiStatus {
            provider: "claude",
            key_saved: false,
            check: KeyCheck::NotChecked,
            models: Vec::new(),
            selected_model: None,
            model_unavailable: false,
            ready: false,
        }
    );
    assert!(fixture.transport.sent().is_empty());
}

#[test]
fn saving_a_key_keeps_it_in_keychain_checks_it_and_preselects_the_default_model() {
    let fixture = Fixture::new();
    fixture.lists(&[SONNET, OPUS, UNTESTED]);
    let ai = fixture.ai();
    let status = ai.save_key(key(&format!("  {KEY}\n")), now()).unwrap();
    assert_eq!(fixture.keychain_item().as_deref(), Some(KEY));
    assert_eq!(status.check, KeyCheck::Accepted);
    assert!(status.key_saved);
    // Only tested models available to the key are offered, in the provider's order.
    assert_eq!(status.models, offered(&[SONNET, OPUS]));
    assert_eq!(status.selected_model.as_deref(), Some(OPUS));
    assert!(status.ready);
    assert_only_key_checks(&fixture.transport.sent(), KEY);

    // Another tested model can be chosen instead; an untested one cannot.
    assert_eq!(
        ai.select_model(SONNET).unwrap().selected_model.as_deref(),
        Some(SONNET)
    );
    assert_eq!(ai.select_model(UNTESTED).unwrap_err().code, "aiModel");
    // The choice is kept for the next launch.
    assert_eq!(
        fixture.ai().status().selected_model.as_deref(),
        Some(SONNET)
    );
}

#[test]
fn no_model_is_offered_until_one_passed_the_evaluation() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS, SONNET]);
    let status = fixture.ai_testing(&[]).save_key(key(KEY), now()).unwrap();
    assert_eq!(status.check, KeyCheck::Accepted);
    assert!(status.models.is_empty());
    assert_eq!(status.selected_model, None);
    assert!(!status.ready);
}

#[test]
fn the_default_is_not_preselected_when_it_is_not_tested() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS, SONNET]);
    let status = fixture
        .ai_testing(&[SONNET])
        .save_key(key(KEY), now())
        .unwrap();
    assert_eq!(status.models, offered(&[SONNET]));
    assert_eq!(status.selected_model, None);
    assert!(!status.ready);
}

#[test]
fn every_page_of_the_model_listing_is_read() {
    let fixture = Fixture::new();
    fixture
        .transport
        .answer(200, &page(&[UNTESTED], Some(UNTESTED)))
        .answer(200, &page(&[OPUS], None));
    let status = fixture.ai().save_key(key(KEY), now()).unwrap();
    assert_eq!(status.models, offered(&[OPUS]));
    let sent = fixture.transport.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[1].path,
        format!("/v1/models?limit=1000&after_id={UNTESTED}")
    );
}

#[test]
fn a_rejected_key_stays_saved_without_enabling_ai() {
    let fixture = Fixture::new();
    fixture.transport.answer(
        401,
        r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
    );
    let status = fixture.ai().save_key(key(KEY), now()).unwrap();
    assert_eq!(status.check, KeyCheck::Rejected);
    assert!(status.key_saved);
    assert!(status.models.is_empty());
    assert!(!status.ready);
    assert_only_key_checks(&fixture.transport.sent(), KEY);
    // Still rejected at the next launch.
    assert_eq!(fixture.ai().status().check, KeyCheck::Rejected);
}

#[test]
fn an_unreachable_provider_leaves_the_key_to_be_checked_again() {
    let fixture = Fixture::new();
    fixture.transport.fail(Failure::Unreachable);
    let ai = fixture.ai();
    let status = ai.save_key(key(KEY), now()).unwrap();
    assert_eq!(status.check, KeyCheck::Unreachable);
    assert!(status.key_saved);
    assert!(!status.ready);
    assert_eq!(fixture.keychain_item().as_deref(), Some(KEY));

    fixture.transport.fail(Failure::TimedOut);
    assert_eq!(ai.check_key(now()).unwrap().check, KeyCheck::Unreachable);
    fixture.transport.answer(503, "{}");
    assert_eq!(ai.check_key(now()).unwrap().check, KeyCheck::Unreachable);

    fixture.lists(&[OPUS]);
    let status = ai.check_key(now()).unwrap();
    assert_eq!(status.check, KeyCheck::Accepted);
    assert!(status.ready);
}

#[test]
fn a_later_launch_reads_the_key_from_keychain_to_check_it() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS]);
    fixture.ai().save_key(key(KEY), now()).unwrap();

    let relaunched = fixture.ai();
    // The models of the last check are offered without a request.
    assert!(relaunched.status().ready);
    fixture.lists(&[OPUS]);
    relaunched.check_key(now()).unwrap();
    assert_only_key_checks(&fixture.transport.sent(), KEY);
}

#[test]
fn a_chosen_model_that_is_no_longer_available_must_be_chosen_again() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS, SONNET]);
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    fixture.lists(&[SONNET]);
    let status = ai.check_key(now()).unwrap();
    assert_eq!(status.selected_model.as_deref(), Some(OPUS));
    assert!(status.model_unavailable);
    assert!(!status.ready);
    assert_eq!(status.models, offered(&[SONNET]));
    let status = ai.select_model(SONNET).unwrap();
    assert!(!status.model_unavailable);
    assert!(status.ready);
}

#[test]
fn a_model_that_loses_its_evaluation_must_be_chosen_again() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS, SONNET]);
    fixture.ai().save_key(key(KEY), now()).unwrap();
    // A later version of the app no longer lists Opus as tested.
    let status = fixture.ai_testing(&[SONNET]).status();
    assert!(status.model_unavailable);
    assert!(!status.ready);
}

#[test]
fn replacing_a_key_stores_and_checks_the_new_one() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS]);
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    fixture.lists(&[OPUS]);
    ai.save_key(key(OTHER_KEY), now()).unwrap();
    assert_eq!(fixture.keychain_item().as_deref(), Some(OTHER_KEY));
    assert_eq!(fixture.transport.sent()[1].key, OTHER_KEY);
}

#[test]
fn removing_the_key_deletes_it_and_turns_ai_off_without_touching_the_journal() {
    let fixture = Fixture::new();
    let journal = AppState::new(
        DataPaths::new(fixture.data.path().to_owned()),
        Box::new(FakeKeychain::default()),
    );
    journal.launch(now());
    journal
        .lock()
        .save_entry(synthetic_entry("A calm synthetic morning."))
        .unwrap();
    let before = fs::read(fixture.data.path().join("journal.sqlite")).unwrap();

    fixture.lists(&[OPUS]);
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    let status = ai.remove_key().unwrap();
    assert_eq!(fixture.keychain_item(), None);
    assert!(!status.key_saved);
    assert!(!status.ready);
    assert!(status.models.is_empty());
    assert!(!fixture.ai().status().key_saved);
    assert_eq!(
        fs::read(fixture.data.path().join("journal.sqlite")).unwrap(),
        before
    );
    assert_eq!(journal.lock().list_entries().unwrap().len(), 1);
}

#[test]
fn a_malformed_key_is_refused_before_keychain() {
    let fixture = Fixture::new();
    let ai = fixture.ai();
    for pasted in ["", "   ", "two words", "line\nbreak"] {
        assert_eq!(
            ai.save_key(key(pasted), now()).unwrap_err().code,
            "aiKeyFormat"
        );
    }
    assert_eq!(fixture.keychain_item(), None);
    assert!(fixture.transport.sent().is_empty());
}

#[test]
fn a_keychain_failure_saves_nothing_and_sends_nothing() {
    let fixture = Fixture::new();
    fixture.keychain.contents().failing = true;
    let ai = fixture.ai();
    assert_eq!(ai.save_key(key(KEY), now()).unwrap_err().code, "aiKeychain");
    assert!(!ai.status().key_saved);
    assert!(fixture.transport.sent().is_empty());
}

#[test]
fn a_key_removed_outside_the_app_turns_ai_off() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS]);
    fixture.ai().save_key(key(KEY), now()).unwrap();
    // Removed in Keychain Access before the next launch.
    fixture.keychain.contents().item = None;
    let relaunched = fixture.ai();
    assert_eq!(relaunched.check_key(now()).unwrap_err().code, "aiNoKey");
    assert!(!relaunched.status().key_saved);
    assert!(fixture.transport.sent().len() == 1);
}

#[test]
fn checking_without_a_key_sends_nothing() {
    let fixture = Fixture::new();
    assert_eq!(fixture.ai().check_key(now()).unwrap_err().code, "aiNoKey");
    assert!(fixture.transport.sent().is_empty());
}

#[test]
fn a_cancelled_check_applies_nothing() {
    let fixture = Fixture::new();
    fixture.transport.hold();
    fixture.lists(&[OPUS]);
    let ai = Arc::new(fixture.ai());
    let saving = {
        let ai = Arc::clone(&ai);
        thread::spawn(move || ai.save_key(key(KEY), now()))
    };
    fixture.transport.wait_for_request();
    ai.cancel();
    assert_eq!(saving.join().unwrap().unwrap_err().code, "aiCancelled");
    let status = ai.status();
    fixture.transport.release();
    assert_eq!(status.check, KeyCheck::NotChecked);
    assert!(status.models.is_empty());
    assert!(!status.ready);
    assert_eq!(
        fixture.records().last().unwrap().outcome,
        Outcome::Cancelled
    );
}

#[test]
fn a_check_overtaken_by_a_key_change_is_discarded() {
    let fixture = Fixture::new();
    fixture.transport.hold();
    fixture.lists(&[OPUS]);
    let ai = Arc::new(fixture.ai());
    let saving = {
        let ai = Arc::clone(&ai);
        thread::spawn(move || ai.save_key(key(KEY), now()))
    };
    fixture.transport.wait_for_request();
    // Removing the key cancels the check under way.
    ai.remove_key().unwrap();
    fixture.transport.release();
    assert_eq!(saving.join().unwrap().unwrap_err().code, "aiCancelled");
    let status = ai.status();
    assert!(!status.key_saved);
    assert_eq!(status.check, KeyCheck::NotChecked);
    assert_eq!(fixture.keychain_item(), None);
}

#[test]
fn a_slow_answer_after_the_timeout_is_never_applied() {
    /// Answers only after the request's own timeout and the boundary's grace have passed.
    struct Late;
    impl Transport for Late {
        fn send(&self, request: &Request) -> Result<super::http::Response, Failure> {
            thread::sleep(request.timeout + Duration::from_secs(3));
            Ok(super::http::Response {
                status: 200,
                body: page(&[OPUS], None).into_bytes(),
            })
        }
    }
    let requests = super::boundary::Requests::default();
    let mut request = super::claude::models_request(&key(KEY), None);
    request.timeout = Duration::from_millis(10);
    let started = std::time::Instant::now();
    let outcome = requests.run_with(requests.token(), Arc::new(Late), request);
    assert_eq!(outcome, super::boundary::Outcome::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[test]
fn request_records_hold_metadata_only() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS]);
    fixture.ai().save_key(key(KEY), now()).unwrap();
    let records = fixture.records();
    assert_eq!(
        records,
        vec![Record {
            id: None,
            surface: Surface::KeyCheck,
            provider: "claude".into(),
            model: None,
            prompt_version: None,
            schema_version: None,
            started_at: now().timestamp(),
            ended_at: records[0].ended_at,
            outcome: Outcome::Completed,
            corrections_offered: None,
            corrections_accepted: None,
        }]
    );
    let raw = fs::read_to_string(fixture.data.path().join("ai-requests.jsonl")).unwrap();
    assert!(!raw.contains(KEY));
}

#[test]
fn only_the_latest_request_records_are_kept() {
    let fixture = Fixture::new();
    let path = fixture.data.path().join("ai-requests.jsonl");
    for second in 0..(RECORDS_KEPT as i64 + 5) {
        records::append(
            &path,
            &Record {
                id: None,
                surface: Surface::KeyCheck,
                provider: "claude".into(),
                model: None,
                prompt_version: None,
                schema_version: None,
                started_at: second,
                ended_at: second,
                outcome: Outcome::Unreachable,
                corrections_offered: None,
                corrections_accepted: None,
            },
        )
        .unwrap();
    }
    let kept = records::read(&path).unwrap();
    assert_eq!(kept.len(), RECORDS_KEPT);
    assert_eq!(kept[0].started_at, 5);
}

#[test]
fn the_key_never_reaches_the_settings_records_journal_or_backups() {
    let fixture = Fixture::new();
    let backups = tempfile::tempdir().unwrap();
    let journal = AppState::new(
        DataPaths::new(fixture.data.path().to_owned()),
        Box::new(FakeKeychain::default()),
    );
    journal.launch(now());
    journal
        .lock()
        .save_entry(synthetic_entry("A synthetic evening walk."))
        .unwrap();

    fixture.lists(&[OPUS]);
    let ai = fixture.ai();
    let status = ai.save_key(key(KEY), now()).unwrap();
    // Nor does any status the renderer receives.
    assert!(!serde_json::to_string(&status).unwrap().contains(KEY));

    journal
        .choose_backup_folder(backups.path().to_owned(), now())
        .unwrap();
    journal
        .set_backup_passphrase(key("synthetic portable backup passphrase"), false, now())
        .unwrap();
    journal.backup_now(now).unwrap();

    assert!(fixture.settings_text().contains("\"keySaved\": true"));
    for folder in [fixture.data.path(), backups.path()] {
        assert_absent(folder, KEY);
    }
}

#[test]
fn erasing_removes_the_key_the_settings_and_the_records() {
    let fixture = Fixture::new();
    fixture.lists(&[OPUS]);
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    assert!(fixture.data.path().join("ai-settings.json").exists());
    assert!(fixture.data.path().join("ai-requests.jsonl").exists());
    ai.erase().unwrap();
    assert_eq!(fixture.keychain_item(), None);
    assert!(!fixture.data.path().join("ai-settings.json").exists());
    assert!(!fixture.data.path().join("ai-requests.jsonl").exists());
    assert!(!ai.status().key_saved);

    fixture.lists(&[OPUS]);
    ai.save_key(key(KEY), now()).unwrap();
    fixture.keychain.contents().failing = true;
    assert_eq!(ai.erase().unwrap_err().code, "aiKeychain");
    // The files are removed all the same.
    assert!(!fixture.data.path().join("ai-settings.json").exists());
}

#[test]
fn unreadable_settings_leave_ai_off() {
    let fixture = Fixture::new();
    fs::write(fixture.data.path().join("ai-settings.json"), "not json").unwrap();
    assert!(!fixture.ai().status().key_saved);
}

#[test]
fn the_real_transport_only_sends_api_paths() {
    let https = super::http::Https::new(super::http::CLAUDE_HOST);
    let mut request = super::claude::models_request(&key(KEY), None);
    request.path = "https://example.invalid/v1/models".into();
    // Refused before any connection is made.
    assert_eq!(https.send(&request), Err(Failure::Unreachable));
}

fn synthetic_entry(text: &str) -> serde_json::Value {
    let mut entry = Entry::draft("2026-11-22", Slot::Evening);
    entry.document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": text}]}]});
    serde_json::to_value(entry).unwrap()
}

/// No file below `folder` contains `secret`.
fn assert_absent(folder: &Path, secret: &str) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            assert_absent(&path, secret);
        } else {
            let bytes = fs::read(&path).unwrap();
            assert!(
                !bytes
                    .windows(secret.len())
                    .any(|window| window == secret.as_bytes()),
                "{} contains the key",
                path.display()
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Correction requests of Today's writing.

const ENTRY: [&str; 2] = ["I recieved teh parcel.", "A synthetic second paragraph."];

fn correction_request(model: &str) -> CorrectionRequest {
    CorrectionRequest {
        surface: CorrectionSurface::TodayWriting,
        model: model.to_owned(),
        segments: ENTRY.iter().map(|text| (*text).to_owned()).collect(),
    }
}

/// A recorded synthetic answer with `output` as its structured text.
fn answer(stop_reason: &str, output: &str) -> String {
    json!({
        "id": "msg_synthetic", "type": "message", "role": "assistant", "model": OPUS,
        "content": [{"type": "text", "text": output}],
        "stop_reason": stop_reason, "stop_details": null,
        "usage": {"input_tokens": 120, "output_tokens": 40}
    })
    .to_string()
}

const TWO_FIXES: &str = r#"{"corrections": [
    {"segment": 1, "start": 2, "original": "recieved", "replacement": "received"},
    {"segment": 1, "start": 11, "original": "teh", "replacement": "the"}
]}"#;

#[test]
fn weekly_corrections_preserve_exact_field_scope_and_surface_only_metadata() {
    let fixture = Fixture::new();
    let ai = connected(&fixture);
    let notes = "I recieved teh parcel.\n\nUne note 日本語 🌿";
    let request: CorrectionRequest = serde_json::from_value(json!({
        "surface": "weeklyNotes", "model": OPUS, "segments": [notes]
    }))
    .unwrap();
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    let result = ai.request_corrections(request, now()).unwrap();
    assert_eq!(result.corrections.len(), 2);
    let sent = posts(&fixture);
    assert_eq!(sent.len(), 1);
    let body: serde_json::Value = serde_json::from_str(sent[0].body.as_deref().unwrap()).unwrap();
    assert_eq!(
        body["messages"][0]["content"],
        format!("Journal text to correct:\n\n<segment number=\"1\">{notes}</segment>")
    );
    let record = fixture.records().pop().unwrap();
    assert_eq!(serde_json::to_value(record.surface).unwrap(), "weeklyNotes");
    assert_eq!(record.prompt_version.as_deref(), Some("corrections-1"));
    assert_eq!(record.corrections_offered, Some(2));
    ai.finish_corrections(&result.request_id, 1);
    assert_eq!(
        fixture.records().pop().unwrap().corrections_accepted,
        Some(1)
    );
    let raw = fs::read_to_string(fixture.data.path().join("ai-requests.jsonl")).unwrap();
    assert!(!raw.contains(notes) && !raw.contains("recieved") && !raw.contains(KEY));
}

#[test]
fn thought_record_corrections_send_one_answer_and_keep_only_surface_metadata() {
    let fixture = Fixture::new();
    let ai = connected(&fixture);
    // Deliberate multilingual fixture preserves the complete authored answer.
    let text = "I recieved teh parcel.\n\nUne pensée 日本語 🌿";
    let mut payload = json!({"surface":"cbtAnswer", "model":OPUS, "segments":[text]});
    payload["otherAnswers"] = json!(["Must never be sent implicitly."]);
    assert!(serde_json::from_value::<CorrectionRequest>(payload.clone()).is_err());
    payload.as_object_mut().unwrap().remove("otherAnswers");
    let request = serde_json::from_value::<CorrectionRequest>(payload).unwrap();
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    let result = ai.request_corrections(request, now()).unwrap();
    assert_eq!(result.corrections.len(), 2);
    let sent = posts(&fixture);
    assert_eq!(sent.len(), 1);
    let body: serde_json::Value = serde_json::from_str(sent[0].body.as_deref().unwrap()).unwrap();
    assert_eq!(
        body["messages"][0]["content"],
        format!("Journal text to correct:\n\n<segment number=\"1\">{text}</segment>")
    );
    let record = fixture.records().pop().unwrap();
    assert_eq!(serde_json::to_value(record.surface).unwrap(), "cbtAnswer");
    assert_eq!(record.prompt_version.as_deref(), Some("corrections-1"));
    ai.finish_corrections(&result.request_id, 2);
    assert_eq!(
        fixture.records().pop().unwrap().corrections_accepted,
        Some(2)
    );
    let raw = fs::read_to_string(fixture.data.path().join("ai-requests.jsonl")).unwrap();
    assert!(!raw.contains("recieved") && !raw.contains("received") && !raw.contains(KEY));
}

/// Connected and checked in this session, with Opus chosen.
fn connected(fixture: &Fixture) -> Ai {
    fixture.lists(&[OPUS, SONNET]);
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    ai
}

fn posts(fixture: &Fixture) -> Vec<Sent> {
    fixture
        .transport
        .sent()
        .into_iter()
        .filter(|sent| sent.method == Method::Post)
        .collect()
}

#[test]
fn a_consented_request_sends_only_that_field_and_returns_checked_corrections() {
    let fixture = Fixture::new();
    let ai = connected(&fixture);
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    let result = ai
        .request_corrections(correction_request(OPUS), now())
        .unwrap();
    assert_eq!(result.corrections.len(), 2);
    assert_eq!(result.corrections[0].replacement, "received");
    assert_eq!(
        (result.corrections[1].start, result.corrections[1].end),
        (11, 14)
    );

    let sent = posts(&fixture);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/v1/messages");
    assert_eq!(sent[0].key_header, "x-api-key");
    assert_eq!(sent[0].key, KEY);
    let body: serde_json::Value = serde_json::from_str(sent[0].body.as_deref().unwrap()).unwrap();
    assert_eq!(body["model"], OPUS);
    assert_eq!(
        body["messages"][0]["content"],
        "Journal text to correct:\n\n<segment number=\"1\">I recieved teh parcel.</segment>\n<segment number=\"2\">A synthetic second paragraph.</segment>"
    );
    // The key travels only in its header.
    assert!(!sent[0].body.as_deref().unwrap().contains(KEY));

    let record = fixture.records().pop().unwrap();
    assert_eq!(record.id.as_deref(), Some(result.request_id.as_str()));
    assert_eq!(record.surface, Surface::TodayWriting);
    assert_eq!(record.model.as_deref(), Some(OPUS));
    assert_eq!(record.prompt_version.as_deref(), Some("corrections-1"));
    assert_eq!(record.outcome, Outcome::Completed);
    assert_eq!(record.corrections_offered, Some(2));
    assert_eq!(record.corrections_accepted, Some(0));
    ai.finish_corrections(&result.request_id, 1);
    assert_eq!(
        fixture.records().pop().unwrap().corrections_accepted,
        Some(1)
    );
    let raw = fs::read_to_string(fixture.data.path().join("ai-requests.jsonl")).unwrap();
    assert!(!raw.contains("recieved") && !raw.contains("received") && !raw.contains(KEY));
}

#[test]
fn nothing_is_sent_without_a_key_and_the_model_the_preview_named() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture
            .ai()
            .request_corrections(correction_request(OPUS), now())
            .unwrap_err()
            .code,
        "aiNoKey"
    );
    let ai = connected(&fixture);
    // The preview named another model than the one now chosen.
    assert_eq!(
        ai.request_corrections(correction_request(SONNET), now())
            .unwrap_err()
            .code,
        "aiNotReady"
    );
    // A model that was never offered.
    assert_eq!(
        ai.request_corrections(correction_request(UNTESTED), now())
            .unwrap_err()
            .code,
        "aiNotReady"
    );
    assert!(posts(&fixture).is_empty());
    // An empty field sends nothing either.
    let mut blank = correction_request(OPUS);
    blank.segments = vec!["  ".into(), String::new()];
    assert!(
        ai.request_corrections(blank, now())
            .unwrap()
            .corrections
            .is_empty()
    );
    assert!(posts(&fixture).is_empty());
}

#[test]
fn the_key_is_checked_again_before_the_first_request_of_a_session() {
    let fixture = Fixture::new();
    connected(&fixture);
    let relaunched = fixture.ai();
    fixture.lists(&[OPUS]);
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    relaunched
        .request_corrections(correction_request(OPUS), now())
        .unwrap();
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    relaunched
        .request_corrections(correction_request(OPUS), now())
        .unwrap();
    let paths: Vec<String> = fixture
        .transport
        .sent()
        .into_iter()
        .skip(1)
        .map(|sent| sent.path)
        .collect();
    assert_eq!(
        paths,
        ["/v1/models?limit=1000", "/v1/messages", "/v1/messages"]
    );
}

#[test]
fn a_failed_check_before_the_first_request_sends_nothing() {
    for (answer_status, code) in [(401, "aiKeyRejected"), (503, "aiUnavailable")] {
        let fixture = Fixture::new();
        connected(&fixture);
        let relaunched = fixture.ai();
        fixture.transport.answer(answer_status, "{}");
        assert_eq!(
            relaunched
                .request_corrections(correction_request(OPUS), now())
                .unwrap_err()
                .code,
            code
        );
        assert!(posts(&fixture).is_empty());
    }
}

#[test]
fn a_model_gone_at_the_check_before_the_first_request_sends_nothing() {
    let fixture = Fixture::new();
    connected(&fixture);
    let relaunched = fixture.ai();
    fixture.lists(&[SONNET]);
    assert_eq!(
        relaunched
            .request_corrections(correction_request(OPUS), now())
            .unwrap_err()
            .code,
        "aiModelUnavailable"
    );
    assert!(posts(&fixture).is_empty());
    assert!(relaunched.status().model_unavailable);
}

#[test]
fn a_field_longer_than_the_context_is_refused_before_sending() {
    let fixture = Fixture::new();
    fixture.transport.answer(
        200,
        &json!({"data": [{"id": OPUS, "display_name": "Claude Opus 5.5", "max_input_tokens": 200}],
            "has_more": false})
        .to_string(),
    );
    let ai = fixture.ai();
    ai.save_key(key(KEY), now()).unwrap();
    assert_eq!(
        ai.request_corrections(correction_request(OPUS), now())
            .unwrap_err()
            .code,
        "aiTooLong"
    );
    assert!(posts(&fixture).is_empty());
}

/// Scripts the provider's answer, then names the error and the recorded outcome it must give.
type FailureCase = (fn(&FakeTransport), &'static str, Outcome);

#[test]
fn failures_are_typed_and_recorded_without_content() {
    let cases: [FailureCase; 7] = [
        (
            |t| {
                t.answer(200, &answer("refusal", ""));
            },
            "aiRefused",
            Outcome::Refused,
        ),
        (
            |t| {
                t.answer(200, &answer("max_tokens", "{\"corr"));
            },
            "aiInvalidOutput",
            Outcome::InvalidOutput,
        ),
        (
            |t| {
                t.answer(
                    200,
                    &answer(
                        "end_turn",
                        r#"{"corrections": [{"segment": 1, "start": 0, "original": "I recieved teh parcel.", "replacement": "The parcel finally came."}]}"#,
                    ),
                );
            },
            "aiInvalidOutput",
            Outcome::InvalidOutput,
        ),
        (
            |t| {
                t.answer(400, "{}");
            },
            "aiRequestFailed",
            Outcome::RequestFailed,
        ),
        (
            |t| {
                t.answer(529, "{}");
            },
            "aiUnavailable",
            Outcome::Unreachable,
        ),
        (
            |t| {
                t.fail(Failure::TimedOut);
            },
            "aiTimedOut",
            Outcome::TimedOut,
        ),
        (
            |t| {
                t.fail(Failure::Unreachable);
            },
            "aiUnavailable",
            Outcome::Unreachable,
        ),
    ];
    for (script, code, outcome) in cases {
        let fixture = Fixture::new();
        let ai = connected(&fixture);
        script(&fixture.transport);
        assert_eq!(
            ai.request_corrections(correction_request(OPUS), now())
                .unwrap_err()
                .code,
            code
        );
        let record = fixture.records().pop().unwrap();
        assert_eq!(record.outcome, outcome, "{code}");
        assert_eq!(record.corrections_offered, None);
        // Still connected: a failed request is not a rejected key.
        assert!(ai.status().ready);
    }
}

#[test]
fn a_key_rejected_during_a_request_turns_ai_off() {
    let fixture = Fixture::new();
    let ai = connected(&fixture);
    fixture.transport.answer(401, "{}");
    assert_eq!(
        ai.request_corrections(correction_request(OPUS), now())
            .unwrap_err()
            .code,
        "aiKeyRejected"
    );
    let status = ai.status();
    assert_eq!(status.check, KeyCheck::Rejected);
    assert!(!status.ready);
}

#[test]
fn a_cancelled_correction_request_returns_nothing() {
    let fixture = Fixture::new();
    let ai = Arc::new(connected(&fixture));
    fixture.transport.hold();
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    let requesting = {
        let ai = Arc::clone(&ai);
        thread::spawn(move || ai.request_corrections(correction_request(OPUS), now()))
    };
    fixture.transport.wait_for_request();
    ai.cancel();
    let result = requesting.join().unwrap();
    fixture.transport.release();
    assert_eq!(result.unwrap_err().code, "aiCancelled");
    assert_eq!(fixture.records().pop().unwrap().outcome, Outcome::Cancelled);
}

#[test]
fn a_refusal_is_reported_and_never_retried_on_another_model() {
    let fixture = Fixture::new();
    let ai = connected(&fixture);
    fixture.transport.answer(200, &answer("refusal", ""));
    fixture
        .transport
        .answer(200, &answer("end_turn", TWO_FIXES));
    assert_eq!(
        ai.request_corrections(correction_request(OPUS), now())
            .unwrap_err()
            .code,
        "aiRefused"
    );
    let sent = posts(&fixture);
    assert_eq!(sent.len(), 1);
    assert!(
        !sent[0]
            .headers
            .iter()
            .any(|(name, _)| name == "anthropic-beta")
    );
    let body: serde_json::Value = serde_json::from_str(sent[0].body.as_deref().unwrap()).unwrap();
    assert!(body.get("fallbacks").is_none());
    assert_eq!(body["model"], OPUS);
    assert_eq!(fixture.records().pop().unwrap().outcome, Outcome::Refused);
}

#[test]
fn cancelling_the_first_correction_key_check_after_relaunch_sends_no_writing() {
    let fixture = Fixture::new();
    connected(&fixture);
    let ai = Arc::new(fixture.ai());
    fixture.lists(&[OPUS]).transport.hold();
    let worker = Arc::clone(&ai);
    let task = thread::spawn(move || worker.request_corrections(correction_request(OPUS), now()));
    fixture.transport.wait_for_request();
    ai.cancel();
    fixture.transport.release();
    assert_eq!(task.join().unwrap().unwrap_err().code, "aiCancelled");
    assert!(posts(&fixture).is_empty());
}

#[test]
fn a_cancel_between_key_check_and_send_stops_that_operation_but_not_a_future_one() {
    let requests = super::boundary::Requests::default();
    let transport = FakeTransport::default();
    let token = requests.token();
    transport.answer(200, &page(&[OPUS], None));
    assert!(matches!(
        requests.run_with(
            token,
            Arc::new(transport.clone()),
            super::claude::models_request(&key(KEY), None)
        ),
        super::boundary::Outcome::Answered(_)
    ));
    // The key check is finished and no transfer is registered at this instant.
    requests.cancel();
    let body = super::corrections::request_body(OPUS, &["I recieved it.".into()]);
    assert_eq!(
        requests.run_with(
            token,
            Arc::new(transport.clone()),
            super::corrections::request(&key(KEY), body)
        ),
        super::boundary::Outcome::Cancelled
    );
    assert_eq!(transport.sent().len(), 1);
    transport.answer(200, &page(&[OPUS], None));
    assert!(matches!(
        requests.run_with(
            requests.token(),
            Arc::new(transport.clone()),
            super::claude::models_request(&key(KEY), None)
        ),
        super::boundary::Outcome::Answered(_)
    ));
    assert_eq!(transport.sent().len(), 2);
}

#[test]
fn cancelling_while_keychain_is_waiting_stops_the_first_correction_before_any_network_call() {
    let fixture = Fixture::new();
    connected(&fixture);
    let ai = Arc::new(fixture.ai());
    fixture.keychain.show_read_prompt();
    let worker = Arc::clone(&ai);
    let task = thread::spawn(move || worker.request_corrections(correction_request(OPUS), now()));
    fixture.keychain.wait_for_prompt();
    let checks = fixture.transport.sent().len();
    ai.cancel();
    fixture.keychain.answer();
    assert_eq!(task.join().unwrap().unwrap_err().code, "aiCancelled");
    assert_eq!(fixture.transport.sent().len(), checks);
    assert!(posts(&fixture).is_empty());
}

/// A completed provider stage can be descheduled just before publishing its metadata. Erasure
/// must remain final when that old operation resumes, for both providers and initial checks.
fn pending_metadata_stays_erased(surface: &str) {
    let fixture = Fixture::new();
    let openai = matches!(surface, "cbt" | "openai-check");
    let model = if openai { super::cbt::MODEL } else { OPUS };
    let listing = if openai {
        json!({"data":[{"id":model}]}).to_string()
    } else {
        page(&[model], None)
    };
    fixture.transport.answer(200, &listing);
    let ai = Arc::new(Ai::with_provider(
        fixture.data.path(),
        Box::new(fixture.keychain.clone()),
        Arc::new(fixture.transport.clone()),
        vec![model.into()],
        if openai {
            super::Provider::OpenAi
        } else {
            super::Provider::Claude
        },
    ));
    ai.save_key(key(KEY), now()).unwrap();
    match surface {
        "check" | "openai-check" => {
            fixture.transport.answer(200, &listing);
        }
        "cbt" => {
            fixture.transport.answer(200, &json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":"{\"support\":false,\"suggestions\":[]}"}]}]}).to_string());
        }
        _ => {
            fixture
                .transport
                .answer(200, &answer("end_turn", "{\"corrections\":[]}"));
        }
    }
    let surface = surface.to_owned();
    let (arrived, awaiting_record) = std::sync::mpsc::channel();
    let (resume, interrupted) = std::sync::mpsc::channel();
    let worker = thread::spawn({
        let ai = Arc::clone(&ai);
        move || {
            crate::paths::interruption::observe(
                move || {
                    arrived.send(()).unwrap();
                    interrupted.recv().unwrap();
                },
                || match surface.as_str() {
                    "check" | "openai-check" => ai.check_key(now()).map(|_| ()),
                    "cbt" => ai
                        .request_cbt(
                            super::CbtRequest {
                                reflection_id: None,
                                model: super::cbt::MODEL.into(),
                                step: 2,
                                text: "Synthetic thought for a removed request record.".into(),
                            },
                            now(),
                        )
                        .map(|_| ()),
                    _ => ai
                        .request_corrections(correction_request(OPUS), now())
                        .map(|_| ()),
                },
            )
        }
    });
    awaiting_record
        .recv_timeout(Duration::from_secs(5))
        .unwrap();
    ai.erase().unwrap();
    resume.send(()).unwrap();
    assert_eq!(worker.join().unwrap().unwrap_err().code, "aiCancelled");
    assert!(
        !fixture
            .data
            .path()
            .join(if openai {
                "ai-openai-requests.jsonl"
            } else {
                "ai-requests.jsonl"
            })
            .exists()
    );
    assert!(
        !fixture
            .data
            .path()
            .join(if openai {
                "ai-openai-settings.json"
            } else {
                "ai-settings.json"
            })
            .exists()
    );
    assert_eq!(fixture.keychain_item(), None);
}

#[test]
fn correction_metadata_cannot_be_recreated_after_erasure() {
    pending_metadata_stays_erased("correction");
}

#[test]
fn openai_cbt_metadata_cannot_be_recreated_after_erasure() {
    pending_metadata_stays_erased("cbt");
}

#[test]
fn key_check_metadata_cannot_be_recreated_after_erasure() {
    pending_metadata_stays_erased("check");
}

#[test]
fn openai_key_check_metadata_cannot_be_recreated_after_erasure() {
    pending_metadata_stays_erased("openai-check");
}
