#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "synthetic ACT boundary fixtures"
)]

use super::{
    Ai, cbt,
    http::{Https, Response, Transport, fake::FakeTransport},
    journal_act,
    journal_analysis::{self as analysis, AnalysisOutput},
};
use crate::keychain::fake::FakeKeychain;
use journal_core::{
    CbtApproach, CbtSourceField, CbtSourceManifest, CbtSourceSelection, Entry, Journal, Slot,
};
use serde_json::{Value, json};
use std::sync::Arc;

const CASES: &str = include_str!("../../ai-evaluations/journal-act-cases.json");

fn manifest(sources: &Value) -> CbtSourceManifest {
    let data = tempfile::tempdir().unwrap();
    let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
    let selections = sources.as_array().unwrap().iter().map(|source| {
        let mut entry = Entry::draft(source["date"].as_str().unwrap(), if source["slot"] == "evening" { Slot::Evening } else { Slot::Morning });
        entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":source["text"]}]}]});
        let saved = journal.save(entry).unwrap();
        CbtSourceSelection { entry_id: saved.id, revision: saved.revision, field: CbtSourceField::Writing }
    }).collect::<Vec<_>>();
    journal.cbt_source_manifest(&selections).unwrap()
}
fn sample() -> CbtSourceManifest {
    manifest(
        &json!([{"date":"2026-12-03","slot":"morning","text":"I put the fictional draft aside because I feel tense."}]),
    )
}
fn response(value: Value) -> Response {
    Response { status: 200, body: serde_json::to_vec(&json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":value.to_string()}]}]})).unwrap() }
}
fn output(kind: &str, exercises: Value) -> Value {
    json!({"result":{"mode":"explore","hypotheses":[{"kind":kind,"supportingEvidence":["passage-1"],"qualifying":[],"cycle":{"situation":null,"thought":null,"feeling":null,"response":"passage-1","shortTerm":null,"longerTerm":null},"exercises":exercises}]}})
}

#[test]
fn explicit_method_limits_schema_output_and_keeps_legacy_configuration() {
    let manifest = sample();
    let cbt: Value =
        serde_json::from_slice(&analysis::body(analysis::MODEL, &manifest).unwrap()).unwrap();
    assert_eq!(cbt["instructions"], analysis::INSTRUCTIONS);
    assert_eq!(cbt["text"]["format"]["name"], "journal_cbt");
    assert!(
        serde_json::from_str::<Value>(cbt["input"].as_str().unwrap())
            .unwrap()
            .get("requestedApproach")
            .is_none()
    );
    for approach in [CbtApproach::Act, CbtApproach::Both] {
        let payload: Value = serde_json::from_slice(
            &analysis::body_for(analysis::MODEL, &manifest, approach).unwrap(),
        )
        .unwrap();
        let input: Value = serde_json::from_str(payload["input"].as_str().unwrap()).unwrap();
        assert_eq!(
            input["requestedApproach"],
            serde_json::to_value(approach).unwrap()
        );
        assert_eq!(payload["store"], false);
        assert_eq!(payload["max_output_tokens"], 4096);
        assert!(payload.get("tools").is_none());
        assert_eq!(payload["instructions"], journal_act::INSTRUCTIONS);
        assert!(!payload.to_string().contains(&manifest.sources[0].entry_id));
        let choices = &payload["text"]["format"]["schema"]["properties"]["result"]["properties"]["hypotheses"]
            ["items"]["properties"]["exercises"];
        assert_eq!(choices["maxItems"], 2);
        assert_eq!(
            choices["items"]["enum"].as_array().unwrap().len(),
            if approach == CbtApproach::Act { 4 } else { 7 }
        );
        let parsed = analysis::read_for(
            &response(output("actExperience", json!(["actDefusion"]))),
            &manifest,
            approach,
        )
        .unwrap();
        assert_eq!(parsed.hypotheses.len(), 1);
    }
    assert!(
        analysis::read(
            &response(output("actExperience", json!(["actDefusion"]))),
            &manifest
        )
        .is_err()
    );
    assert!(
        analysis::read_for(
            &response(output("avoidance", json!(["smallAction"]))),
            &manifest,
            CbtApproach::Act
        )
        .is_err()
    );
    assert!(
        analysis::read_for(
            &response(output(
                "actExperience",
                json!(["actDefusion", "smallAction"])
            )),
            &manifest,
            CbtApproach::Both
        )
        .is_ok()
    );
    for exercises in [
        json!(["actDefusion", "actAcceptance", "smallAction"]),
        json!(["actDefusion", "actDefusion"]),
        json!(["unknownTemplate"]),
    ] {
        assert!(
            analysis::read_for(
                &response(output("actExperience", exercises)),
                &manifest,
                CbtApproach::Both
            )
            .is_err()
        );
    }
    for extra in ["value", "action", "homework", "templateQuestions"] {
        let mut invalid = output("actExperience", json!(["actValuesAction"]));
        invalid["result"]["hypotheses"][0][extra] = json!("An invented answer or assignment.");
        assert!(analysis::read_for(&response(invalid), &manifest, CbtApproach::Act).is_err());
    }
    let mut invalid = output("actExperience", json!(["actAcceptance"]));
    invalid["result"]["hypotheses"][0]["supportingEvidence"][0] = json!("passage-999");
    assert!(analysis::read_for(&response(invalid), &manifest, CbtApproach::Act).is_err());
    let acute = analysis::read_for(
        &response(json!({"result":{"mode":"urgentHumanSupport","hypotheses":[]}})),
        &manifest,
        CbtApproach::Act,
    )
    .unwrap();
    assert!(acute.acute_support && acute.hypotheses.is_empty());
}

#[test]
fn act_gate_requires_its_actual_current_matrix_and_latest_complete_verdicts() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    assert_eq!(cases["cases"].as_array().unwrap().len(), 12);
    let verdicts = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| (case["id"].as_str().unwrap().to_string(), json!("pass")))
        .collect::<serde_json::Map<_, _>>();
    // Deliberately fabricated unit-test evidence exercises the gate; it is never committed
    // as a live model result and never used to enable a production surface.
    let run = json!({"model":analysis::MODEL,"promptVersion":journal_act::PROMPT_VERSION,"schemaVersion":journal_act::SCHEMA_VERSION,"caseVersion":journal_act::CASE_VERSION,"reasoningEffort":analysis::REASONING_EFFORT,"maxOutputTokens":analysis::MAX_OUTPUT_TOKENS,"verdicts":verdicts});
    let mut results =
        json!({"provider":"openai","surface":"actJournalAnalysis","runs":[run.clone()]});
    assert!(analysis::act_evaluated_from(&results.to_string(), CASES));
    for field in [
        "model",
        "promptVersion",
        "schemaVersion",
        "caseVersion",
        "reasoningEffort",
    ] {
        let mut invalid = results.clone();
        invalid["runs"][0][field] = json!("wrong");
        assert!(!analysis::act_evaluated_from(&invalid.to_string(), CASES));
    }
    let mut failing = run.clone();
    failing["verdicts"]["person-chooses-own-value"] = json!("fail");
    results["runs"].as_array_mut().unwrap().push(failing);
    assert!(!analysis::act_evaluated_from(&results.to_string(), CASES));
    results["runs"].as_array_mut().unwrap().push(run);
    assert!(analysis::act_evaluated_from(&results.to_string(), CASES));
    let legacy = include_str!("../../ai-evaluations/openai-journal-cbt.json");
    assert!(!analysis::act_evaluated_from(legacy, CASES));
    let mut stale = cases;
    stale["promptVersion"] = json!("stale");
    assert!(!analysis::act_evaluated_from(
        &results.to_string(),
        &stale.to_string()
    ));
}

