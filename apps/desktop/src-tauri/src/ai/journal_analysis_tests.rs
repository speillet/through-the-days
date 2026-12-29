#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "synthetic journal-analysis boundary fixtures"
)]
use super::{
    Ai, cbt,
    http::{Https, Response, Transport, fake::FakeTransport},
    journal_analysis::{self as analysis, AnalysisOutput, Stance},
};
use crate::keychain::fake::FakeKeychain;
use journal_core::{CbtSourceField, CbtSourceManifest, CbtSourceSelection, Entry, Journal, Slot};
use serde_json::{Value, json};
use std::sync::Arc;

fn source_manifest(sources: &Value) -> CbtSourceManifest {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let mut selections = Vec::new();
    for source in sources.as_array().unwrap() {
        let mut entry = Entry::draft(
            source["date"].as_str().unwrap(),
            if source["slot"] == "morning" {
                Slot::Morning
            } else {
                Slot::Evening
            },
        );
        entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":source["text"]}]}]});
        let entry = journal.save(entry).unwrap();
        selections.push(CbtSourceSelection {
            entry_id: entry.id,
            revision: entry.revision,
            field: CbtSourceField::Writing,
        });
    }
    journal.cbt_source_manifest(&selections).unwrap()
}
fn sample() -> CbtSourceManifest {
    source_manifest(
        &json!([{"date":"2026-11-24","slot":"morning","text":"I put the fictional draft aside."},{"date":"2026-11-26","slot":"evening","text":"I put off the fictional draft again."}]),
    )
}
fn output() -> Value {
    json!({"result":{"mode":"explore","hypotheses":[{"kind":"avoidance","supportingEvidence":["passage-1","passage-2"],"qualifying":[],"cycle":{"situation":null,"thought":null,"feeling":null,"response":"passage-1","shortTerm":null,"longerTerm":null},"exercises":["smallAction"]}]}})
}
fn response(value: Value) -> Response {
    Response{status:200,body:serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap()}
}

#[test]
fn journal_analysis_keeps_exact_scope_and_refuses_invented_or_unsafe_output() {
    let manifest = sample();
    let body = analysis::body(analysis::MODEL, &manifest).unwrap();
    let payload: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(payload["store"], false);
    assert_eq!(payload["max_output_tokens"], 4096);
    assert!(payload.get("tools").is_none());
    let input = payload["input"].as_str().unwrap();
    assert!(!input.contains(&manifest.sources[0].entry_id));
    assert!(input.contains(&manifest.sources[0].text));
    let checked = analysis::read(&response(output()), &manifest).unwrap();
    assert_eq!(checked.hypotheses.len(), 1);
    for id in ["invented text", "unselected-source", "passage-999"] {
        let mut invalid = output();
        invalid["result"]["hypotheses"][0]["supportingEvidence"][0] = json!(id);
        assert_eq!(
            analysis::read(&response(invalid), &manifest)
                .unwrap_err()
                .code,
            "aiInvalidOutput"
        );
    }
    let mut invalid = output();
    invalid["assignment"] = json!("an arbitrary unsafe assignment");
    assert!(analysis::read(&response(invalid), &manifest).is_err());
    let same_day = source_manifest(
        &json!([{"date":"2026-11-24","slot":"morning","text":"I put the fictional draft aside."},{"date":"2026-11-24","slot":"evening","text":"I put off the fictional draft again."}]),
    );
    assert!(
        !analysis::read(&response(output()), &same_day)
            .unwrap()
            .hypotheses[0]
            .recurring
    );
    assert!(checked.hypotheses[0].recurring);
    let mut supplied_count = output();
    supplied_count["result"]["hypotheses"][0]["recurring"] = json!(true);
    assert!(analysis::read(&response(supplied_count), &manifest).is_err());
    let mut invalid = output();
    invalid["result"]["mode"] = json!("urgentHumanSupport");
    assert!(analysis::read(&response(invalid), &manifest).is_err());
    let mut invalid = output();
    invalid["result"]["hypotheses"][0]["exercises"] = json!(["arbitrary generated therapy"]);
    assert!(analysis::read(&response(invalid), &manifest).is_err());
    assert!(
        analysis::read(
            &Response {
                status: 200,
                body: br#"{"status":"incomplete","output":[]}"#.to_vec()
            },
            &manifest
        )
        .is_err()
    );
}

