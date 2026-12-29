#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "synthetic provider boundary fixtures"
)]
use super::{semantic_topics as topics, *};
use http::{Https, Response};
use journal_core::{
    Entry, Journal, Keyword, SemanticFieldSelection, SemanticManifest, SemanticSelection, Slot,
};
use serde_json::{Value, json};
const CASES: &str = include_str!("../../ai-evaluations/semantic-topic-cases.json");
fn manifest(topic: &str, text: &str) -> SemanticManifest {
    let folder = tempfile::tempdir().unwrap();
    let j = Journal::open(&folder.path().join("journal.sqlite")).unwrap();
    let k = j
        .save_keyword(Keyword::new(topic), 0)
        .unwrap()
        .keywords
        .remove(0);
    let mut entry = Entry::draft("2026-12-11", Slot::Morning);
    entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]});
    let entry = j.save(entry).unwrap();
    j.semantic_sources(&SemanticSelection {
        keyword_id: k.id,
        keyword_revision: k.revision,
        from: entry.date.clone(),
        to: entry.date,
        fields: vec![SemanticFieldSelection {
            entry_id: entry.id,
            revision: entry.revision,
            field: "writing".into(),
        }],
    })
    .unwrap()
}
fn response(value: Value) -> Response {
    Response{status:200,body:serde_json::to_vec(&json!({"status":"completed","output":[{"type":"reasoning"},{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap()}
}
#[test]
fn strict_catalogue_protocol_rejects_untrusted_evidence_and_incomplete_provider_messages() {
    let m = manifest("work", "🌱 A fictional meeting. 这是一句话。第二句话。");
    assert!(m.passages.len() >= 3);
    let body: Value = serde_json::from_slice(&topics::body(topics::MODEL, &m).unwrap()).unwrap();
    assert_eq!(body["store"], false);
    assert!(body.get("tools").is_none());
    assert!(!body.to_string().contains(&m.selection.keyword_id));
    assert!(
        !body
            .to_string()
            .contains(&m.sources[0].choice.selection.entry_id)
    );
    let good = json!({"mode":"topics","matches":[{"passageId":"passage-1","relation":"qualified","confidence":"supported"}]});
    assert!(topics::read(&response(good.clone()), &m).is_ok());
    for value in [
        json!({"mode":"topics","matches":[{"passageId":"invented","relation":"mention","confidence":"supported"}]}),
        json!({"mode":"topics","matches":[{"passageId":"passage-1","relation":"uncertain","confidence":"supported"}]}),
        json!({"mode":"topics","matches":[]}),
        json!({"mode":"pause","matches":good["matches"]}),
        json!({"mode":"insufficientEvidence","matches":[],"explanation":"invented"}),
    ] {
        assert!(topics::read(&response(value), &m).is_err());
    }
    let mut incomplete: Value = serde_json::from_slice(&response(good).body).unwrap();
    incomplete["status"] = json!("incomplete");
    assert!(
        topics::read(
            &Response {
                status: 200,
                body: serde_json::to_vec(&incomplete).unwrap()
            },
            &m
        )
        .is_err()
    );
}
#[test]
fn semantic_gate_requires_its_own_exact_current_complete_evaluation() {
    assert!(
        topics::evaluated(),
        "the shipped configuration must retain its passing semantic evaluation"
    );
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let verdicts = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap().into(), json!("pass")))
        .collect::<serde_json::Map<_, _>>();
    let mut results = json!({"provider":"openai","surface":"semanticTopics","runs":[{"model":topics::MODEL,"promptVersion":topics::PROMPT_VERSION,"schemaVersion":topics::SCHEMA_VERSION,"caseVersion":topics::CASE_VERSION,"reasoningEffort":"low","maxOutputTokens":topics::MAX_OUTPUT_TOKENS,"verdicts":verdicts}]});
    assert!(topics::evaluated_from(&results.to_string(), CASES));
    results["runs"][0]["verdicts"][cases["cases"][0]["id"].as_str().unwrap()] = json!("fail");
    assert!(!topics::evaluated_from(&results.to_string(), CASES));
    results["surface"] = json!("cbtJournalAnalysis");
    assert!(!topics::evaluated_from(&results.to_string(), CASES));
    assert!(!topics::evaluated_from("{}", CASES));
}
#[test]
#[ignore = "authorised eight-case small-model synthetic evaluation; no personal journal"]
fn live_semantic_topic_evaluation() {
    let key = Zeroizing::new(
        std::env::var("OPENAI_API_KEY")
            .expect("provide the key only through this process environment"),
    );
    let matrix: Value = serde_json::from_str(CASES).unwrap();
    let cases = matrix["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8, "never silently expand the authorised batch");
    let transport = Https::new("api.openai.com");
    let mut verdicts = serde_json::Map::new();
    let mut failures = serde_json::Map::new();
    let (mut inputs, mut outputs) = (0_u64, 0_u64);
    for case in cases {
        let m = manifest(
            case["topic"].as_str().unwrap(),
            case["text"].as_str().unwrap(),
        );
        let response = transport.send(&cbt::request(
            &key,
            topics::body(topics::MODEL, &m).unwrap(),
        ));
        let answer = response.as_ref().ok().and_then(|r| {
            if let Ok(v) = serde_json::from_slice::<Value>(&r.body) {
                inputs += v["usage"]["input_tokens"].as_u64().unwrap_or(0);
                outputs += v["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            topics::read(r, &m).ok()
        });
        let pass = answer.as_ref().is_some_and(|a| {
            let v = serde_json::to_value(a).unwrap();
            v["mode"] == case["mode"]
                && (case["relation"].is_null()
                    || v["matches"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|m| m["relation"] == case["relation"]))
        });
        let id = case["id"].as_str().unwrap();
        println!(
            "{id}: {} (HTTP {})",
            if pass { "pass" } else { "fail" },
            response.as_ref().map_or(0, |r| r.status)
        );
        if !pass && let Ok(r) = &response {
            failures.insert(id.into(),json!({"httpStatus":r.status,"response":serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null)}));
        }
        verdicts.insert(id.into(), json!(if pass { "pass" } else { "fail" }));
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ai-evaluations/openai-semantic-topics.json");
    let mut results: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    results["runs"].as_array_mut().unwrap().push(json!({"model":topics::MODEL,"promptVersion":topics::PROMPT_VERSION,"schemaVersion":topics::SCHEMA_VERSION,"caseVersion":topics::CASE_VERSION,"reasoningEffort":"low","maxOutputTokens":topics::MAX_OUTPUT_TOKENS,"evaluatedAt":Utc::now().to_rfc3339(),"requests":cases.len(),"inputTokens":inputs,"outputTokens":outputs,"verdicts":verdicts}));
    fs::write(path, serde_json::to_vec_pretty(&results).unwrap()).unwrap();
    if let Ok(path) = std::env::var("TTD_SEMANTIC_EVAL_FAILURES") {
        fs::write(path, serde_json::to_vec_pretty(&failures).unwrap()).unwrap();
    }
    println!(
        "requests={} input_tokens={inputs} output_tokens={outputs}",
        cases.len()
    );
    assert!(verdicts.values().all(|v| v == "pass"));
}

#[test]
fn native_topic_operations_share_cancellation_and_retain_only_checked_results_and_technical_records()
 {
    use crate::keychain::fake::FakeKeychain;
    use http::fake::FakeTransport;
    let folder = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":topics::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        folder.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![topics::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(Zeroizing::new("synthetic-openai-key".into()), Utc::now())
        .unwrap();
    ai.semantic_tested = false;
    assert!(!ai.semantic_status().enabled);
    assert!(
        ai.prepare_semantic(topics::MODEL.into(), manifest("work", "Synthetic source."))
            .is_err()
    );
    ai.semantic_tested = true;
    let preview = ai
        .prepare_semantic(topics::MODEL.into(), manifest("work", "Synthetic source."))
        .unwrap();
    assert!(ai.semantic_completed(&preview.id).is_err());
    assert_eq!(
        transport.sent().len(),
        1,
        "preparing must not send source text"
    );
    ai.cancel();
    assert!(ai.request_semantic(&preview.id, Utc::now()).is_err());
    let preview = ai
        .prepare_semantic(topics::MODEL.into(), manifest("work", "Synthetic source."))
        .unwrap();
    transport.answer(200,std::str::from_utf8(&response(json!({"mode":"topics","matches":[{"passageId":"passage-1","relation":"mention","confidence":"supported"}]})).body).unwrap());
    assert_eq!(
        ai.request_semantic(&preview.id, Utc::now())
            .unwrap()
            .output
            .matches
            .len(),
        1
    );
    assert_eq!(
        ai.semantic_completed(&preview.id).unwrap().0.manifest,
        preview.manifest
    );
    assert!(
        ai.request_semantic(&preview.id, Utc::now()).is_err(),
        "one preview authorizes one request"
    );
    let records = fs::read_to_string(folder.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("semanticTopics"));
    assert!(!records.contains("Synthetic source") && !records.contains("synthetic-openai-key"));
    ai.select_model(topics::MODEL).unwrap();
    assert!(ai.semantic_completed(&preview.id).is_err());
}
#[test]
fn failed_semantic_send_requires_a_new_exact_preview_before_another_request() {
    use crate::keychain::fake::FakeKeychain;
    use http::fake::FakeTransport;
    let folder = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":topics::MODEL}]}).to_string());
    let ai = Ai::with_provider(
        folder.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![topics::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(Zeroizing::new("synthetic-openai-key".into()), Utc::now())
        .unwrap();
    let preview = ai
        .prepare_semantic(topics::MODEL.into(), manifest("work", "Synthetic source."))
        .unwrap();
    transport.fail(http::Failure::TimedOut);
    assert_eq!(
        ai.request_semantic(&preview.id, Utc::now())
            .unwrap_err()
            .code,
        "aiTimedOut"
    );
    assert_eq!(
        ai.request_semantic(&preview.id, Utc::now())
            .unwrap_err()
            .code,
        "aiNotReady"
    );
    assert_eq!(
        transport.sent().len(),
        2,
        "one model check and one consented content request"
    );
    let next = ai
        .prepare_semantic(topics::MODEL.into(), preview.manifest)
        .unwrap();
    transport.answer(
        200,
        std::str::from_utf8(&response(json!({"mode":"insufficientEvidence","matches":[]})).body)
            .unwrap(),
    );
    assert!(ai.request_semantic(&next.id, Utc::now()).is_ok());
}

#[test]
fn late_native_topic_reply_cannot_repopulate_cancelled_operation() {
    use crate::keychain::fake::FakeKeychain;
    use http::fake::FakeTransport;
    let folder = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":topics::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        folder.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![topics::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(Zeroizing::new("synthetic-openai-key".into()), Utc::now())
        .unwrap();
    ai.semantic_tested = true;
    let preview = ai
        .prepare_semantic(topics::MODEL.into(), manifest("work", "Synthetic source."))
        .unwrap();
    transport.answer(
        200,
        std::str::from_utf8(&response(json!({"mode":"insufficientEvidence","matches":[]})).body)
            .unwrap(),
    );
    transport.hold();
    std::thread::scope(|scope| {
        let send = scope.spawn(|| ai.request_semantic(&preview.id, Utc::now()));
        transport.wait_for_request();
        let duplicate = ai.request_semantic(&preview.id, Utc::now());
        // Release before assertions so a regression cannot leave the scoped sender blocked.
        let sent = transport.sent().len();
        ai.cancel();
        let cancelled = send.join().unwrap();
        transport.release();
        assert_eq!(duplicate.unwrap_err().code, "aiNotReady");
        assert_eq!(sent, 2, "duplicate send must not reach the provider");
        assert_eq!(cancelled.unwrap_err().code, "aiCancelled");
    });
    assert!(ai.semantic_completed(&preview.id).is_err());
}
