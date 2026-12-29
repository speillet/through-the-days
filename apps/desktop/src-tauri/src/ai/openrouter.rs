//! OpenRouter corrections use an authenticated catalogue and a single first-party route.
//! The permanent slug, upstream and routing options are part of the evaluation contract.
use super::{
    claude::{CHECK_TIMEOUT, ModelsPage},
    corrections::{self, Correction, Failure},
    http::{Method, Request, Response},
    settings::AvailableModel,
};
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub const HOST: &str = "openrouter.ai";
pub const MODELS: &str = "/api/v1/models/user";
pub const COMPLETIONS: &str = "/api/v1/chat/completions";
pub const MAX_OUTPUT_TOKENS: u32 = 4096;

/// This adapter only evaluates model authors that serve their own models under the
/// same provider slug. Never allow a router, preset, wildcard or model variant.
pub fn upstream(model: &str) -> Option<&str> {
    let (author, name) = model.split_once('/')?;
    let valid = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_')
            })
    };
    (model.len() <= 128 && valid(author) && valid(name) && author != "openrouter").then_some(author)
}

pub fn routing(author: &str) -> Value {
    json!({
        "only": [author], "allow_fallbacks": false, "require_parameters": true,
        "data_collection": "deny", "zdr": true
    })
}

pub fn models_request(key: &str) -> Request {
    Request {
        method: Method::Get,
        path: MODELS.into(),
        headers: vec![],
        key: ("Authorization", Zeroizing::new(format!("Bearer {key}"))),
        body: None,
        timeout: CHECK_TIMEOUT,
    }
}

pub fn read_models(response: &Response, tested: &[String]) -> ModelsPage {
    match response.status {
        200 => {}
        401 | 403 => return ModelsPage::Rejected,
        _ => return ModelsPage::Unavailable,
    }
    let Ok(value) = serde_json::from_slice::<Value>(&response.body) else {
        return ModelsPage::Unavailable;
    };
    let Some(listing) = value["data"].as_array() else {
        return ModelsPage::Unavailable;
    };
    // Persist only reviewed identifiers. Catalogue names, descriptions and aliases
    // are untrusted and cannot identify the model in a consent preview.
    let models = tested
        .iter()
        .filter_map(|id| {
            upstream(id)?;
            let item = listing
                .iter()
                .find(|m| m["canonical_slug"] == id.as_str())?;
            let params = item["supported_parameters"].as_array()?;
            if !params.iter().any(|p| p == "structured_outputs") {
                return None;
            }
            let limit = item["context_length"]
                .as_u64()?
                .checked_sub(u64::from(MAX_OUTPUT_TOKENS))?;
            Some(AvailableModel {
                id: id.clone(),
                name: id.clone(),
                max_input_tokens: Some(limit),
            })
        })
        .collect();
    ModelsPage::Listed { models, next: None }
}

pub fn body(model: &str, segments: &[String]) -> Option<Zeroizing<Vec<u8>>> {
    let author = upstream(model)?;
    Some(Zeroizing::new(json!({
        "model": model, "provider": routing(author), "stream": false,
        "max_tokens": MAX_OUTPUT_TOKENS,
        "messages": [
            {"role": "system", "content": corrections::INSTRUCTIONS},
            {"role": "user", "content": corrections::user_message(segments)}
        ],
        "response_format": {"type": "json_schema", "json_schema": {
            "name": "writing_corrections", "strict": true, "schema": corrections::output_schema()
        }}
    }).to_string().into_bytes()))
}

pub fn request(key: &str, body: Zeroizing<Vec<u8>>) -> Request {
    Request {
        method: Method::Post,
        path: COMPLETIONS.into(),
        headers: vec![("content-type", "application/json".into())],
        key: ("Authorization", Zeroizing::new(format!("Bearer {key}"))),
        body: Some(body),
        timeout: corrections::REQUEST_TIMEOUT,
    }
}

pub fn read(
    response: &Response,
    model: &str,
    segments: &[String],
) -> Result<Vec<Correction>, Failure> {
    let value = serde_json::from_slice::<Value>(&response.body).unwrap_or_default();
    match response.status {
        200 => {}
        401 => return Err(Failure::KeyRejected),
        403 if matches!(
            value["error"]["metadata"]["error_type"].as_str(),
            Some("refusal" | "content_policy_violation")
        ) =>
        {
            return Err(Failure::Refused);
        }
        400 | 402 | 403 | 404 | 413 | 422 => return Err(Failure::RequestFailed),
        _ => return Err(Failure::Unavailable),
    }
    let [choice] = value["choices"]
        .as_array()
        .ok_or(Failure::InvalidOutput)?
        .as_slice()
    else {
        return Err(Failure::InvalidOutput);
    };
    let message = &choice["message"];
    if choice["finish_reason"] == "content_filter" || !message["refusal"].is_null() {
        return Err(Failure::Refused);
    }
    let author = upstream(model).ok_or(Failure::InvalidOutput)?;
    if value["model"] != model
        || !value["provider"]
            .as_str()
            .is_some_and(|p| p.eq_ignore_ascii_case(author))
        || !value["error"].is_null()
        || !choice["error"].is_null()
        || choice["finish_reason"] != "stop"
        || message["role"] != "assistant"
        || !message["tool_calls"].is_null()
        || !message["function_call"].is_null()
    {
        return Err(Failure::InvalidOutput);
    }
    corrections::read_proposed(
        message["content"].as_str().ok_or(Failure::InvalidOutput)?,
        segments,
    )
}
