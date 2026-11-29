//! HTTPS to the provider's API host, behind an interface the tests replace.
//!
//! [`Https`] sends every request to one fixed host over HTTPS: it never follows a redirect, never
//! uses a proxy and refuses plain HTTP. The key travels in its own field so nothing that records
//! a request's metadata can reach it.

use std::time::Duration;
use zeroize::Zeroizing;

/// The only host Claude requests go to (D-018).
pub const CLAUDE_HOST: &str = "api.anthropic.com";
/// The largest response body read from a provider; anything longer is a failure.
const RESPONSE_LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// One request to the provider's API host.
pub struct Request {
    pub method: Method,
    /// Path and query on the API host, starting with `/v1/`.
    pub path: String,
    /// Headers other than the key.
    pub headers: Vec<(&'static str, String)>,
    /// The header that carries the key, and the key.
    pub key: (&'static str, Zeroizing<String>),
    /// A JSON body. It holds the person's text for a correction request, so it is wiped once sent.
    pub body: Option<Zeroizing<Vec<u8>>>,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Why no response arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// No connection, a TLS or protocol failure, or a response too large to read.
    Unreachable,
    TimedOut,
}

/// Sends a request and waits for its response.
pub trait Transport: Send + Sync {
    fn send(&self, request: &Request) -> Result<Response, Failure>;
}

/// The real transport: HTTPS to one fixed API host.
pub struct Https {
    host: &'static str,
    agent: ureq::Agent,
}

impl Https {
    pub fn new(host: &'static str) -> Self {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .proxy(None)
            .http_status_as_error(false)
            .build();
        Self {
            host,
            agent: config.into(),
        }
    }
}

impl Transport for Https {
    fn send(&self, request: &Request) -> Result<Response, Failure> {
        if !request.path.starts_with("/v1/") {
            return Err(Failure::Unreachable);
        }
        let url = format!("https://{}{}", self.host, request.path);
        let timeout = Some(request.timeout);
        let result = match request.method {
            Method::Get => {
                let mut builder = self
                    .agent
                    .get(&url)
                    .config()
                    .timeout_global(timeout)
                    .build();
                builder = builder.header(request.key.0, request.key.1.as_str());
                for (name, value) in &request.headers {
                    builder = builder.header(*name, value.as_str());
                }
                builder.call()
            }
            Method::Post => {
                let mut builder = self
                    .agent
                    .post(&url)
                    .config()
                    .timeout_global(timeout)
                    .build();
                builder = builder.header(request.key.0, request.key.1.as_str());
                for (name, value) in &request.headers {
                    builder = builder.header(*name, value.as_str());
                }
                let body: &[u8] = request.body.as_deref().map_or(&[], Vec::as_slice);
                builder.send(body)
            }
        };
        let mut response = result.map_err(failure)?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(RESPONSE_LIMIT)
            .read_to_vec()
            .map_err(failure)?;
        Ok(Response { status, body })
    }
}

fn failure(error: ureq::Error) -> Failure {
    match error {
        ureq::Error::Timeout(_) => Failure::TimedOut,
        _ => Failure::Unreachable,
    }
}

/// A scripted transport for tests: it records each request and answers from a queue.
#[cfg(test)]
pub mod fake {
    use super::{Failure, Method, Request, Response, Transport};
    use std::{
        collections::VecDeque,
        sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    };

    /// What a test can inspect about a request that was sent.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Sent {
        pub method: Method,
        pub path: String,
        pub headers: Vec<(String, String)>,
        pub key_header: String,
        pub key: String,
        pub body: Option<String>,
    }

    #[derive(Default)]
    struct Script {
        answers: VecDeque<Result<Response, Failure>>,
        sent: Vec<Sent>,
        /// Requests wait while this is set, like a slow provider, until [`FakeTransport::release`].
        holding: bool,
        waiting: usize,
    }

    #[derive(Clone, Default)]
    pub struct FakeTransport {
        script: Arc<(Mutex<Script>, Condvar)>,
    }

    impl FakeTransport {
        fn script(&self) -> MutexGuard<'_, Script> {
            self.script.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// Queues the answer to the next request.
        pub fn answer(&self, status: u16, body: &str) -> &Self {
            self.script().answers.push_back(Ok(Response {
                status,
                body: body.as_bytes().to_vec(),
            }));
            self
        }

        /// Queues a failure as the answer to the next request.
        pub fn fail(&self, failure: Failure) -> &Self {
            self.script().answers.push_back(Err(failure));
            self
        }

        pub fn sent(&self) -> Vec<Sent> {
            self.script().sent.clone()
        }

        /// Makes later requests wait until [`Self::release`].
        pub fn hold(&self) {
            self.script().holding = true;
        }

        pub fn release(&self) {
            self.script().holding = false;
            self.script.1.notify_all();
        }

        /// Waits until a request is waiting for [`Self::release`].
        pub fn wait_for_request(&self) {
            let mut script = self.script();
            while script.waiting == 0 {
                script = self
                    .script
                    .1
                    .wait(script)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }
    }

    impl Transport for FakeTransport {
        fn send(&self, request: &Request) -> Result<Response, Failure> {
            let mut script = self.script();
            script.sent.push(Sent {
                method: request.method,
                path: request.path.clone(),
                headers: request
                    .headers
                    .iter()
                    .map(|(name, value)| ((*name).to_owned(), value.clone()))
                    .collect(),
                key_header: request.key.0.to_owned(),
                key: request.key.1.to_string(),
                body: request
                    .body
                    .as_ref()
                    .map(|body| String::from_utf8_lossy(body).into_owned()),
            });
            script.waiting += 1;
            self.script.1.notify_all();
            while script.holding {
                script = self
                    .script
                    .1
                    .wait(script)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            script.waiting -= 1;
            script
                .answers
                .pop_front()
                .unwrap_or(Err(Failure::Unreachable))
        }
    }
}
