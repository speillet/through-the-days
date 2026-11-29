//! The Claude adapter: requests to the Claude API over plain HTTPS.
//!
//! Anthropic publishes no Rust SDK, so the shell builds the requests itself. Field names follow
//! the official documentation for API version [`API_VERSION`] (platform.claude.com/docs).
//! Checking a key lists the models available to it (`GET /v1/models`), which sends no journal
//! content.

use super::{
    http::{Method, Request, Response},
    settings::AvailableModel,
};
use serde::Deserialize;
use std::time::Duration;
use zeroize::Zeroizing;

/// The `anthropic-version` header every request sends.
pub const API_VERSION: &str = "2026-10-21";
/// The model preselected when it is tested and available to the key (D-018).
pub const DEFAULT_MODEL: &str = "claude-opus-5-5";
/// The header that carries the API key.
pub const KEY_HEADER: &str = "x-api-key";
/// How long a key check may take.
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
/// Models listed per page, the API's maximum.
const PAGE_SIZE: u32 = 1000;
/// Pages read at most while listing models.
pub const MAX_MODEL_PAGES: usize = 5;
/// Longest model ID or display name kept from a listing.
const MAX_MODEL_TEXT: usize = 128;
/// Longest key accepted; Claude keys are far shorter.
const MAX_KEY_LENGTH: usize = 1024;

/// Checks the shape of a pasted key: printable ASCII without spaces, within a sane length.
/// Surrounding whitespace, such as the line break of a copied line, is removed first.
pub fn normalise_key(key: &str) -> Option<Zeroizing<String>> {
    let trimmed = key.trim();
    let valid = !trimmed.is_empty()
        && trimmed.len() <= MAX_KEY_LENGTH
        && trimmed.bytes().all(|byte| byte.is_ascii_graphic());
    valid.then(|| Zeroizing::new(trimmed.to_owned()))
}

/// One page of the models available to `key`, after the model `after` when given.
pub fn models_request(key: &Zeroizing<String>, after: Option<&str>) -> Request {
    let mut path = format!("/v1/models?limit={PAGE_SIZE}");
    if let Some(after) = after {
        path.push_str("&after_id=");
        path.push_str(&percent_encode(after));
    }
    Request {
        method: Method::Get,
        path,
        headers: vec![("anthropic-version", API_VERSION.to_owned())],
        key: (KEY_HEADER, key.clone()),
        body: None,
        timeout: CHECK_TIMEOUT,
    }
}

/// What a page of the models listing says about the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelsPage {
    Listed {
        models: Vec<AvailableModel>,
        /// The cursor of the next page, when there is one.
        next: Option<String>,
    },
    /// The key was not accepted: invalid, revoked or without permission.
    Rejected,
    /// The API answered with a failure that says nothing about the key, or with a page that
    /// could not be read.
    Unavailable,
}

#[derive(Deserialize)]
struct Page {
    data: Vec<Listed>,
    #[serde(default)]
    has_more: bool,
    #[serde(default)]
    last_id: Option<String>,
}

#[derive(Deserialize)]
struct Listed {
    id: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    max_input_tokens: Option<u64>,
}

/// Reads a response to [`models_request`].
pub fn read_models(response: &Response) -> ModelsPage {
    match response.status {
        200 => {}
        400 | 401 | 403 => return ModelsPage::Rejected,
        _ => return ModelsPage::Unavailable,
    }
    let Ok(page) = serde_json::from_slice::<Page>(&response.body) else {
        return ModelsPage::Unavailable;
    };
    let models = page
        .data
        .into_iter()
        .filter(|model| is_model_id(&model.id))
        .map(|model| {
            let name = model
                .display_name
                .filter(|name| {
                    !name.trim().is_empty()
                        && name.chars().count() <= MAX_MODEL_TEXT
                        && !name.chars().any(char::is_control)
                })
                .unwrap_or_else(|| model.id.clone());
            AvailableModel {
                id: model.id,
                name,
                max_input_tokens: model.max_input_tokens,
            }
        })
        .collect();
    let next = page
        .has_more
        .then_some(page.last_id)
        .flatten()
        .filter(|id| is_model_id(id));
    ModelsPage::Listed { models, next }
}