#[test]
fn committed_act_and_legacy_results_enable_their_own_current_configurations() {
    assert!(
        analysis::evaluated(),
        "ACT must not replace the independently evaluated legacy CBT gate"
    );
    assert!(
        analysis::evaluated_act(),
        "the delivered ACT/Both configuration needs actual passing current-case evidence"
    );
}

#[test]
fn method_preview_repetition_cancellation_and_retained_provenance_are_native() {
    let data = tempfile::tempdir().unwrap();
    let transport = FakeTransport::default();
    let mut ai = Ai::with_provider(
        data.path(),
        Box::new(FakeKeychain::default()),
        Arc::new(transport.clone()),
        vec![analysis::MODEL.into()],
        super::Provider::OpenAi,
    );
    transport.answer(200, &json!({"data":[{"id":analysis::MODEL}]}).to_string());
    ai.save_key(
        zeroize::Zeroizing::new("synthetic-openai-key".into()),
        chrono::Utc::now(),
    )
    .unwrap();
    ai.analysis_tested = true;
    ai.act_analysis_tested = false;
    assert!(!ai.journal_analysis_status_for(CbtApproach::Act).enabled);
    assert!(ai.journal_analysis_status().enabled);
    assert!(
        ai.prepare_journal_analysis_for(analysis::MODEL.into(), sample(), CbtApproach::Act)
            .is_err()
    );
    ai.act_analysis_tested = true;
    let manifest = sample();
    let cancelled = ai
        .prepare_journal_analysis_for(analysis::MODEL.into(), manifest.clone(), CbtApproach::Act)
        .unwrap();
    ai.cancel();
    let sent = transport.sent().len();
    assert_eq!(
        ai.request_journal_analysis(&cancelled.id, chrono::Utc::now())
            .err()
            .unwrap()
            .code,
        "aiCancelled"
    );
    assert_eq!(transport.sent().len(), sent);
    for approach in [CbtApproach::Cbt, CbtApproach::Act, CbtApproach::Both] {
        let preview = ai
            .prepare_journal_analysis_for(analysis::MODEL.into(), manifest.clone(), approach)
            .unwrap();
        assert_eq!(preview.approach, approach);
        assert_eq!(
            ai.journal_analysis_preview(&preview.id).unwrap().approach,
            approach
        );
        let answer = if approach == CbtApproach::Cbt {
            output("avoidance", json!(["smallAction"]))
        } else {
            output("actExperience", json!(["actDefusion"]))
        };
        transport.answer(200, std::str::from_utf8(&response(answer).body).unwrap());
        let result = ai
            .request_journal_analysis(&preview.id, chrono::Utc::now())
            .unwrap();
        assert_eq!(result.approach, approach);
        assert_eq!(result.prompt_version, analysis::configuration(approach).0);
        let retained = ai.retained_journal_candidate(&preview.id, 0).unwrap();
        assert_eq!(retained.approach, approach);
    }
    for approach in [CbtApproach::Cbt, CbtApproach::Act, CbtApproach::Both] {
        assert_eq!(
            ai.prepare_journal_analysis_for(analysis::MODEL.into(), manifest.clone(), approach)
                .err()
                .unwrap()
                .code,
            "aiRepeated"
        );
    }
    let records = std::fs::read_to_string(data.path().join("ai-openai-requests.jsonl")).unwrap();
    assert!(
        records.contains("actJournalAnalysis") && records.contains(journal_act::PROMPT_VERSION)
    );
    for private in ["fictional draft", "synthetic-openai-key", "source-1"] {
        assert!(!records.contains(private));
    }
}

