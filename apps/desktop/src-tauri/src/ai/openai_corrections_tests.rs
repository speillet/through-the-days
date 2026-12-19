#![allow(
    clippy::unwrap_used,
    reason = "assertions over synthetic provider fixtures"
)]
use super::{cbt, http::Response};
use serde_json::json;

fn response(value: serde_json::Value) -> Response {
    Response {
        status: 200,
        body: serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap(),
    }
}

#[test]
fn a_cbt_evaluation_cannot_authorise_an_openai_correction_request() {
    use super::{Ai, CorrectionRequest, CorrectionSurface, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use std::sync::Arc;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
    let ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        "openai",
    );
    let now = chrono::Utc::now();
    assert!(
        ai.save_key(zeroize::Zeroizing::new("synthetic-openai-key".into()), now)
            .unwrap()
            .ready
    );
    let result = ai.request_corrections(
        CorrectionRequest {
            surface: CorrectionSurface::TodayWriting,
            model: cbt::MODEL.into(),
            segments: vec!["I recieved a synthetic parcel.".into()],
        },
        now,
    );
    assert_eq!(result.unwrap_err().code, "aiModelUnavailable");
    assert_eq!(
        transport.sent().len(),
        1,
        "only the content-free key check is sent"
    );
}

#[test]
fn evaluated_openai_corrections_use_responses_and_keep_only_metadata() {
    use super::{Ai, CorrectionRequest, CorrectionSurface, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use std::sync::Arc;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        "openai",
    );
    // Inject independent synthetic correction evidence, never the committed evaluation.
    ai.correction_models = vec![cbt::MODEL.into()];
    let now = chrono::Utc::now();
    ai.save_key(zeroize::Zeroizing::new("synthetic-openai-key".into()), now)
        .unwrap();
    // Deliberate multilingual fixture with exact whitespace and a non-BMP character.
    let text = "🌿 I recieved teh parcel.\n\nUne pensée 日本語";
    let answer = response(json!({"corrections":[
        {"segment":1,"start":4,"original":"recieved","replacement":"received"},
        {"segment":1,"start":13,"original":"teh","replacement":"the"}
    ]}));
    transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
    let result = ai
        .request_corrections(
            CorrectionRequest {
                surface: CorrectionSurface::CbtAnswer,
                model: cbt::MODEL.into(),
                segments: vec![text.into()],
            },
            now,
        )
        .unwrap();
    assert_eq!(result.corrections.len(), 2);
    assert_eq!(result.corrections[0].start, 5);
    let sent = transport.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].path, "/v1/responses");
    let body: serde_json::Value = serde_json::from_str(sent[1].body.as_deref().unwrap()).unwrap();
    assert_eq!(body["store"], false);
    assert_eq!(body["text"]["format"]["strict"], true);
    assert!(body["input"].as_str().unwrap().contains(text));
    assert!(body.get("tools").is_none());
    assert!(body.get("messages").is_none());
    ai.finish_corrections(&result.request_id, 2);
    let records = std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("\"surface\":\"cbtAnswer\""));
    assert!(records.contains("\"provider\":\"openai\""));
    assert!(records.contains("\"correctionsAccepted\":2"));
    for private in [text, "recieved", "synthetic-openai-key"] {
        assert!(!records.contains(private));
    }
    assert!(!data.path().join("ai-requests.jsonl").exists());
}

#[test]
fn openai_correction_failures_are_reported_without_retry_or_fallback() {
    use super::{Ai, CorrectionRequest, CorrectionSurface, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use std::sync::Arc;
    let extra_comment =
        response(json!({"corrections":[],"comment":"An unrequested interpretation"}));
    let malformed = serde_json::from_slice(&extra_comment.body).unwrap();
    let cases = [
        (
            200,
            json!({"status":"incomplete","output":[]}),
            "aiInvalidOutput",
        ),
        (
            200,
            json!({"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"No"}]}]}),
            "aiRefused",
        ),
        (
            200,
            json!({"status":"completed","output":[{"type":"function_call","name":"change_journal"}]}),
            "aiInvalidOutput",
        ),
        (200, malformed, "aiInvalidOutput"),
        (429, json!({}), "aiUnavailable"),
        (401, json!({}), "aiKeyRejected"),
    ];
    for (http_status, body, expected) in cases {
        let data = tempfile::tempdir().unwrap();
        let transport = FakeTransport::default();
        transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
        let mut ai = Ai::with_provider(
            data.path(),
            Box::new(FakeKeychain::default()),
            Arc::new(transport.clone()),
            vec![cbt::MODEL.into()],
            "openai",
        );
        ai.correction_models = vec![cbt::MODEL.into()];
        let now = chrono::Utc::now();
        ai.save_key(zeroize::Zeroizing::new("synthetic-openai-key".into()), now)
            .unwrap();
        transport.answer(http_status, &body.to_string());
        let error = ai
            .request_corrections(
                CorrectionRequest {
                    surface: CorrectionSurface::WeeklyNotes,
                    model: cbt::MODEL.into(),
                    segments: vec!["I recieved a synthetic parcel.".into()],
                },
                now,
            )
            .unwrap_err();
        assert_eq!(error.code, expected, "HTTP {http_status}: {body}");
        let sent = transport.sent();
        assert_eq!(sent.len(), 2, "no retry or other provider");
        assert_eq!(sent[1].path, "/v1/responses");
        let records =
            std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
        assert!(!records.contains("recieved"));
        assert!(!records.contains("unrequested interpretation"));
    }
}
