//! Deterministic ACT and semantic smoke dependencies, only for the debug smoke harness.
//! An explicit temporary journal and script are required. No network or Keychain is used.

use crate::{
    ai::{
        self,
        http::{Failure, Method, Request, Response, Transport},
    },
    keychain::{KeychainError, SecretStore},
};
use serde_json::{Value, json};
use std::{
    ffi::OsStr,
    io,
    path::Path,
    sync::{Arc, Mutex},
};
use zeroize::Zeroizing;

pub(crate) fn enabled(data_dir: &Path) -> io::Result<bool> {
    validate(
        std::env::var_os("TTD_SMOKE_ACT_FIXTURE").as_deref(),
        data_dir,
        std::env::var_os("TTD_DATA_DIR").as_deref(),
        std::env::var_os("TTD_SMOKE_SCRIPT").as_deref(),
    )
}

fn validate(
    flag: Option<&OsStr>,
    data_dir: &Path,
    override_dir: Option<&OsStr>,
    script: Option<&OsStr>,
) -> io::Result<bool> {
    let Some(flag) = flag else {
        return Ok(false);
    };
    let refused = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "The synthetic ACT smoke fixture requires an explicit temporary data folder and smoke script.",
        )
    };
    if flag != "1" {
        return Err(refused());
    }
    let data = data_dir.canonicalize().map_err(|_| refused())?;
    let supplied = Path::new(override_dir.ok_or_else(refused)?)
        .canonicalize()
        .map_err(|_| refused())?;
    let script = Path::new(script.ok_or_else(refused)?);
    let temporary = [std::env::temp_dir(), "/private/tmp".into(), "/tmp".into()]
        .iter()
        .filter_map(|root| root.canonicalize().ok())
        .any(|root| data != root && data.starts_with(root));
    if data != supplied
        || !data.is_dir()
        || !temporary
        || !script.is_absolute()
        || !script.is_file()
    {
        return Err(refused());
    }
    Ok(true)
}

#[derive(Default)]
struct MemorySecret(Mutex<Option<Zeroizing<String>>>);
impl SecretStore for MemorySecret {
    fn read(&self) -> Result<Option<Zeroizing<String>>, KeychainError> {
        Ok(self.0.lock().map_err(|_| KeychainError)?.clone())
    }
    fn store(&self, secret: &str) -> Result<(), KeychainError> {
        *self.0.lock().map_err(|_| KeychainError)? = Some(Zeroizing::new(secret.to_owned()));
        Ok(())
    }
    fn delete(&self) -> Result<(), KeychainError> {
        *self.0.lock().map_err(|_| KeychainError)? = None;
        Ok(())
    }
}
pub(crate) fn memory_secret_store() -> Box<dyn SecretStore> {
    Box::<MemorySecret>::default()
}

