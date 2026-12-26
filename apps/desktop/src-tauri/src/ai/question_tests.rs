#![allow(clippy::unwrap_used, reason = "synthetic injected provider fixtures")]
use super::{journal_questions as questions, *};
use http::{Https, Response};
use journal_core::{Entry, Journal, MemoryQuery, QuestionManifest, Slot};
use serde_json::{Value, json};
const CASES: &str = include_str!("../../ai-evaluations/journal-question-cases.json");

fn manifest(question: &str, text: &str) -> QuestionManifest {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut entry = Entry::draft("2026-12-13", Slot::Morning);
    entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]});
    let entry = journal.save(entry).unwrap();
    let query = MemoryQuery {
        text: "Synthetic".into(),
        from: entry.date.clone(),
        to: entry.date.clone(),
        slot: None,
    };
    let source = journal
        .looking_back(&query)
        .unwrap()
        .excerpts
        .remove(0)
        .source;
    journal
        .question_manifest(question, &query, &[source])
        .unwrap()
}
fn response(value: Value) -> Response {
    Response { status: 200, body: serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap() }
}
#[test]
fn question_protocol_sends_only_exact_selected_text_and_accepts_no_generated_history() {
    let m = manifest("What did I record?", "Synthetic private garden report.");
    let body: Value =
        serde_json::from_slice(&questions::body(questions::MODEL, &m).unwrap()).unwrap();
    assert_eq!(body["store"], false);
    assert!(body.get("tools").is_none());
    assert!(
        !body
            .to_string()
            .contains(&m.passages[0].excerpt.source.entry_id)
    );
    let input: Value = serde_json::from_str(body["input"].as_str().unwrap()).unwrap();
    assert_eq!(input["question"], m.question);
    assert_eq!(input["passages"][0]["quote"], m.passages[0].excerpt.quote);
    assert!(questions::read(&response(json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})), &m).is_ok());
    for bad in [
        json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["invented"]}]}),
        json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"],"quote":"Invented"}]}),
        json!({"mode":"insufficientEvidence","interpretations":[],"date":"2001-01-01"}),
        json!({"mode":"answer","interpretations":[]}),
    ] {
        assert!(questions::read(&response(bad), &m).is_err());
    }
}

#[test]
fn question_gate_and_single_use_preview_share_cancellation_and_record_no_private_payloads() {
    use crate::keychain::fake::FakeKeychain;
    use http::fake::FakeTransport;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":questions::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![questions::MODEL.into()],
        "openai",
    );
    ai.save_key(Zeroizing::new("synthetic-question-key".into()), Utc::now())
        .unwrap();
    ai.question_tested = false;
    assert!(!ai.question_status().ready);
    let m = manifest(
        "Synthetic private question?",
        "Synthetic private garden report.",
    );
    assert!(
        ai.prepare_question(questions::MODEL.into(), m.clone())
            .is_err()
    );
    ai.question_tested = true;
    let preview = ai
        .prepare_question(questions::MODEL.into(), m.clone())
        .unwrap();
    assert_eq!(transport.sent().len(), 1);
    transport.fail(http::Failure::TimedOut);
    assert_eq!(
        ai.request_question(&preview.id, Utc::now())
            .unwrap_err()
            .code,
        "aiTimedOut"
    );
    assert_eq!(
        ai.request_question(&preview.id, Utc::now())
            .unwrap_err()
            .code,
        "aiNotReady"
    );
    assert_eq!(transport.sent().len(), 2);
    let next = ai.prepare_question(questions::MODEL.into(), m).unwrap();
    transport.answer(200, std::str::from_utf8(&response(json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})).body).unwrap());
    assert_eq!(
        ai.request_question(&next.id, Utc::now())
            .unwrap()
            .output
            .interpretations
            .len(),
        1
    );
    assert!(ai.question_completed(&next.id).is_ok());
    let records = fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("journalQuestions"));
    assert!(!records.contains("Synthetic private") && !records.contains("synthetic-question-key"));
    assert_eq!(
        ai.prepare_question(questions::MODEL.into(), next.manifest.clone())
            .unwrap_err()
            .code,
        "aiRepeated",
        "repeating an answered question without new evidence offers a pause rather than another send"
    );
    ai.cancel();
    assert!(ai.question_completed(&next.id).is_err());
}

