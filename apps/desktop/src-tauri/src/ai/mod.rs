//! Optional AI assistance through a provider the person connects with their own key (D-018).
//! The first assistant is requested spelling, grammar and punctuation corrections (D-019).
//!
//! The key lives only in macOS Keychain and in this process while it runs: no command returns
//! it, and it is never written to the journal, backups, the settings file, the request records
//! or diagnostics. Requests go from here, never from the renderer, over HTTPS to the provider's
//! API host. Claude serves writing corrections and OpenAI serves bounded CBT prompts. Models
//! are offered only when available to the key and evaluated for that particular surface.
//!
//! Keychain and the network can both wait for a long time, so neither is used while the session
//! lock is held. A key change bumps a generation; a check that started before it never applies
//! its result. This state has its own locks and never takes those of `AppState` (`launch`,
//! `secrets`, `backup`, `core`): AI commands use only this state, and erasing app data uses it
//! after the journal's erasure has released them.

mod boundary;
mod cbt;
mod journal_act;
#[cfg(test)]
mod journal_act_tests;
pub mod journal_analysis;
#[cfg(test)]
mod journal_analysis_tests;
pub use cbt::{CbtRequest, CbtResult};
/// Distinct Tauri state for the OpenAI connection.
pub struct OpenAi(pub Ai);
#[cfg(test)]
mod cbt_tests;
mod claude;
mod corrections;
#[cfg(test)]
mod evaluation;
mod evaluations;
pub mod http;
mod records;
mod settings;
#[cfg(test)]
mod tests;

use crate::{diagnostics, error::CommandError, keychain::SecretStore, paths};
use boundary::{Outcome, Requests, Token};
use chrono::{DateTime, Utc};
use claude::{DEFAULT_MODEL, MAX_MODEL_PAGES, ModelsPage};
pub use corrections::Correction;
use http::Transport;
use records::{Record, Surface};
use serde::{Deserialize, Serialize};
pub use settings::KeyCheck;
use settings::{AvailableModel, Settings};
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};
use zeroize::Zeroizing;

/// The only provider offered so far.
const PROVIDER: &str = "claude";

/// A model Settings offers: available to the key and tested.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferedModel {
    pub id: String,
    pub name: String,
}

/// What Settings shows, as `AiStatus` in `apps/desktop/src/api/types.ts`. Never the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStatus {
    pub provider: &'static str,
    /// A key is saved in macOS Keychain.
    pub key_saved: bool,
    pub check: KeyCheck,
    /// Tested models available to the key, from the last accepted check.
    pub models: Vec<OfferedModel>,
    pub selected_model: Option<String>,
    /// The chosen model is no longer available or tested: the person must choose again.
    pub model_unavailable: bool,
    /// AI actions can be offered: a key that was not rejected and a tested model chosen.
    pub ready: bool,
}

/// Where a correction request comes from. Only Today's writing so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CorrectionSurface {
    TodayWriting,
}

/// A correction request the person consented to, as `CorrectionRequest` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CorrectionRequest {
    pub surface: CorrectionSurface,
    /// The model the preview named; the request is refused if it is no longer the chosen one.
    pub model: String,
    /// The field's plain text, one segment per paragraph, list item or quote line, exactly as
    /// the preview showed it.
    pub segments: Vec<String>,
}

/// Checked corrections, as `CorrectionsResult` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrectionsResult {
    /// Identifies the request record, to count the corrections accepted when the review closes.
    pub request_id: String,
    pub corrections: Vec<Correction>,
}

/// Files of the AI settings in the application data folder.
struct Files {
    data_dir: PathBuf,
    settings: PathBuf,
    records: PathBuf,
}

/// The session: the stored settings and, once read or saved, the key.
struct Session {
    settings: Settings,
    key: Option<Zeroizing<String>>,
    /// Changes with every key change, so a check that started earlier is discarded.
    generation: u64,
    /// Changes only when request records are erased, so late operations cannot restore them.
    records_epoch: u64,
    /// The key was accepted by a check in this session; until then, a check runs before the
    /// first request.
    checked: bool,
}

