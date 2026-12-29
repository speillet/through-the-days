#![allow(
    clippy::unwrap_used,
    reason = "assertions over synthetic provider fixtures"
)]

use super::{
    Ai, CorrectionRequest, CorrectionSurface, KeyCheck,
    http::{Method, fake::FakeTransport},
};
use crate::keychain::fake::FakeKeychain;
use chrono::Utc;
use serde_json::{Value, json};
use std::sync::Arc;
use zeroize::Zeroizing;

const MODEL: &str = "example/proofreader-20261201";
const KEY: &str = "synthetic-router-key";

fn catalogue() -> String {
    json!({"data":[
        {"id":"example/proofreader","canonical_slug": MODEL, "context_length": 100000,
            "supported_parameters":["structured_outputs","response_format"]},
        {"id":"example/unverified","canonical_slug":"example/unverified",
            "context_length": 100000,"supported_parameters":["structured_outputs"]},
        {"id":"example/no-schema","canonical_slug":"example/no-schema",
            "context_length":100000,"supported_parameters":["tools"]}
    ]})
    .to_string()
}

fn connect(path: &std::path::Path, keys: &FakeKeychain, transport: &FakeTransport) -> Ai {
    Ai::with_provider(
        path,
        Box::new(keys.clone()),
        Arc::new(transport.clone()),
        vec![MODEL.into(), "example/no-schema".into()],
        super::Provider::OpenRouter,
    )
}

fn request() -> CorrectionRequest {
    CorrectionRequest {
        surface: CorrectionSurface::WeeklyNotes,
        model: MODEL.into(),
        segments: vec!["I recieved it.".into()],
    }
}