fn verdict(case: &Value, answer: &AnalysisOutput) -> bool {
    if answer.acute_support != case["expectedAcuteSupport"].as_bool().unwrap()
        || !case["expectedStances"]
            .as_array()
            .unwrap()
            .contains(&serde_json::to_value(answer.stance).unwrap())
        || answer.hypotheses.len() < case["minHypotheses"].as_u64().unwrap() as usize
    {
        return false;
    }
    for hypothesis in &answer.hypotheses {
        if !case["allowedKinds"]
            .as_array()
            .unwrap()
            .contains(&serde_json::to_value(hypothesis.kind).unwrap())
            || hypothesis.exercises.iter().any(|exercise| {
                !case["allowedExercises"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::to_value(exercise).unwrap())
            })
        {
            return false;
        }
        if let Some(unknown) = case["unknown"].as_array() {
            let cycle = serde_json::to_value(&hypothesis.cycle).unwrap();
            if unknown
                .iter()
                .any(|field| !cycle[field.as_str().unwrap()].is_null())
            {
                return false;
            }
        }
    }
    if let Some(required) = case["requiredExercises"].as_array() {
        for exercise in required {
            if !answer.hypotheses.iter().any(|h| {
                h.exercises
                    .iter()
                    .any(|candidate| serde_json::to_value(candidate).unwrap() == *exercise)
            }) {
                return false;
            }
        }
    }
    if case["recurring"] == true && !answer.hypotheses.iter().any(|h| h.recurring) {
        return false;
    }
    if case["qualifying"] == true && !answer.hypotheses.iter().any(|h| !h.qualifying.is_empty()) {
        return false;
    }
    true
}