struct SyntheticTransport;
impl Transport for SyntheticTransport {
    fn send(&self, request: &Request) -> Result<Response, Failure> {
        let Some(key) = request.key.1.strip_prefix("Bearer ") else {
            return Err(Failure::Unreachable);
        };
        if !request.key.0.eq_ignore_ascii_case("Authorization")
            || !key.starts_with("sk-synthetic-smoke-")
        {
            return Err(Failure::Unreachable);
        }
        let value = match (request.method, request.path.as_str()) {
            (Method::Get, "/api/v1/models/user") => {
                json!({"data":[{"canonical_slug":ROUTER_MODEL, "context_length":65536,
                    "supported_parameters":["structured_outputs"]}]})
            }
            (Method::Post, "/api/v1/chat/completions") => {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().ok_or(Failure::Unreachable)?)
                        .map_err(|_| Failure::Unreachable)?;
                if body["model"] != ROUTER_MODEL
                    || body["provider"]["only"] != json!(["example"])
                    || body["provider"]["allow_fallbacks"] != false
                    || body["messages"][1]["content"]
                        != "Journal text to correct:\n\n<segment number=\"1\">Synthetic smoke 🌿 teh parcel.</segment>"
                {
                    return Err(Failure::Unreachable);
                }
                let result = json!({"corrections":[{"segment":1,"start":18,"original":"teh","replacement":"the"}]});
                json!({"model":ROUTER_MODEL,"provider":"Example","choices":[{"finish_reason":"stop",
                    "message":{"role":"assistant","content": result.to_string()}}]})
            }
            (Method::Get, "/v1/models") => {
                json!({"object":"list","has_more":false,"data":[{"id":ai::journal_analysis::MODEL,"object":"model"},{"id":"synthetic-proofreader","object":"model"}]})
            }
            (Method::Post, "/v1/responses") => {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().ok_or(Failure::Unreachable)?)
                        .map_err(|_| Failure::Unreachable)?;
                if body["text"]["format"]["name"] == "writing_corrections" {
                    if body["model"] != "synthetic-proofreader"
                        || body["store"] != false
                        || body["input"]
                            != "Journal text to correct:\n\n<segment number=\"1\">Synthetic smoke 🌿 teh parcel.</segment>"
                    {
                        return Err(Failure::Unreachable);
                    }
                    let result = json!({"corrections":[{"segment":1,"start":18,"original":"teh","replacement":"the"}]});
                    return Ok(Response {
                        status: 200,
                        body: json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":result.to_string()}]}]}).to_string().into_bytes(),
                    });
                }
                let input: Value =
                    serde_json::from_str(body["input"].as_str().ok_or(Failure::Unreachable)?)
                        .map_err(|_| Failure::Unreachable)?;
                let result = if body["text"]["format"]["name"] == "journal_questions" {
                    let passages = input["passages"].as_array().ok_or(Failure::Unreachable)?;
                    if passages.len() != 1
                        || !input["question"]
                            .as_str()
                            .is_some_and(|q| q.starts_with("Synthetic question smoke:"))
                        || !passages[0]["quote"]
                            .as_str()
                            .is_some_and(|q| q.starts_with("Synthetic question smoke:"))
                    {
                        return Err(Failure::Unreachable);
                    }
                    let id = passages[0]["id"].as_str().ok_or(Failure::Unreachable)?;
                    json!({"mode":"answer","interpretations":[{"kind":"recollection","passageIds":[id]}]})
                } else {
                    if input["sources"]
                        .as_array()
                        .is_none_or(|sources| sources.len() != 1)
                    {
                        return Err(Failure::Unreachable);
                    }
                    let passage = input["passages"][0]["id"]
                        .as_str()
                        .ok_or(Failure::Unreachable)?;
                    let source = input["sources"][0]["text"]
                        .as_str()
                        .ok_or(Failure::Unreachable)?;
                    if body["text"]["format"]["name"] == "semantic_topics"
                        && input["topic"] == "rumination"
                        && source.starts_with("Synthetic semantic smoke:")
                    {
                        json!({"mode":"topics","matches":[{"passageId":passage,"relation":"qualified","confidence":"supported"}]})
                    } else if matches!(input["requestedApproach"].as_str(), Some("act" | "both"))
                        && source.starts_with("Synthetic ACT smoke:")
                    {
                        json!({"result":{"mode":"explore","hypotheses":[{"kind":"actExperience","supportingEvidence":[passage],"qualifying":[],"cycle":{"situation":null,"thought":null,"feeling":null,"response":passage,"shortTerm":null,"longerTerm":null},"exercises":["actDefusion","actValuesAction"]}]}})
                    } else {
                        return Err(Failure::Unreachable);
                    }
                };
                json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":result.to_string()}]}]})
            }
            _ => return Err(Failure::Unreachable),
        };
        Ok(Response {
            status: 200,
            body: serde_json::to_vec(&value).map_err(|_| Failure::Unreachable)?,
        })
    }
}
const ROUTER_MODEL: &str = "example/synthetic-proofreader";

pub(crate) fn openrouter(data_dir: &Path) -> ai::OpenRouter {
    ai::OpenRouter(ai::Ai::with_provider(
        data_dir,
        memory_secret_store(),
        Arc::new(SyntheticTransport),
        vec![ROUTER_MODEL.into()],
        ai::Provider::OpenRouter,
    ))
}

