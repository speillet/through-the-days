//! Flow tests of AI connection: the key in an in-memory Keychain, a scripted provider and a
//! temporary data folder. Nothing here reaches the network or the login Keychain, and every key
//! is synthetic.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a failed unwrap is a failed test"
)]

use super::{
    Ai, AiStatus, KeyCheck, OfferedModel,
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
    let status = saving.join().unwrap().unwrap();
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
    let status = saving.join().unwrap().unwrap();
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
    let outcome = requests.run(Arc::new(Late), request);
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
            surface: Surface::KeyCheck,
            provider: "claude".into(),
            model: None,
            prompt_version: None,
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
                surface: Surface::KeyCheck,
                provider: "claude".into(),
                model: None,
                prompt_version: None,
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
    journal.lock().backup_now(now()).unwrap();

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