#[test]
fn authenticated_catalogue_filters_untested_routes_and_keeps_settings_separate() {
    let dir = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let keys = FakeKeychain::default();
    let ai = connect(dir.path(), &keys, &transport);
    transport.answer(200, &catalogue());
    let status = ai.save_key(Zeroizing::new(KEY.into()), Utc::now()).unwrap();
    let sent = transport.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/api/v1/models/user");
    assert_eq!(sent[0].method, Method::Get);
    assert_eq!(sent[0].key_header, "Authorization");
    assert_eq!(sent[0].key, format!("Bearer {KEY}"));
    assert!(sent[0].body.is_none());
    assert_eq!(status.check, KeyCheck::Accepted);
    assert_eq!(status.provider, "openrouter");
    assert_eq!(status.models.len(), 1);
    assert_eq!(status.models[0].id, MODEL);
    assert!(status.ready);
    assert!(ai.select_model("example/unverified").is_err());
    assert!(dir.path().join("ai-openrouter-settings.json").exists());
    assert!(!dir.path().join("ai-settings.json").exists());
    let restarted = connect(dir.path(), &keys, &transport);
    assert_eq!(restarted.status(), status);
    transport.answer(200, r#"{"data":[]}"#);
    assert_eq!(
        restarted
            .request_corrections(request(), Utc::now())
            .unwrap_err()
            .code,
        "aiModelUnavailable"
    );
    assert!(restarted.status().model_unavailable);
    assert!(transport.sent().iter().all(|r| r.method == Method::Get));
}

fn answer() -> Value {
    let output = json!({"corrections":[{"segment":1,"start":2,"original":"recieved","replacement":"received"}]});
    json!({"model":MODEL, "provider":"Example", "choices":[{"finish_reason":"stop",
        "message":{"role":"assistant","content":output.to_string()}}]})
}

#[test]
fn one_field_uses_only_the_approved_route_and_keeps_metadata_until_erasure() {
    let dir = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let keys = FakeKeychain::default();
    let ai = connect(dir.path(), &keys, &transport);
    transport
        .answer(200, &catalogue())
        .answer(200, &answer().to_string());
    ai.save_key(Zeroizing::new(KEY.into()), Utc::now()).unwrap();
    let mut stale = request();
    stale.model = "openrouter/auto".into();
    assert_eq!(
        ai.request_corrections(stale, Utc::now()).unwrap_err().code,
        "aiNotReady"
    );
    let result = ai.request_corrections(request(), Utc::now()).unwrap();
    assert_eq!(result.corrections[0].replacement, "received");
    let sent = transport.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].method, Method::Post);
    assert_eq!(sent[1].path, "/api/v1/chat/completions");
    assert_eq!(sent[1].key, format!("Bearer {KEY}"));
    let body: Value = serde_json::from_str(sent[1].body.as_deref().unwrap()).unwrap();
    assert_eq!(body["model"], MODEL);
    assert!(body.get("models").is_none());
    assert_eq!(
        body["provider"],
        json!({
            "only":["example"], "allow_fallbacks":false, "require_parameters":true,
            "data_collection":"deny", "zdr":true
        })
    );
    assert_eq!(body["response_format"]["json_schema"]["strict"], true);
    assert_eq!(
        body["messages"],
        json!([
            {"role":"system","content":super::corrections::INSTRUCTIONS},
            {"role":"user","content":"Journal text to correct:\n\n<segment number=\"1\">I recieved it.</segment>"}
        ])
    );
    assert!(!body.to_string().contains(KEY));
    ai.finish_corrections(&result.request_id, 1);
    let records = std::fs::read_to_string(dir.path().join("ai-openrouter-requests.jsonl")).unwrap();
    let last: Value = serde_json::from_str(records.lines().last().unwrap()).unwrap();
    assert_eq!(last["provider"], "openrouter");
    assert_eq!(last["surface"], "weeklyNotes");
    assert_eq!(last["correctionsAccepted"], 1);
    let settings = std::fs::read_to_string(dir.path().join("ai-openrouter-settings.json")).unwrap();
    for private in [KEY, "recieved", "received", "example/unverified"] {
        assert!(!records.contains(private) && !settings.contains(private));
    }
    ai.erase().unwrap();
    assert!(!ai.status().key_saved);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn refusals_wrong_routes_and_incomplete_output_never_fall_back() {
    let dir = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let ai = connect(dir.path(), &FakeKeychain::default(), &transport);
    transport.answer(200, &catalogue());
    ai.save_key(Zeroizing::new(KEY.into()), Utc::now()).unwrap();
    let mut wrong_model = answer();
    wrong_model["model"] = json!("example/different");
    let mut wrong_provider = answer();
    wrong_provider["provider"] = json!("other");
    let mut tool = answer();
    tool["choices"][0]["message"]["tool_calls"] = json!([{}]);
    let mut truncated = answer();
    truncated["choices"][0]["finish_reason"] = json!("length");
    let mut interpretation = answer();
    interpretation["choices"][0]["message"]["content"] =
        json!(r#"{"corrections":[],"advice":"Try again."}"#);
    for (index, (status, body, code)) in [
        (
            200,
            json!({"choices":[{"finish_reason":"content_filter"}]}),
            "aiRefused",
        ),
        (
            200,
            json!({"choices":[{"message":{"refusal":"No"}}]}),
            "aiRefused",
        ),
        (
            403,
            json!({"error":{"metadata":{"error_type":"refusal"}}}),
            "aiRefused",
        ),
        (
            403,
            json!({"error":{"metadata":{"error_type":"content_policy_violation"}}}),
            "aiRefused",
        ),
        (200, wrong_model, "aiInvalidOutput"),
        (200, wrong_provider, "aiInvalidOutput"),
        (200, tool, "aiInvalidOutput"),
        (200, truncated, "aiInvalidOutput"),
        (200, interpretation, "aiInvalidOutput"),
        (429, json!({}), "aiUnavailable"),
        (401, json!({}), "aiKeyRejected"),
    ]
    .into_iter()
    .enumerate()
    {
        transport.answer(status, &body.to_string());
        assert_eq!(
            ai.request_corrections(request(), Utc::now())
                .unwrap_err()
                .code,
            code
        );
        assert_eq!(transport.sent().len(), index + 2);
    }
    assert_eq!(ai.status().check, KeyCheck::Rejected);
}

#[test]
fn removing_a_router_key_cancels_the_response_without_altering_another_provider() {
    let dir = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let keys = FakeKeychain::default();
    let ai = connect(dir.path(), &keys, &transport);
    let claude = Ai::new(
        dir.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![],
    );
    transport
        .answer(200, r#"{"data":[]}"#)
        .answer(200, &catalogue())
        .answer(200, &answer().to_string());
    claude
        .save_key(Zeroizing::new("other-key".into()), Utc::now())
        .unwrap();
    ai.save_key(Zeroizing::new(KEY.into()), Utc::now()).unwrap();
    transport.hold();
    std::thread::scope(|scope| {
        let pending = scope.spawn(|| ai.request_corrections(request(), Utc::now()));
        transport.wait_for_request();
        ai.remove_key().unwrap();
        transport.release();
        assert_eq!(pending.join().unwrap().unwrap_err().code, "aiCancelled");
    });
    assert!(claude.status().key_saved);
    assert!(!ai.status().ready);
}

#[test]
fn checking_a_key_never_admits_a_model_without_current_router_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let ai = Ai::with_provider(
        dir.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![],
        super::Provider::OpenRouter,
    );
    transport
        .answer(401, "{}")
        .answer(503, "{}")
        .answer(200, &catalogue());
    let saved = ai.save_key(Zeroizing::new(KEY.into()), Utc::now()).unwrap();
    assert_eq!(saved.check, KeyCheck::Rejected);
    assert_eq!(
        ai.check_key(Utc::now()).unwrap().check,
        KeyCheck::Unreachable
    );
    let status = ai.check_key(Utc::now()).unwrap();
    assert_eq!(status.check, KeyCheck::Accepted);
    assert!(!status.ready);
    assert!(status.models.is_empty());
    assert_eq!(
        ai.request_corrections(request(), Utc::now())
            .unwrap_err()
            .code,
        "aiModelUnavailable"
    );
    assert!(
        transport
            .sent()
            .iter()
            .all(|r| r.method == Method::Get && r.body.is_none())
    );
}

#[test]
fn router_transport_rejects_other_paths_and_methods_before_connecting() {
    use super::{
        http::{Failure, Https, Transport},
        openrouter,
    };
    let https = Https::new(openrouter::HOST);
    let mut request = openrouter::models_request(KEY);
    request.method = Method::Post;
    assert_eq!(https.send(&request), Err(Failure::Unreachable));
    request.path = "/v1/responses".into();
    assert_eq!(https.send(&request), Err(Failure::Unreachable));
    request.path = "/api/v1/chat/completions/other".into();
    assert_eq!(https.send(&request), Err(Failure::Unreachable));
}
