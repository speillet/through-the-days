//! Transport-neutral provider protocol types shared by native AI adapters and tests.

use std::time::Duration;
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: Vec<(&'static str, String)>,
    pub key: (&'static str, Zeroizing<String>),
    pub body: Option<Zeroizing<Vec<u8>>>,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Unreachable,
    TimedOut,
}

pub trait Transport: Send + Sync {
    fn send(&self, request: &Request) -> Result<Response, Failure>;
}