/// A model ID as the API writes them, such as `claude-opus-5-5`.
fn is_model_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_MODEL_TEXT
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._:@".contains(&byte))
}

/// Encodes a query value, keeping only unreserved characters as they are.
fn percent_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_key_loses_surrounding_whitespace_and_keeps_its_characters() {
        let key = normalise_key("  synthetic-test-key-0001\n").unwrap();
        assert_eq!(key.as_str(), "synthetic-test-key-0001");
        assert!(normalise_key("").is_none());
        assert!(normalise_key("   ").is_none());
        assert!(normalise_key("two words").is_none());
        assert!(normalise_key("synthetic\u{e9}key").is_none());
        assert!(normalise_key(&"k".repeat(MAX_KEY_LENGTH + 1)).is_none());
    }

    #[test]
    fn listing_models_sends_the_key_and_version_headers_and_no_content() {
        let key = Zeroizing::new("synthetic-test-key-0001".to_owned());
        let first = models_request(&key, None);
        assert_eq!(first.method, Method::Get);
        assert_eq!(first.path, "/v1/models?limit=1000");
        assert_eq!(first.key.0, "x-api-key");
        assert_eq!(first.key.1.as_str(), "synthetic-test-key-0001");
        assert_eq!(
            first.headers,
            vec![("anthropic-version", "2026-10-21".to_owned())]
        );
        let next = models_request(&key, Some("claude-x y"));
        assert_eq!(next.path, "/v1/models?limit=1000&after_id=claude-x%20y");
    }

    #[test]
    fn a_listing_keeps_ids_names_and_context_and_follows_the_cursor() {
        let body = r#"{
            "data": [
                {"type": "model", "id": "claude-opus-5-5", "display_name": "Claude Opus 5.5",
                 "max_input_tokens": 1000000, "max_tokens": 128000, "capabilities": {}},
                {"type": "model", "id": "claude-haiku-5-5", "display_name": null},
                {"type": "model", "id": "not a model id", "display_name": "Ignored"}
            ],
            "has_more": true, "first_id": "claude-opus-5-5", "last_id": "claude-haiku-5-5"
        }"#;
        let page = read_models(&Response {
            status: 200,
            body: body.as_bytes().to_vec(),
        });
        assert_eq!(
            page,
            ModelsPage::Listed {
                models: vec![
                    AvailableModel {
                        id: "claude-opus-5-5".into(),
                        name: "Claude Opus 5.5".into(),
                        max_input_tokens: Some(1_000_000),
                    },
                    AvailableModel {
                        id: "claude-haiku-5-5".into(),
                        name: "claude-haiku-5-5".into(),
                        max_input_tokens: None,
                    },
                ],
                next: Some("claude-haiku-5-5".into()),
            }
        );
    }

    #[test]
    fn rejected_keys_and_failures_are_told_apart() {
        let answer = |status: u16, body: &str| {
            read_models(&Response {
                status,
                body: body.as_bytes().to_vec(),
            })
        };
        let error = r#"{"type":"error","error":{"type":"authentication_error","message":"x"}}"#;
        assert_eq!(answer(401, error), ModelsPage::Rejected);
        assert_eq!(answer(403, error), ModelsPage::Rejected);
        assert_eq!(answer(400, error), ModelsPage::Rejected);
        assert_eq!(answer(429, error), ModelsPage::Unavailable);
        assert_eq!(answer(500, error), ModelsPage::Unavailable);
        assert_eq!(answer(529, error), ModelsPage::Unavailable);
        assert_eq!(answer(200, "not json"), ModelsPage::Unavailable);
    }
}
