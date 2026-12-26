//! OpenAI Responses envelope for the shared, mechanical-only corrections-1 contract.
use super::{
    corrections::{self, Correction, Failure},
    http::{Method, Request, Response},
};
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub const DEFAULT_MODEL: &str = "gpt-5.4-mini-2026-03-17";
pub const SCHEMA_VERSION: &str = "corrections-schema-1";
pub const REASONING_EFFORT: &str = "low";
pub const MAX_OUTPUT_TOKENS: u32 = 4096;

pub fn body(model: &str, segments: &[String]) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(
        json!({
            "model": model, "store": false,
            "reasoning": {"effort": REASONING_EFFORT},
            "max_output_tokens": MAX_OUTPUT_TOKENS,
            "instructions": corrections::INSTRUCTIONS,
            "input": corrections::user_message(segments),
            "text": {"format": {"type": "json_schema", "name": "writing_corrections",
                "strict": true, "schema": corrections::output_schema()}}
        })
        .to_string()
        .into_bytes(),
    )
}

pub fn request(key: &str, body: Zeroizing<Vec<u8>>) -> Request {
    Request {
        method: Method::Post,
        path: "/v1/responses".into(),
        headers: vec![("content-type", "application/json".into())],
        key: ("Authorization", Zeroizing::new(format!("Bearer {key}"))),
        body: Some(body),
        timeout: corrections::REQUEST_TIMEOUT,
    }
}

pub fn read(response: &Response, segments: &[String]) -> Result<Vec<Correction>, Failure> {
    match response.status {
        200 => {}
        401 | 403 => return Err(Failure::KeyRejected),
        400 | 404 | 413 | 422 => return Err(Failure::RequestFailed),
        _ => return Err(Failure::Unavailable),
    }
    let value: Value =
        serde_json::from_slice(&response.body).map_err(|_| Failure::InvalidOutput)?;
    if value["status"] != "completed" || !value["error"].is_null() {
        return Err(Failure::InvalidOutput);
    }
    let mut texts = Vec::new();
    for item in value["output"].as_array().ok_or(Failure::InvalidOutput)? {
        if item["type"] == "reasoning" {
            continue;
        }
        if item["type"] != "message" {
            return Err(Failure::InvalidOutput);
        }
        for content in item["content"].as_array().ok_or(Failure::InvalidOutput)? {
            if content["type"] == "refusal" {
                return Err(Failure::Refused);
            }
            if content["type"] != "output_text" {
                return Err(Failure::InvalidOutput);
            }
            texts.push(content["text"].as_str().ok_or(Failure::InvalidOutput)?);
        }
    }
    if texts.len() != 1 {
        return Err(Failure::InvalidOutput);
    }
    corrections::read_proposed(texts[0], segments)
}