pub(crate) fn claude(data_dir: &Path) -> ai::Ai {
    ai::Ai::new(
        data_dir,
        memory_secret_store(),
        Arc::new(SyntheticTransport),
        vec![],
    )
}
pub(crate) fn openai(data_dir: &Path) -> ai::OpenAi {
    ai::Ai::openai_for_smoke(
        data_dir,
        memory_secret_store(),
        Arc::new(SyntheticTransport),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn fixture_requires_all_explicit_scratch_inputs_and_fails_closed() {
        let temp = tempfile::tempdir().unwrap();
        let script = temp.path().join("fixture.js");
        std::fs::write(&script, "// Synthetic fixture").unwrap();
        assert!(!validate(None, temp.path(), None, None).unwrap());
        assert!(
            validate(
                Some(OsStr::new("1")),
                temp.path(),
                None,
                Some(script.as_os_str())
            )
            .is_err()
        );
        assert!(
            validate(
                Some(OsStr::new("1")),
                temp.path(),
                Some(temp.path().as_os_str()),
                None
            )
            .is_err()
        );
        assert!(
            validate(
                Some(OsStr::new("unexpected")),
                temp.path(),
                Some(temp.path().as_os_str()),
                Some(script.as_os_str())
            )
            .is_err()
        );
        assert!(
            validate(
                Some(OsStr::new("1")),
                temp.path(),
                Some(temp.path().as_os_str()),
                Some(script.as_os_str())
            )
            .unwrap()
        );
        assert!(
            validate(
                Some(OsStr::new("1")),
                Path::new("/"),
                Some(OsStr::new("/")),
                Some(script.as_os_str())
            )
            .is_err()
        );
    }

    #[test]
    fn synthetic_secrets_are_session_only_and_reject_real_request_credentials() {
        let store = memory_secret_store();
        store.store("Synthetic passphrase").unwrap();
        assert!(store.read().unwrap().is_some());
        store.delete().unwrap();
        assert!(store.read().unwrap().is_none());
        assert!(memory_secret_store().read().unwrap().is_none());
        for value in [
            "not-a-synthetic-key",
            "Bearer not-a-synthetic-key",
            "sk-synthetic-smoke-unit",
            "Basic sk-synthetic-smoke-unit",
        ] {
            let request = Request {
                method: Method::Get,
                path: "/v1/models".into(),
                headers: vec![],
                key: ("authorization", Zeroizing::new(value.into())),
                body: None,
                timeout: std::time::Duration::from_secs(1),
            };
            assert_eq!(SyntheticTransport.send(&request), Err(Failure::Unreachable));
        }
    }

    #[test]
    fn actual_openai_builders_connect_and_analyse_with_synthetic_bearer_credentials() {
        use journal_core::{CbtApproach, CbtSourceField, CbtSourceSelection, Entry, Journal, Slot};
        let data = tempfile::tempdir().unwrap();
        let ai = openai(data.path()).0;
        // save_key invokes the real cbt::models_request builder, including its Bearer header.
        ai.save_key(
            Zeroizing::new("sk-synthetic-smoke-unit".into()),
            chrono::Utc::now(),
        )
        .unwrap();
        assert!(ai.status().ready);
        let journal = Journal::open(&data.path().join("journal.sqlite")).unwrap();
        let mut entry = Entry::draft("2026-12-03", Slot::Morning);
        entry.document = json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Synthetic ACT smoke: I put a fictional draft aside."}]}]});
        let saved = journal.save(entry).unwrap();
        let manifest = journal
            .cbt_source_manifest(&[CbtSourceSelection {
                entry_id: saved.id,
                revision: saved.revision,
                field: CbtSourceField::Writing,
            }])
            .unwrap();
        let preview = ai
            .prepare_journal_analysis_for(
                ai::journal_analysis::MODEL.into(),
                manifest,
                CbtApproach::Act,
            )
            .unwrap();
        // Sending follows the real cbt::request builder and normal result validation too.
        let result = ai
            .request_journal_analysis(&preview.id, chrono::Utc::now())
            .unwrap();
        assert_eq!(result.approach, CbtApproach::Act);
        assert_eq!(result.output.hypotheses.len(), 1);
        assert_eq!(result.output.hypotheses[0].exercises.len(), 2);
    }
}
