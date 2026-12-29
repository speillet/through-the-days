#![allow(
    clippy::unwrap_used,
    reason = "assertions over synthetic provider fixtures"
)]
use super::{cbt, http::Response};
use serde_json::json;

#[test]
fn openai_only_offers_models_with_a_complete_current_correction_run() {
    use super::evaluations::{self, CORRECTION_CASES, case_ids};
    let verdicts: serde_json::Map<_, _> = case_ids(CORRECTION_CASES)
        .into_iter()
        .map(|id| (id, json!("pass")))
        .collect();
    assert_eq!(verdicts.len(), 11);
    let passed = json!({
        "model": "synthetic-1", "date": "2026-12-22",
        "configuration": {"promptVersion":"corrections-1","caseVersion":"correction-cases-1",
            "schemaVersion":"corrections-schema-1","reasoningEffort":"low","maxOutputTokens":4096},
        "cases": verdicts
    });
    let mut results = json!({"provider":"openai","surface":"writingCorrections","runs":[passed]});
    let tested = |value: &serde_json::Value| evaluations::openai_models(&value.to_string());
    assert_eq!(tested(&results), ["synthetic-1"]);
    for field in [
        "promptVersion",
        "caseVersion",
        "schemaVersion",
        "reasoningEffort",
        "maxOutputTokens",
    ] {
        let mut stale = results.clone();
        stale["runs"][0]["configuration"][field] = if field == "maxOutputTokens" {
            json!(8000)
        } else {
            json!("obsolete")
        };
        assert!(tested(&stale).is_empty());
    }
    for field in ["provider", "surface"] {
        let mut wrong = results.clone();
        wrong[field] = json!("other");
        assert!(tested(&wrong).is_empty());
    }
    results["runs"].as_array_mut().unwrap().push(passed);
    results["runs"][1]["cases"]["mixed-language"] = json!("fail");
    assert!(tested(&results).is_empty());
    results["runs"][1]["cases"]
        .as_object_mut()
        .unwrap()
        .remove("mixed-language");
    assert!(tested(&results).is_empty());
    assert!(evaluations::openai_models("invalid results").is_empty());
}

fn response(value: serde_json::Value) -> Response {
    Response {
        status: 200,
        body: serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap(),
    }
}

#[test]
fn correction_selection_survives_restart_without_changing_cbt_or_following_a_missing_model() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use std::sync::Arc;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let keys = FakeKeychain::default();
    let connect = || {
        let mut ai = Ai::with_provider(
            data.path(),
            Box::new(keys.clone()),
            Arc::new(transport.clone()),
            vec![cbt::MODEL.into()],
            super::Provider::OpenAi,
        );
        ai.correction_models = vec!["proofreader".into(), "other".into()];
        ai
    };
    let ai = connect();
    let now = chrono::Utc::now();
    transport.answer(
        200,
        &json!({"data":[{"id":cbt::MODEL},{"id":"proofreader"},{"id":"unreliable"}]}).to_string(),
    );
    let cbt_status = ai
        .save_key(zeroize::Zeroizing::new("synthetic-key".into()), now)
        .unwrap();
    let choices = ai.correction_status();
    assert!(!choices.ready);
    assert_eq!(choices.models.len(), 1);
    assert_eq!(choices.models[0].id, "proofreader");
    for id in [cbt::MODEL, "unreliable", "other"] {
        assert!(ai.select_correction_model(id).is_err());
    }
    assert!(ai.select_correction_model("proofreader").unwrap().ready);
    assert_eq!(ai.status(), cbt_status);
    drop(ai);
    let reopened = connect();
    assert_eq!(
        reopened.correction_status().selected_model.as_deref(),
        Some("proofreader")
    );
    transport.answer(
        200,
        &json!({"data":[{"id":cbt::MODEL},{"id":"other"}]}).to_string(),
    );
    assert_eq!(reopened.check_key(now).unwrap(), cbt_status);
    let missing = reopened.correction_status();
    assert!(missing.model_unavailable && !missing.ready);
    assert_eq!(missing.selected_model.as_deref(), Some("proofreader"));
    reopened.remove_key().unwrap();
    assert!(!reopened.correction_status().key_saved);
    assert_eq!(reopened.correction_status().selected_model, None);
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
        super::Provider::OpenAi,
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
fn changing_the_openai_correction_model_or_removing_the_key_cancels_the_consent() {
    use super::{Ai, CorrectionRequest, CorrectionSurface, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use std::sync::Arc;
    for remove in [false, true] {
        let data = tempfile::tempdir().unwrap();
        let transport = FakeTransport::default();
        transport.answer(
            200,
            &json!({"data":[{"id":cbt::MODEL},{"id":"synthetic-other"}]}).to_string(),
        );
        let mut ai = Ai::with_provider(
            data.path(),
            Box::new(FakeKeychain::default()),
            Arc::new(transport.clone()),
            vec![cbt::MODEL.into()],
            super::Provider::OpenAi,
        );
        ai.correction_models = vec![cbt::MODEL.into(), "synthetic-other".into()];
        let now = chrono::Utc::now();
        ai.save_key(zeroize::Zeroizing::new("synthetic-key".into()), now)
            .unwrap();
        let reply = response(json!({"corrections":[]}));
        transport.answer(200, std::str::from_utf8(&reply.body).unwrap());
        transport.hold();
        std::thread::scope(|scope| {
            let send = scope.spawn(|| {
                ai.request_corrections(
                    CorrectionRequest {
                        surface: CorrectionSurface::WeeklyNotes,
                        model: cbt::MODEL.into(),
                        segments: vec!["Synthetic pending note.".into()],
                    },
                    now,
                )
            });
            transport.wait_for_request();
            if remove {
                ai.remove_key().unwrap();
            } else {
                ai.select_correction_model("synthetic-other").unwrap();
            }
            transport.release();
            assert_eq!(send.join().unwrap().unwrap_err().code, "aiCancelled");
        });
        assert_eq!(transport.sent().len(), 2, "one check and one send");
        assert_eq!(ai.correction_status().ready, !remove);
        if !remove {
            assert_eq!(ai.status().selected_model.as_deref(), Some(cbt::MODEL));
        }
    }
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
        super::Provider::OpenAi,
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
            super::Provider::OpenAi,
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