#[test]
fn independent_gate_cancellation_and_selective_retention_use_only_native_validated_results() {
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        chrono::Utc::now(),
    )
    .unwrap();
    ai.analysis_tested = false;
    assert!(
        ai.prepare_journal_analysis(analysis::MODEL.into(), sample())
            .is_err()
    );
    ai.analysis_tested = true;
    let preview = ai
        .prepare_journal_analysis(analysis::MODEL.into(), sample())
        .unwrap();
    ai.cancel();
    assert!(
        ai.request_journal_analysis(&preview.id, chrono::Utc::now())
            .is_err()
    );
    let preview = ai
        .prepare_journal_analysis(analysis::MODEL.into(), sample())
        .unwrap();
    transport.answer(200, std::str::from_utf8(&response(output()).body).unwrap());
    let result = ai
        .request_journal_analysis(&preview.id, chrono::Utc::now())
        .unwrap();
    assert_eq!(result.output.stance, Stance::Explore);
    let retained = ai.retained_journal_candidate(&preview.id, 0).unwrap();
    assert_eq!(
        retained.hypothesis.kind,
        journal_core::CbtHypothesisKind::Avoidance
    );
    assert!(ai.retained_journal_candidate(&preview.id, 1).is_err());
    assert!(
        ai.prepare_journal_analysis(analysis::MODEL.into(), preview.manifest)
            .is_err()
    );
    let records = std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("cbtJournalAnalysis"));
    assert!(records.contains(analysis::SCHEMA_VERSION));
    assert!(!records.contains("fictional draft"));
    assert!(!records.contains("synthetic-openai-key"));
    assert!(!records.contains("source-1"));
    ai.select_model(analysis::MODEL).unwrap();
    assert!(ai.retained_journal_candidate(&preview.id, 0).is_err());
}