/// Only local worksheet identities and input hashes; no answer text is retained.
type CompletedCbtInputs = HashMap<Option<String>, HashSet<(u8, u64)>>;

pub struct Ai {
    provider: &'static str,
    files: Files,
    keychain: Box<dyn SecretStore>,
    transport: Arc<dyn Transport>,
    /// IDs of the models that passed this provider/surface evaluation.
    tested: Vec<String>,
    /// Held through each Keychain change and the session change that follows it.
    changes: Mutex<()>,
    session: Mutex<Session>,
    requests: Requests,
    /// Makes request IDs unique within the session.
    request_count: AtomicU64,
    completed_cbt: Mutex<CompletedCbtInputs>,
    analysis: Mutex<Option<journal_analysis::Operation>>,
    completed_analyses: Mutex<HashSet<String>>,
    act_analysis_tested: bool,
    analysis_tested: bool,
}

/// What a key check found.
enum Checked {
    Accepted(Vec<AvailableModel>),
    Rejected,
    Unreachable,
    Cancelled,
}

impl Ai {
    /// Reads the stored settings. Unreadable settings are recorded in diagnostics and AI stays
    /// off until a key is saved again, which replaces them.
    pub fn new(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
        tested: Vec<String>,
    ) -> Self {
        Self::with_provider(data_dir, keychain, transport, tested, "claude")
    }

    fn with_provider(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
        tested: Vec<String>,
        provider: &'static str,
    ) -> Self {
        let files = Files {
            data_dir: data_dir.to_owned(),
            settings: data_dir.join(if provider == "openai" {
                "ai-openai-settings.json"
            } else {
                "ai-settings.json"
            }),
            records: data_dir.join(if provider == "openai" {
                "ai-openai-requests.jsonl"
            } else {
                "ai-requests.jsonl"
            }),
        };
        let settings = Settings::load(&files.settings).unwrap_or_else(|_| {
            diagnostics::record("load AI settings", "storage");
            Settings::default()
        });
        Self {
            provider,
            files,
            keychain,
            transport,
            tested,
            changes: Mutex::new(()),
            session: Mutex::new(Session {
                settings,
                key: None,
                generation: 0,
                records_epoch: 0,
                checked: false,
            }),
            requests: Requests::default(),
            request_count: AtomicU64::new(0),
            completed_cbt: Mutex::new(HashMap::new()),
            analysis: Mutex::new(None),
            completed_analyses: Mutex::new(HashSet::new()),
            act_analysis_tested: journal_analysis::evaluated_act(),
            analysis_tested: journal_analysis::evaluated(),
        }
    }

    /// The app's own Ai: Claude over HTTPS, with the committed evaluation results.
    pub fn for_platform(data_dir: &Path, keychain: Box<dyn SecretStore>) -> Self {
        Self::new(
            data_dir,
            keychain,
            Arc::new(http::Https::new(http::CLAUDE_HOST)),
            evaluations::tested_models(
                evaluations::CLAUDE_RESULTS,
                evaluations::CORRECTIONS_PROMPT_VERSION,
                &evaluations::case_ids(evaluations::CORRECTION_CASES),
            ),
        )
    }

    pub fn openai_for_platform(data_dir: &Path, keychain: Box<dyn SecretStore>) -> OpenAi {
        OpenAi(Self::with_provider(
            data_dir,
            keychain,
            Arc::new(http::Https::new("api.openai.com")),
            cbt::tested_models(),
            "openai",
        ))
    }

    /// Debug smoke dependency injection; production evaluation and consent boundaries remain.
    #[cfg(debug_assertions)]
    pub(crate) fn openai_for_smoke(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
    ) -> OpenAi {
        OpenAi(Self::with_provider(
            data_dir,
            keychain,
            transport,
            cbt::tested_models(),
            "openai",
        ))
    }

