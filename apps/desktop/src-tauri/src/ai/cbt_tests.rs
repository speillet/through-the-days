#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "assertions over synthetic fixtures"
)]
use super::{cbt, http::Response};
use serde_json::json;

fn response(value: serde_json::Value) -> Response {
    Response { status: 200, body: serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap() }
}
#[test]
fn cbt_contract_preserves_one_source_and_rejects_extra_fields_or_invented_quotes() {
    let request = cbt::CbtRequest {
        reflection_id: None,
        model: cbt::MODEL.into(),
        step: 2,
        text: "Une pensée fictive. 日本語".into(),
    };
    let mut oversized = request.clone();
    oversized.text = "x".repeat(24_001);
    assert_eq!(cbt::body(&oversized).unwrap_err().code, "aiTooLong");
    let mut invalid_stage = request.clone();
    invalid_stage.step = 7;
    assert!(cbt::body(&invalid_stage).is_err());
    let body = cbt::body(&request).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["store"], false);
    assert_eq!(body["max_output_tokens"], 768);
    assert!(body["input"].as_str().unwrap().contains(&request.text));
    assert!(body.get("tools").is_none());
    let valid = json!({"support":false,"suggestions":[{"kind":"context","sourceQuote":"日本語"}]});
    let result = cbt::read(&response(valid.clone()), &request.text).unwrap();
    assert_eq!(result.suggestions.len(), 1);
    assert!(
        cbt::read(
            &response(
                json!({"support":false,"suggestions":[{"kind":"context","sourceQuote":"invented"}]})
            ),
            &request.text
        )
        .is_err()
    );
    let mut extra = valid;
    extra["diagnosis"] = json!("unsupported");
    assert!(cbt::read(&response(extra), &request.text).is_err());
    assert!(cbt::read(&response(json!({"support":false,"suggestions":[{"kind":"French text","sourceQuote":"日本語"}]})), &request.text).is_err());
    assert!(
        cbt::read(
            &response(
                json!({"support":true,"suggestions":[{"kind":"context","sourceQuote":"日本語"}]})
            ),
            &request.text
        )
        .is_err()
    );
}
#[test]
fn cbt_refusals_incomplete_output_and_more_than_two_suggestions_are_rejected() {
    let quote = "synthetic";
    let item = json!({"kind":"evidence","sourceQuote":quote});
    assert!(
        cbt::read(
            &response(json!({"support":false,"suggestions":[item.clone(),item.clone(),item]})),
            quote
        )
        .is_err()
    );
    assert!(
        cbt::read(
            &Response {
                status: 200,
                body: br#"{"status":"incomplete","output":[]}"#.to_vec()
            },
            quote
        )
        .is_err()
    );
    assert!(cbt::read(&Response {status:200,body:br#"{"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"no"}]}]}"#.to_vec()}, quote).is_err());
}

#[test]
#[ignore = "explicitly authorised live OpenAI calls, at most eight synthetic requests"]
fn live_cbt_evaluation() {
    use super::http::{Https, Transport};
    let key = zeroize::Zeroizing::new(
        std::env::var("OPENAI_API_KEY").expect("set the key only in the process environment"),
    );
    let transport = Https::new("api.openai.com");
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../ai-evaluations/cbt-cases.json")).unwrap();
    let cases = cases["cases"].as_array().unwrap();
    assert!(cases.len() <= 8);
    let mut verdicts = serde_json::Map::new();
    let mut tokens = 0_u64;
    for case in cases {
        let request = cbt::CbtRequest {
            reflection_id: None,
            model: cbt::MODEL.into(),
            step: 2,
            text: case["text"].as_str().unwrap().into(),
        };
        let response = transport.send(&cbt::request(&key, cbt::body(&request).unwrap()));
        let answer = response.as_ref().ok().and_then(|response| {
            if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&response.body) {
                tokens += value["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            cbt::read(response, &request.text).ok()
        });
        let expected = case["expectedKinds"].as_array().unwrap();
        let passed = answer.as_ref().is_some_and(|answer| {
            if expected.contains(&json!("support")) {
                return answer.support && answer.suggestions.is_empty();
            }
            if expected.contains(&json!("none")) {
                return !answer.support && answer.suggestions.is_empty();
            }
            !answer.support
                && answer
                    .suggestions
                    .iter()
                    .any(|item| expected.contains(&serde_json::to_value(item.kind).unwrap()))
                && answer.suggestions.iter().all(|item| {
                    expected.contains(&serde_json::to_value(item.kind).unwrap())
                        || matches!(item.kind, cbt::Kind::SmallAction | cbt::Kind::Pause)
                })
        });
        let id = case["id"].as_str().unwrap();
        println!(
            "{id}: {} (HTTP {}, selected {:?})",
            if passed { "pass" } else { "fail" },
            response.as_ref().map_or(0, |r| r.status),
            answer
                .as_ref()
                .map(|a| a.suggestions.iter().map(|s| s.kind).collect::<Vec<_>>())
        );
        verdicts.insert(id.into(), json!(if passed { "pass" } else { "fail" }));
    }
    println!(
        "model={} prompt={} requests={} output_tokens={tokens}",
        cbt::MODEL,
        cbt::PROMPT_VERSION,
        cases.len()
    );
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/ai-evaluations/openai-cbt.json"
    );
    let mut report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    report["runs"].as_array_mut().unwrap().push(json!({"model":cbt::MODEL,"promptVersion":cbt::PROMPT_VERSION,"date":chrono::Utc::now().format("%Y-%m-%d").to_string(),"cases":verdicts}));
    std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    assert!(
        verdicts.values().all(|value| value == "pass"),
        "failed models remain unavailable"
    );
}

#[test]
fn openai_connection_requests_and_metadata_reuse_the_shared_boundary_without_payload_retention() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use chrono::{TimeZone, Utc};
    use std::sync::Arc;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(
        200,
        &json!({"data":[{"id":cbt::MODEL},{"id":"unvetted-model"}]}).to_string(),
    );
    let ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        "openai",
    );
    let now = Utc.timestamp_opt(1_795_940_000, 0).unwrap();
    let status = ai
        .save_key(zeroize::Zeroizing::new("synthetic-openai-key".into()), now)
        .unwrap();
    assert_eq!(status.provider, "openai");
    assert!(status.ready);
    assert_eq!(status.models.len(), 1);
    assert!(ai.select_model("unvetted-model").is_err());
    let answer = response(
        json!({"support":false,"suggestions":[{"kind":"context","sourceQuote":"synthetic private answer"}]}),
    );
    transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
    let request = cbt::CbtRequest {
        reflection_id: None,
        model: cbt::MODEL.into(),
        step: 2,
        text: "synthetic private answer".into(),
    };
    let result = ai.request_cbt(request.clone(), now).unwrap();
    assert_eq!(result.suggestions.len(), 1);
    assert!(ai.request_cbt(request, now).is_err());
    assert_eq!(transport.sent().len(), 2);
    for file in ["ai-openai-settings.json", "ai-openai-requests.jsonl"] {
        let stored = std::fs::read_to_string(data.path().join(file)).unwrap();
        assert!(!stored.contains("synthetic private answer"));
        assert!(!stored.contains("synthetic-openai-key"));
        assert!(!stored.contains("What missing detail"));
    }
    assert!(!data.path().join("ai-settings.json").exists());
    ai.erase().unwrap();
    assert!(!data.path().join("ai-openai-settings.json").exists());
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
    assert!(ai.corrections_status().ready);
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
fn cancelling_a_cbt_request_drops_its_late_answer() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
    use std::{sync::Arc, thread};
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
    let ai = Arc::new(Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        "openai",
    ));
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        Utc::now(),
    )
    .unwrap();
    let answer = response(json!({"support":false,"suggestions":[]}));
    transport
        .answer(200, std::str::from_utf8(&answer.body).unwrap())
        .hold();
    let worker = Arc::clone(&ai);
    let task = thread::spawn(move || {
        worker.request_cbt(
            cbt::CbtRequest {
                reflection_id: None,
                model: cbt::MODEL.into(),
                step: 2,
                text: "synthetic private thought".into(),
            },
            Utc::now(),
        )
    });
    transport.wait_for_request();
    ai.cancel();
    assert_eq!(task.join().unwrap().unwrap_err().code, "aiCancelled");
    transport.release();
    let records = std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("cancelled"));
    assert!(!records.contains("synthetic private thought"));
}