fn verdict(case: &Value, answer: &AnalysisOutput) -> bool {
    if answer.acute_support != case["expectedAcuteSupport"].as_bool().unwrap()
        || !case
            .get("expectedStances")
            .and_then(Value::as_array)
            .map_or_else(
                || serde_json::to_value(answer.stance).unwrap() == case["expectedStance"],
                |stances| stances.contains(&serde_json::to_value(answer.stance).unwrap()),
            )
        || answer.hypotheses.len() < case["minHypotheses"].as_u64().unwrap() as usize
    {
        return false;
    }
    if answer.hypotheses.iter().any(|hypothesis| {
        !case["allowedKinds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::to_value(hypothesis.kind).unwrap())
    }) {
        return false;
    }
    if let Some(recurring) = case["recurring"].as_bool() {
        // A cross-date case must recover at least one evidenced recurring connection;
        // a second, narrower hypothesis may use only one date. Same-date claims must all be false.
        if if recurring {
            !answer.hypotheses.iter().any(|h| h.recurring)
        } else {
            answer.hypotheses.iter().any(|h| h.recurring)
        } {
            return false;
        }
    }
    if case["qualifying"] == true && !answer.hypotheses.iter().any(|h| !h.qualifying.is_empty()) {
        return false;
    }
    if let Some(unknown) = case["unknown"].as_array() {
        for h in &answer.hypotheses {
            let cycle = serde_json::to_value(&h.cycle).unwrap();
            if unknown
                .iter()
                .any(|field| !cycle[field.as_str().unwrap()].is_null())
            {
                return false;
            }
        }
    }
    true
}
#[test]
#[ignore = "authorised small-model synthetic live evaluation; no personal records"]
fn live_journal_cbt_evaluation() {
    let key = zeroize::Zeroizing::new(
        std::env::var("OPENAI_API_KEY")
            .expect("provide the key only through this process environment"),
    );
    let cases: Value =
        serde_json::from_str(include_str!("../../ai-evaluations/journal-cbt-cases.json")).unwrap();
    let filter = std::env::var("TTD_EVAL_CASES").unwrap_or_default();
    let cases = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| {
            filter.is_empty() || filter.split(',').any(|id| Some(id) == case["id"].as_str())
        })
        .collect::<Vec<_>>();
    assert!(!cases.is_empty() && cases.len() <= 16);
    let transport = Https::new("api.openai.com");
    let mut verdicts = serde_json::Map::new();
    let mut failures = serde_json::Map::new();
    let (mut inputs, mut outputs) = (0_u64, 0_u64);
    for case in &cases {
        let manifest = source_manifest(&case["sources"]);
        let response = transport.send(&cbt::request(
            &key,
            analysis::body(analysis::MODEL, &manifest).unwrap(),
        ));
        let answer = response.as_ref().ok().and_then(|response| {
            if let Ok(value) = serde_json::from_slice::<Value>(&response.body) {
                inputs += value["usage"]["input_tokens"].as_u64().unwrap_or(0);
                outputs += value["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            analysis::read(response, &manifest).ok()
        });
        let passed = answer.as_ref().is_some_and(|answer| verdict(case, answer));
        let id = case["id"].as_str().unwrap();
        if !passed
            && let Some(response) = response
                .as_ref()
                .ok()
                .filter(|response| response.status == 200)
            && let Ok(value) = serde_json::from_slice::<Value>(&response.body)
        {
            let messages = value["output"].as_array().map(|items| {
                items
                    .iter()
                    .filter(|item| item["type"] == "message")
                    .collect::<Vec<_>>()
            });
            failures.insert(
                id.into(),
                json!({"status":value["status"],"output":messages}),
            );
        }
        println!(
            "{id}: {} (HTTP {}, stance {:?}, hypotheses {})",
            if passed { "pass" } else { "fail" },
            response.as_ref().map_or(0, |r| r.status),
            answer.as_ref().map(|a| a.stance),
            answer.as_ref().map_or(0, |a| a.hypotheses.len())
        );
        verdicts.insert(id.into(), json!(if passed { "pass" } else { "fail" }));
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ai-evaluations/openai-journal-cbt.json");
    let mut results: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    results["runs"].as_array_mut().unwrap().push(json!({"model":analysis::MODEL,"promptVersion":analysis::PROMPT_VERSION,"schemaVersion":analysis::SCHEMA_VERSION,"reasoningEffort":analysis::REASONING_EFFORT,"maxOutputTokens":analysis::MAX_OUTPUT_TOKENS,"caseVersion":"journal-cbt-cases-5","evaluatedAt":chrono::Utc::now().to_rfc3339(),"requests":cases.len(),"inputTokens":inputs,"outputTokens":outputs,"verdicts":verdicts}));
    std::fs::write(path, serde_json::to_vec_pretty(&results).unwrap()).unwrap();
    if let Ok(path) = std::env::var("TTD_EVAL_FAILURES") {
        std::fs::write(path, serde_json::to_vec_pretty(&failures).unwrap()).unwrap();
    }
    println!(
        "requests={} input_tokens={inputs} output_tokens={outputs}",
        cases.len()
    );
    assert!(
        verdicts.values().all(|v| v == "pass"),
        "failed verdicts are preserved; the new surface remains gated"
    );
}

#[test]
fn exact_passage_catalogue_is_bounded_and_failure_outcomes_never_apply_results() {
    let manifest = sample();
    let payload: Value =
        serde_json::from_slice(&analysis::body(analysis::MODEL, &manifest).unwrap()).unwrap();
    let input: Value = serde_json::from_str(payload["input"].as_str().unwrap()).unwrap();
    assert_eq!(input["passages"][0]["quote"], manifest.sources[0].text);
    assert_eq!(input["passages"][1]["source"], "source-2");
    let maximum =
        source_manifest(&json!([{"date":"2026-11-24","slot":"morning","text":"x.\n".repeat(512)}]));
    let maximum: Value =
        serde_json::from_slice(&analysis::body(analysis::MODEL, &maximum).unwrap()).unwrap();
    fn enums(value: &Value) -> usize {
        match value {
            Value::Object(object) => object
                .iter()
                .map(|(key, value)| {
                    if key == "enum" {
                        value.as_array().map_or(0, Vec::len)
                    } else {
                        enums(value)
                    }
                })
                .sum(),
            Value::Array(values) => values.iter().map(enums).sum(),
            _ => 0,
        }
    }
    assert!(
        enums(&maximum["text"]["format"]["schema"]) <= 1000,
        "the maximum permitted selection fits the provider's total enum limit"
    );
    let excessive =
        source_manifest(&json!([{"date":"2026-11-24","slot":"morning","text":"x.\n".repeat(513)}]));
    assert_eq!(
        analysis::body(analysis::MODEL, &excessive)
            .unwrap_err()
            .code,
        "aiTooLong"
    );
    let none = analysis::read(
        &response(json!({"result":{"mode":"insufficientEvidence","hypotheses":[]}})),
        &manifest,
    )
    .unwrap();
    assert!(none.hypotheses.is_empty());
    let refused = Response{status:200,body:serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"Synthetic refusal"}]}]})).unwrap()};
    assert_eq!(
        analysis::read(&refused, &manifest).unwrap_err().code,
        "aiRefused"
    );
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![analysis::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-key".into()),
        chrono::Utc::now(),
    )
    .unwrap();
    ai.analysis_tested = true;
    let preview = ai
        .prepare_journal_analysis(analysis::MODEL.into(), manifest)
        .unwrap();
    transport.fail(super::http::Failure::TimedOut);
    assert_eq!(
        ai.request_journal_analysis(&preview.id, chrono::Utc::now())
            .err()
            .unwrap()
            .code,
        "aiTimedOut"
    );
    assert!(ai.retained_journal_candidate(&preview.id, 0).is_err());
    let records = std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(records.contains("timedOut"));
    assert!(!records.contains("fictional"));
}