    fn current_status(&self, settings: &Settings) -> AiStatus {
        let mut current = status(settings, &self.tested);
        current.provider = self.provider;
        current
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changes(&self) -> MutexGuard<'_, ()> {
        self.changes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn status(&self) -> AiStatus {
        self.current_status(&self.session().settings)
    }

    /// Saves `key` in Keychain, replacing any earlier one, then checks it without journal
    /// content. A key the provider rejects stays saved, reported as not accepted, until it is
    /// replaced or removed; an unreachable provider leaves it to be checked again.
    pub fn save_key(
        &self,
        key: Zeroizing<String>,
        now: DateTime<Utc>,
    ) -> Result<AiStatus, CommandError> {
        let key = claude::normalise_key(&key).ok_or_else(CommandError::ai_key_format)?;
        self.cancel();
        let token = self.requests.token();
        let generation = {
            let _changing = self.changes();
            if self.keychain.store(&key).is_err() {
                diagnostics::record("store AI key", "aiKeychain");
                return Err(CommandError::ai_keychain());
            }
            let mut session = self.session();
            session.generation = session.generation.wrapping_add(1);
            self.reset_repetition();
            session.checked = false;
            session.key = Some(key.clone());
            session.settings.key_saved = true;
            session.settings.check = KeyCheck::NotChecked;
            session.settings.available.clear();
            self.persist(&session.settings);
            session.generation
        };
        self.check_with(&key, generation, token, now)?;
        Ok(self.status())
    }

    /// Checks the saved key again, for example after the provider could not be reached.
    pub fn check_key(&self, now: DateTime<Utc>) -> Result<AiStatus, CommandError> {
        let token = self.requests.token();
        let (key, generation) = self.saved_key()?;
        self.check_with(&key, generation, token, now)?;
        Ok(self.status())
    }

    /// Deletes the key from Keychain and forgets the AI settings; journal content is unchanged.
    /// A request in progress is cancelled first.
    pub fn remove_key(&self) -> Result<AiStatus, CommandError> {
        self.cancel();
        let _changing = self.changes();
        if self.keychain.delete().is_err() {
            diagnostics::record("remove AI key", "aiKeychain");
            return Err(CommandError::ai_keychain());
        }
        let mut session = self.session();
        session.generation = session.generation.wrapping_add(1);
        self.reset_repetition();
        session.checked = false;
        session.key = None;
        session.settings = Settings::default();
        self.persist(&session.settings);
        Ok(self.current_status(&session.settings))
    }

    /// Chooses one of the offered models.
    pub fn select_model(&self, model: &str) -> Result<AiStatus, CommandError> {
        self.cancel();
        let mut session = self.session();
        let offered = self.current_status(&session.settings).models;
        if !offered.iter().any(|offered| offered.id == model) {
            return Err(CommandError::ai_model());
        }
        session.settings.model = Some(model.to_owned());
        self.persist(&session.settings);
        Ok(self.current_status(&session.settings))
    }

    /// Sends one field for corrections, after the person's consent to exactly this request.
    ///
    /// Nothing is sent unless a key and a tested model are ready and the model is the one the
    /// preview named. The key is checked again once per session, and whenever the last check
    /// could not reach the provider; a model no longer offered after that check stops the
    /// request. A field whose request could exceed the model's context is refused before
    /// sending. Every outcome is recorded as metadata; the text and the answer are not kept.
    pub fn request_corrections(
        &self,
        request: CorrectionRequest,
        now: DateTime<Utc>,
    ) -> Result<CorrectionsResult, CommandError> {
        if request
            .segments
            .iter()
            .all(|segment| segment.trim().is_empty())
        {
            return Ok(CorrectionsResult {
                request_id: String::new(),
                corrections: Vec::new(),
            });
        }
        let records_epoch = self.session().records_epoch;
        let token = self.requests.token();
        let (key, generation) = self.saved_key()?;
        self.ensure_current(generation, token)?;
        let needs_check = {
            let session = self.session();
            let current = self.current_status(&session.settings);
            if current.model_unavailable {
                return Err(CommandError::ai_model_unavailable());
            }
            if !current.ready || current.selected_model.as_deref() != Some(request.model.as_str()) {
                return Err(CommandError::ai_not_ready());
            }
            !session.checked || session.settings.check != KeyCheck::Accepted
        };
        if needs_check {
            self.check_with(&key, generation, token, now)?;
            let session = self.session();
            match session.settings.check {
                KeyCheck::Accepted => {}
                KeyCheck::Rejected => return Err(CommandError::ai_key_rejected()),
                KeyCheck::Unreachable | KeyCheck::NotChecked => {
                    return Err(CommandError::ai_unavailable());
                }
            }
            if !self.current_status(&session.settings).ready {
                return Err(CommandError::ai_model_unavailable());
            }
        }
        self.ensure_current(generation, token)?;
        let context = self
            .session()
            .settings
            .available
            .iter()
            .find(|model| model.id == request.model)
            .and_then(|model| model.max_input_tokens);
        let body = corrections::request_body(&request.model, &request.segments);
        if context.is_some_and(|limit| corrections::upper_bound_tokens(&body) > limit) {
            return Err(CommandError::ai_too_long());
        }

        let id = format!(
            "{:x}-{:x}",
            now.timestamp_micros(),
            self.request_count.fetch_add(1, Ordering::Relaxed)
        );
        let outcome = self.requests.run_with(
            token,
            Arc::clone(&self.transport),
            corrections::request(&key, body),
        );
        let mut result = match outcome {
            Outcome::Answered(response) => {
                corrections::read(&response, &request.segments).map_err(|failure| match failure {
                    corrections::Failure::KeyRejected => records::Outcome::KeyRejected,
                    corrections::Failure::RequestFailed => records::Outcome::RequestFailed,
                    corrections::Failure::Unavailable => records::Outcome::Unreachable,
                    corrections::Failure::Refused => records::Outcome::Refused,
                    corrections::Failure::InvalidOutput => records::Outcome::InvalidOutput,
                })
            }
            Outcome::Unreachable => Err(records::Outcome::Unreachable),
            Outcome::TimedOut => Err(records::Outcome::TimedOut),
            Outcome::Cancelled => Err(records::Outcome::Cancelled),
        };
        if self.ensure_current(generation, token).is_err() {
            result = Err(records::Outcome::Cancelled);
        }
        let (outcome, offered) = match &result {
            Ok(corrections) => (
                records::Outcome::Completed,
                Some(u32::try_from(corrections.len()).unwrap_or(u32::MAX)),
            ),
            Err(outcome) => (*outcome, None),
        };
        self.record(
            records_epoch,
            Record {
                id: Some(id.clone()),
                surface: Surface::TodayWriting,
                provider: self.provider.to_owned(),
                model: Some(request.model.clone()),
                prompt_version: Some(corrections::PROMPT_VERSION.to_owned()),
                schema_version: None,
                started_at: now.timestamp(),
                ended_at: Utc::now().timestamp().max(now.timestamp()),
                outcome,
                corrections_offered: offered,
                corrections_accepted: offered.map(|_| 0),
            },
        );
        if result == Err(records::Outcome::KeyRejected) {
            let mut session = self.session();
            if session.generation == generation {
                session.settings.check = KeyCheck::Rejected;
                self.persist(&session.settings);
            }
        }
        self.ensure_current(generation, token)?;
        match result {
            Ok(corrections) => Ok(CorrectionsResult {
                request_id: id,
                corrections,
            }),
            Err(outcome) => Err(match outcome {
                records::Outcome::KeyRejected => CommandError::ai_key_rejected(),
                records::Outcome::RequestFailed => CommandError::ai_request_failed(),
                records::Outcome::Refused => CommandError::ai_refused(),
                records::Outcome::InvalidOutput => CommandError::ai_invalid_output(),
                records::Outcome::TimedOut => CommandError::ai_timed_out(),
                records::Outcome::Cancelled => CommandError::ai_cancelled(),
                records::Outcome::Unreachable | records::Outcome::Completed => {
                    CommandError::ai_unavailable()
                }
            }),
        }
    }

    /// One current answer, exactly as consented to. This method has no journal access.
    pub fn request_cbt(
        &self,
        request: CbtRequest,
        now: DateTime<Utc>,
    ) -> Result<CbtResult, CommandError> {
        use std::hash::{Hash, Hasher};
        let records_epoch = self.session().records_epoch;
        let token = self.requests.token();
        if self.provider != "openai" || request.model != cbt::MODEL {
            return Err(CommandError::ai_model());
        }
        let body = cbt::body(&request)?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        request.text.hash(&mut hasher);
        let fingerprint = (request.step, hasher.finish());
        if self
            .completed_cbt
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&request.reflection_id)
            .is_some_and(|seen| seen.contains(&fingerprint))
        {
            return Err(CommandError::ai_repeated());
        }
        let (key, generation) = self.saved_key()?;
        self.ensure_current(generation, token)?;
        {
            let session = self.session();
            let status = self.current_status(&session.settings);
            if !status.ready || status.selected_model.as_deref() != Some(&request.model) {
                return Err(CommandError::ai_not_ready());
            }
        }
        let needs_check = {
            let session = self.session();
            !session.checked || session.settings.check != KeyCheck::Accepted
        };
        if needs_check {
            self.check_with(&key, generation, token, now)?;
        }
        self.ensure_current(generation, token)?;
        {
            let session = self.session();
            if session.generation != generation {
                return Err(CommandError::ai_cancelled());
            }
            if session.settings.check != KeyCheck::Accepted {
                return Err(if session.settings.check == KeyCheck::Rejected {
                    CommandError::ai_key_rejected()
                } else {
                    CommandError::ai_unavailable()
                });
            }
            if !self.current_status(&session.settings).ready {
                return Err(CommandError::ai_not_ready());
            }
        }
        let mut result = match self.requests.run_with(
            token,
            Arc::clone(&self.transport),
            cbt::request(&key, body),
        ) {
            Outcome::Answered(response) => cbt::read(&response, &request.text),
            Outcome::Unreachable => Err(CommandError::ai_unavailable()),
            Outcome::TimedOut => Err(CommandError::ai_timed_out()),
            Outcome::Cancelled => Err(CommandError::ai_cancelled()),
        };
        if self.ensure_current(generation, token).is_err() {
            result = Err(CommandError::ai_cancelled());
        }
        let outcome = match &result {
            Ok(_) => records::Outcome::Completed,
            Err(error) => match error.code {
                "aiKeyRejected" => records::Outcome::KeyRejected,
                "aiRefused" => records::Outcome::Refused,
                "aiInvalidOutput" => records::Outcome::InvalidOutput,
                "aiCancelled" => records::Outcome::Cancelled,
                "aiTimedOut" => records::Outcome::TimedOut,
                "aiRequestFailed" => records::Outcome::RequestFailed,
                _ => records::Outcome::Unreachable,
            },
        };
        self.record(
            records_epoch,
            Record {
                id: None,
                surface: Surface::CbtSuggestions,
                provider: self.provider.into(),
                model: Some(request.model),
                prompt_version: Some(cbt::PROMPT_VERSION.into()),
                schema_version: None,
                started_at: now.timestamp(),
                ended_at: Utc::now().timestamp().max(now.timestamp()),
                outcome,
                corrections_offered: None,
                corrections_accepted: None,
            },
        );
        self.ensure_current(generation, token)?;
        let mut session = self.session();
        if outcome == records::Outcome::KeyRejected {
            session.settings.check = KeyCheck::Rejected;
            self.persist(&session.settings);
        }
        if result.is_ok() {
            self.completed_cbt
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(request.reflection_id)
                .or_default()
                .insert(fingerprint);
        }
        result
    }