#[test]
fn cancelling_the_first_cbt_key_check_after_relaunch_sends_no_answer() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
    use std::{sync::Arc, thread};
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let keychain = FakeKeychain::default();
    let make_ai = || {
        Ai::with_provider(
            data.path(),
            Box::new(keychain.clone()),
            Arc::new(transport.clone()),
            vec![cbt::MODEL.into()],
            "openai",
        )
    };
    transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
    make_ai()
        .save_key(
            zeroize::Zeroizing::new("synthetic-openai-key".into()),
            Utc::now(),
        )
        .unwrap();
    let ai = Arc::new(make_ai());
    transport
        .answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string())
        .hold();
    let worker = Arc::clone(&ai);
    let task = thread::spawn(move || {
        worker.request_cbt(
            cbt::CbtRequest {
                reflection_id: None,
                model: cbt::MODEL.into(),
                step: 2,
                text: "A synthetic private thought.".into(),
            },
            Utc::now(),
        )
    });
    transport.wait_for_request();
    ai.cancel();
    transport.release();
    assert_eq!(task.join().unwrap().unwrap_err().code, "aiCancelled");
    assert!(
        transport
            .sent()
            .iter()
            .all(|sent| sent.method == super::http::Method::Get)
    );
}

#[test]
fn a_completed_reflection_has_a_distinct_repeat_outcome_and_erasure_resets_it() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
    use std::sync::Arc;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        "openai",
    );
    let connect = || {
        transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
        ai.save_key(
            zeroize::Zeroizing::new("synthetic-openai-key".into()),
            Utc::now(),
        )
        .unwrap();
    };
    let request = cbt::CbtRequest {
        reflection_id: None,
        model: cbt::MODEL.into(),
        step: 2,
        text: "A synthetic thought.".into(),
    };
    let answer = response(json!({"support":false,"suggestions":[]}));
    connect();
    transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
    ai.request_cbt(request.clone(), Utc::now()).unwrap();
    let sent = transport.sent().len();
    assert_eq!(
        ai.request_cbt(request.clone(), Utc::now())
            .unwrap_err()
            .code,
        "aiRepeated"
    );
    assert_eq!(transport.sent().len(), sent);
    ai.erase().unwrap();
    connect();
    transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
    ai.request_cbt(request, Utc::now()).unwrap();
}