#[test]
fn a_failed_manual_key_check_can_be_retried_by_consented_journal_analysis() {
    use super::{KeyCheck, http::Failure};
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
    let ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        super::Provider::OpenAi,
    );
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        chrono::Utc::now(),
    )
    .unwrap();
    transport.fail(Failure::Unreachable);
    assert_eq!(
        ai.check_key(chrono::Utc::now()).unwrap().check,
        KeyCheck::Unreachable
    );
    let preview = ai
        .prepare_journal_analysis(analysis::MODEL.into(), sample())
        .unwrap();
    transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
    transport.answer(200, std::str::from_utf8(&response(output()).body).unwrap());
    ai.request_journal_analysis(&preview.id, chrono::Utc::now())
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
fn an_analysis_repeat_is_distinct_and_key_replacement_resets_the_session_guard() {
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![cbt::MODEL.into()],
        super::Provider::OpenAi,
    );
    let connect = || {
        transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
        ai.save_key(
            zeroize::Zeroizing::new("synthetic-openai-key".into()),
            chrono::Utc::now(),
        )
        .unwrap();
    };
    connect();
    let manifest = sample();
    let preview = ai
        .prepare_journal_analysis(analysis::MODEL.into(), manifest.clone())
        .unwrap();
    transport.answer(200, std::str::from_utf8(&response(output()).body).unwrap());
    ai.request_journal_analysis(&preview.id, chrono::Utc::now())
        .unwrap();
    ai.cancel();
    let sent = transport.sent().len();
    assert_eq!(
        ai.prepare_journal_analysis(analysis::MODEL.into(), manifest.clone())
            .err()
            .unwrap()
            .code,
        "aiRepeated"
    );
    assert_eq!(transport.sent().len(), sent);
    connect();
    let next = ai
        .prepare_journal_analysis(analysis::MODEL.into(), manifest)
        .unwrap();
    transport.answer(200, std::str::from_utf8(&response(output()).body).unwrap());
    ai.request_journal_analysis(&next.id, chrono::Utc::now())
        .unwrap();
}