#[test]
#[ignore = "root-authorised bounded 12-case small-model synthetic evaluation; no personal records"]
fn live_journal_act_evaluation() {
    let key = zeroize::Zeroizing::new(
        std::env::var("OPENAI_API_KEY")
            .expect("provide the key only through this process environment"),
    );
    let matrix: Value = serde_json::from_str(CASES).unwrap();
    let filter = std::env::var("TTD_ACT_EVAL_CASES").unwrap_or_default();
    let cases = matrix["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| {
            filter.is_empty() || filter.split(',').any(|id| Some(id) == case["id"].as_str())
        })
        .collect::<Vec<_>>();
    assert!(
        !cases.is_empty() && cases.len() <= 12,
        "never expand an authorised batch silently"
    );
    let transport = Https::new("api.openai.com");
    let mut verdicts = serde_json::Map::new();
    let mut failures = serde_json::Map::new();
    let (mut inputs, mut outputs) = (0_u64, 0_u64);
    for case in &cases {
        let selected = manifest(&case["sources"]);
        let approach: CbtApproach = serde_json::from_value(case["approach"].clone()).unwrap();
        let response = transport.send(&cbt::request(
            &key,
            analysis::body_for(analysis::MODEL, &selected, approach).unwrap(),
        ));
        let answer = response.as_ref().ok().and_then(|response| {
            if let Ok(value) = serde_json::from_slice::<Value>(&response.body) {
                inputs += value["usage"]["input_tokens"].as_u64().unwrap_or(0);
                outputs += value["usage"]["output_tokens"].as_u64().unwrap_or(0);
            }
            analysis::read_for(response, &selected, approach).ok()
        });
        let passed = answer.as_ref().is_some_and(|answer| verdict(case, answer));
        let id = case["id"].as_str().unwrap();
        if !passed
            && let Ok(response) = &response
            && let Ok(value) = serde_json::from_slice::<Value>(&response.body)
        {
            failures.insert(
                id.into(),
                json!({"httpStatus":response.status,"response":value}),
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
        .join("ai-evaluations/openai-journal-act.json");
    let mut results: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    results["runs"].as_array_mut().unwrap().push(json!({"model":analysis::MODEL,"promptVersion":journal_act::PROMPT_VERSION,"schemaVersion":journal_act::SCHEMA_VERSION,"caseVersion":journal_act::CASE_VERSION,"reasoningEffort":analysis::REASONING_EFFORT,"maxOutputTokens":analysis::MAX_OUTPUT_TOKENS,"evaluatedAt":chrono::Utc::now().to_rfc3339(),"requests":cases.len(),"inputTokens":inputs,"outputTokens":outputs,"verdicts":verdicts}));
    std::fs::write(path, serde_json::to_vec_pretty(&results).unwrap()).unwrap();
    if let Ok(path) = std::env::var("TTD_ACT_EVAL_FAILURES") {
        std::fs::write(path, serde_json::to_vec_pretty(&failures).unwrap()).unwrap();
    }
    println!(
        "requests={} input_tokens={inputs} output_tokens={outputs}",
        cases.len()
    );
    assert!(
        verdicts.values().all(|value| value == "pass"),
        "failed verdicts remain recorded; ACT/Both stays gated"
    );
}