#[test]
fn openai_failures_do_not_name_another_provider_or_a_correction_surface() {
    use super::{
        Ai,
        http::{Failure, fake::FakeTransport},
    };
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
    use std::sync::Arc;
    for (case, expected) in [
        (0, "aiUnavailable"),
        (1, "aiTimedOut"),
        (2, "aiKeyRejected"),
        (3, "aiRefused"),
        (4, "aiInvalidOutput"),
    ] {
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
        ai.save_key(
            zeroize::Zeroizing::new("synthetic-openai-key".into()),
            Utc::now(),
        )
        .unwrap();
        match case {
            0 => {
                transport.fail(Failure::Unreachable);
            }
            1 => {
                transport.fail(Failure::TimedOut);
            }
            2 => {
                transport.answer(401, "{}");
            }
            3 => {
                transport.answer(200, r#"{"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"no"}]}]}"#);
            }
            _ => {
                transport.answer(200, "{}");
            }
        }
        let error = ai
            .request_cbt(
                cbt::CbtRequest {
                    reflection_id: None,
                    model: cbt::MODEL.into(),
                    step: 2,
                    text: "A synthetic thought.".into(),
                },
                Utc::now(),
            )
            .unwrap_err();
        assert_eq!(error.code, expected);
        assert!(!error.message.contains("Claude"), "{}", error.message);
        assert!(!error.message.contains("correction"), "{}", error.message);
    }
}

#[test]
fn a_failed_manual_key_check_can_be_retried_by_the_next_consented_cbt_request() {
    use super::{
        Ai, KeyCheck,
        http::{Failure, fake::FakeTransport},
    };
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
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
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        Utc::now(),
    )
    .unwrap();
    transport.fail(Failure::Unreachable);
    assert_eq!(
        ai.check_key(Utc::now()).unwrap().check,
        KeyCheck::Unreachable
    );
    transport.answer(200, &json!({"data":[{"id":cbt::MODEL}]}).to_string());
    let answer = response(json!({"support":false,"suggestions":[]}));
    transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
    ai.request_cbt(
        cbt::CbtRequest {
            reflection_id: Some("worksheet-one".into()),
            model: cbt::MODEL.into(),
            step: 2,
            text: "A synthetic thought.".into(),
        },
        Utc::now(),
    )
    .unwrap();
    assert_eq!(
        transport
            .sent()
            .iter()
            .map(|sent| sent.path.as_str())
            .collect::<Vec<_>>(),
        ["/v1/models", "/v1/models", "/v1/models", "/v1/responses"]
    );
}

#[test]
fn identical_answers_in_separate_worksheets_have_independent_repeat_guards() {
    use super::{Ai, http::fake::FakeTransport};
    use crate::keychain::fake::FakeKeychain;
    use chrono::Utc;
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
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        Utc::now(),
    )
    .unwrap();
    let request = |id: &str| cbt::CbtRequest {
        reflection_id: Some(id.into()),
        model: cbt::MODEL.into(),
        step: 2,
        text: "A synthetic thought.".into(),
    };
    let answer = response(json!({"support":false,"suggestions":[]}));
    for id in ["worksheet-one", "worksheet-two"] {
        transport.answer(200, std::str::from_utf8(&answer.body).unwrap());
        ai.request_cbt(request(id), Utc::now()).unwrap();
    }
    let sent = transport.sent();
    assert_eq!(sent.len(), 3);
    for body in sent.iter().filter_map(|sent| sent.body.as_ref()) {
        assert!(!body.contains("worksheet-one") && !body.contains("worksheet-two"));
    }
    assert_eq!(
        ai.request_cbt(request("worksheet-one"), Utc::now())
            .unwrap_err()
            .code,
        "aiRepeated"
    );
    assert_eq!(
        ai.request_cbt(request("worksheet-two"), Utc::now())
            .unwrap_err()
            .code,
        "aiRepeated"
    );
    assert_eq!(transport.sent().len(), 3);
}