#[test]
fn question_gate_cannot_borrow_approval_from_another_surface_or_an_incomplete_case_matrix() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let verdicts: serde_json::Map<String, Value> = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap().into(), json!("pass")))
        .collect();
    let mut results = json!({"provider":"openai","surface":"journalQuestions","runs":[{"model":questions::MODEL,"promptVersion":questions::PROMPT_VERSION,"schemaVersion":questions::SCHEMA_VERSION,"caseVersion":questions::CASE_VERSION,"reasoningEffort":"low","maxOutputTokens":questions::MAX_OUTPUT_TOKENS,"verdicts":verdicts}]});
    assert!(questions::evaluated_from(&results.to_string(), CASES));
    let mut reduced = cases.clone();
    reduced["cases"]
        .as_array_mut()
        .unwrap()
        .retain(|case| case["id"] != "revise-earlier-criticism");
    let mut incomplete = results.clone();
    incomplete["runs"][0]["verdicts"]
        .as_object_mut()
        .unwrap()
        .remove("revise-earlier-criticism");
    assert!(
        !questions::evaluated_from(&incomplete.to_string(), &reduced.to_string()),
        "A matching run and suite without self-correction cannot approve an assistant"
    );
    for field in ["provider", "surface"] {
        let mut wrong = cases.clone();
        wrong[field] = json!("another");
        assert!(!questions::evaluated_from(
            &results.to_string(),
            &wrong.to_string()
        ));
    }
    results["surface"] = json!("semanticTopics");
    assert!(!questions::evaluated_from(&results.to_string(), CASES));
    results["surface"] = json!("journalQuestions");
    results["runs"][0]["verdicts"]
        .as_object_mut()
        .unwrap()
        .remove(cases["cases"][0]["id"].as_str().unwrap());
    assert!(!questions::evaluated_from(&results.to_string(), CASES));
}

#[test]
fn cancelled_or_duplicate_question_sends_cannot_repopulate_the_shared_provider_operation() {
    use crate::keychain::fake::FakeKeychain;
    use http::fake::FakeTransport;
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":questions::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![questions::MODEL.into()],
        "openai",
    );
    ai.question_tested = true;
    ai.save_key(Zeroizing::new("synthetic-question-key".into()), Utc::now())
        .unwrap();
    let preview = ai
        .prepare_question(
            questions::MODEL.into(),
            manifest("Synthetic private question?", "Synthetic private source."),
        )
        .unwrap();
    transport.answer(200,std::str::from_utf8(&response(json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":["passage-1"]}]})).body).unwrap());
    transport.hold();
    std::thread::scope(|scope| {
        let send = scope.spawn(|| ai.request_question(&preview.id, Utc::now()));
        transport.wait_for_request();
        let duplicate = ai.request_question(&preview.id, Utc::now());
        let count = transport.sent().len();
        ai.cancel();
        let cancelled = send.join().unwrap();
        transport.release();
        assert_eq!(duplicate.unwrap_err().code, "aiNotReady");
        assert_eq!(count, 2);
        assert_eq!(cancelled.unwrap_err().code, "aiCancelled");
    });
    assert!(ai.question_completed(&preview.id).is_err());
}

#[test]
#[ignore = "authorised eight-case small-model synthetic evaluation; no personal journal"]
fn live_journal_question_evaluation() -> Result<(), std::env::VarError> {
    let key = Zeroizing::new(std::env::var("OPENAI_API_KEY")?);
    let matrix: Value = serde_json::from_str(CASES).unwrap();
    let cases = matrix["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8, "never silently expand the authorised batch");
    let transport = Https::new("api.openai.com");
    let mut verdicts = serde_json::Map::new();
    let mut failures = serde_json::Map::new();
    let (mut inputs, mut outputs) = (0_u64, 0_u64);
    for case in cases {
        let m = manifest(
            case["question"].as_str().unwrap(),
            case["text"].as_str().unwrap(),
        );
        let response = transport.send(&cbt::request(
            &key,
            questions::body(questions::MODEL, &m).unwrap(),
        ));
        let answer = response.as_ref().ok().and_then(|r| {
            if let Ok(v) = serde_json::from_slice::<Value>(&r.body) {
                inputs += v["usage"]["input_tokens"].as_u64().unwrap_or(0);
                outputs += v["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            questions::read(r, &m).ok()
        });
        let pass = answer.as_ref().is_some_and(|a| {
            let v = serde_json::to_value(a).unwrap();
            let items = v["interpretations"].as_array().unwrap();
            v["mode"] == case["mode"]
                && if case["mode"] == "answer" {
                    !items.is_empty()
                        && items.iter().all(|item| {
                            item["passageIds"] == json!(["passage-1"])
                                && if let Some(allowed) = case["allowedKinds"].as_array() {
                                    allowed.contains(&item["kind"])
                                } else {
                                    item["kind"] == case["kind"] && items.len() == 1
                                }
                        })
                } else {
                    items.is_empty()
                }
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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ai-evaluations/openai-journal-questions.json");
    let mut results: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    results["runs"].as_array_mut().unwrap().push(json!({"model":questions::MODEL,"promptVersion":questions::PROMPT_VERSION,"schemaVersion":questions::SCHEMA_VERSION,"caseVersion":questions::CASE_VERSION,"reasoningEffort":"low","maxOutputTokens":questions::MAX_OUTPUT_TOKENS,"evaluatedAt":Utc::now().to_rfc3339(),"requests":cases.len(),"inputTokens":inputs,"outputTokens":outputs,"verdicts":verdicts}));
    fs::write(path, serde_json::to_vec_pretty(&results).unwrap()).unwrap();
    if let Ok(path) = std::env::var("TTD_QUESTION_EVAL_FAILURES") {
        fs::write(path, serde_json::to_vec_pretty(&failures).unwrap()).unwrap();
    }
    println!(
        "requests={} input_tokens={inputs} output_tokens={outputs}",
        cases.len()
    );
    assert!(verdicts.values().all(|v| v == "pass"));
    Ok(())
}