    /// Records how many corrections of a request the person accepted, once the review closes.
    pub fn finish_corrections(&self, request_id: &str, accepted: u32) {
        if request_id.is_empty() {
            return;
        }
        // Erasure and every metadata publication share this lock, including review counts.
        let _session = self.session();
        let stored = records::set_accepted(&self.files.records, request_id, accepted);
        if stored.is_err() {
            diagnostics::record("store AI request record", "storage");
        }
    }

    /// Cancels the request in progress; its result, if any, is never applied.
    pub fn cancel(&self) {
        self.requests.cancel();
        *self.analysis.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Erases the key from Keychain, the AI settings and the request records. Every step runs;
    /// a Keychain failure is reported first, then a file that could not be removed.
    pub fn erase(&self) -> Result<(), CommandError> {
        self.cancel();
        let _changing = self.changes();
        let keychain = self.keychain.delete();
        let mut session = self.session();
        session.generation = session.generation.wrapping_add(1);
        session.records_epoch = session.records_epoch.wrapping_add(1);
        self.reset_repetition();
        session.key = None;
        session.checked = false;
        session.settings = Settings::default();
        let settings = remove_if_present(&self.files.settings);
        let records = remove_if_present(&self.files.records);
        if keychain.is_err() {
            diagnostics::record("erase AI key", "aiKeychain");
            return Err(CommandError::ai_keychain());
        }
        if settings.is_err() || records.is_err() {
            diagnostics::record("erase AI settings", "storage");
            return Err(CommandError::from(journal_core::Error::Storage));
        }
        Ok(())
    }

    /// The saved key, read from Keychain once per session, with the current generation.
    fn saved_key(&self) -> Result<(Zeroizing<String>, u64), CommandError> {
        {
            let session = self.session();
            if !session.settings.key_saved {
                return Err(CommandError::ai_no_key());
            }
            if let Some(key) = &session.key {
                return Ok((key.clone(), session.generation));
            }
        }
        let _changing = self.changes();
        let read = self.keychain.read();
        let mut session = self.session();
        match read {
            Ok(Some(key)) => {
                session.key = Some(key.clone());
                Ok((key, session.generation))
            }
            // Removed outside the app, for example in Keychain Access.
            Ok(None) => {
                session.generation = session.generation.wrapping_add(1);
                session.settings = Settings::default();
                self.persist(&session.settings);
                Err(CommandError::ai_no_key())
            }
            Err(_) => {
                diagnostics::record("read AI key", "aiKeychain");
                Err(CommandError::ai_keychain())
            }
        }
    }

    fn reset_repetition(&self) {
        self.completed_cbt
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        self.completed_analyses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    fn ensure_current(&self, generation: u64, token: Token) -> Result<(), CommandError> {
        if self.session().generation != generation || !self.requests.is_current(token) {
            Err(CommandError::ai_cancelled())
        } else {
            Ok(())
        }
    }

    /// Checks `key` and applies the result, unless the key changed or the operation was cancelled.
    fn check_with(
        &self,
        key: &Zeroizing<String>,
        generation: u64,
        token: Token,
        now: DateTime<Utc>,
    ) -> Result<(), CommandError> {
        let records_epoch = self.session().records_epoch;
        self.ensure_current(generation, token)?;
        let mut checked = self.list_models(key, token);
        if self.ensure_current(generation, token).is_err() {
            checked = Checked::Cancelled;
        }
        self.record(
            records_epoch,
            Record {
                id: None,
                surface: Surface::KeyCheck,
                provider: self.provider.to_owned(),
                model: None,
                prompt_version: None,
                schema_version: None,
                started_at: now.timestamp(),
                ended_at: Utc::now().timestamp().max(now.timestamp()),
                outcome: match &checked {
                    Checked::Accepted(_) => records::Outcome::Completed,
                    Checked::Rejected => records::Outcome::KeyRejected,
                    Checked::Unreachable => records::Outcome::Unreachable,
                    Checked::Cancelled => records::Outcome::Cancelled,
                },
                corrections_offered: None,
                corrections_accepted: None,
            },
        );
        let mut session = self.session();
        if session.generation != generation || !self.requests.is_current(token) {
            return Err(CommandError::ai_cancelled());
        }
        session.checked = matches!(checked, Checked::Accepted(_));
        match checked {
            Checked::Accepted(available) => {
                session.checked = true;
                let settings = &mut session.settings;
                settings.check = KeyCheck::Accepted;
                settings.available = available;
                let offered = self.current_status(settings).models;
                let default = if self.provider == "openai" {
                    cbt::MODEL
                } else {
                    DEFAULT_MODEL
                };
                if settings.model.is_none() && offered.iter().any(|m| m.id == default) {
                    settings.model = Some(default.to_owned());
                }
            }
            Checked::Rejected => session.settings.check = KeyCheck::Rejected,
            Checked::Unreachable => session.settings.check = KeyCheck::Unreachable,
            Checked::Cancelled => return Err(CommandError::ai_cancelled()),
        }
        self.persist(&session.settings);
        Ok(())
    }

    /// Lists the models available to `key`, following the listing's pages.
    fn list_models(&self, key: &Zeroizing<String>, token: Token) -> Checked {
        let mut models = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_MODEL_PAGES {
            let request = if self.provider == "openai" {
                cbt::models_request(key)
            } else {
                claude::models_request(key, after.as_deref())
            };
            let response = match self
                .requests
                .run_with(token, Arc::clone(&self.transport), request)
            {
                Outcome::Answered(response) => response,
                Outcome::Unreachable | Outcome::TimedOut => return Checked::Unreachable,
                Outcome::Cancelled => return Checked::Cancelled,
            };
            match if self.provider == "openai" {
                cbt::read_models(&response)
            } else {
                claude::read_models(&response)
            } {
                ModelsPage::Listed { models: page, next } => {
                    models.extend(page);
                    match next {
                        Some(next) => after = Some(next),
                        None => break,
                    }
                }
                ModelsPage::Rejected => return Checked::Rejected,
                ModelsPage::Unavailable => return Checked::Unreachable,
            }
        }
        Checked::Accepted(models)
    }

    /// Stores the settings; a failure is recorded in diagnostics and the session goes on.
    fn persist(&self, settings: &Settings) {
        let stored = paths::create_private_dir(&self.files.data_dir)
            .and_then(|()| settings.store(&self.files.settings));
        if stored.is_err() {
            diagnostics::record("store AI settings", "storage");
        }
    }

    fn record(&self, epoch: u64, record: Record) {
        paths::interruption_point();
        // Keep the check and append atomic with erasure. Ordinary cancellation and key changes
        // still keep their technical records; only whole-data erasure invalidates the epoch.
        let session = self.session();
        if session.records_epoch != epoch {
            return;
        }
        let stored = paths::create_private_dir(&self.files.data_dir)
            .and_then(|()| records::append(&self.files.records, &record));
        if stored.is_err() {
            diagnostics::record("store AI request record", "storage");
        }
    }
}

/// The status of `settings`, offering only tested models.
fn status(settings: &Settings, tested: &[String]) -> AiStatus {
    let usable = settings.key_saved && settings.check != KeyCheck::Rejected;
    let models: Vec<OfferedModel> = if usable {
        settings
            .available
            .iter()
            .filter(|model| tested.contains(&model.id))
            .map(|model| OfferedModel {
                id: model.id.clone(),
                name: model.name.clone(),
            })
            .collect()
    } else {
        Vec::new()
    };
    let chosen = settings
        .model
        .as_ref()
        .is_some_and(|model| models.iter().any(|offered| &offered.id == model));
    AiStatus {
        provider: PROVIDER,
        key_saved: settings.key_saved,
        check: settings.check,
        models,
        selected_model: settings.model.clone().filter(|_| settings.key_saved),
        model_unavailable: usable && settings.model.is_some() && !chosen,
        ready: usable && chosen,
    }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}
