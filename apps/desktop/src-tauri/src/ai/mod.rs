//! Optional AI assistance through a provider the person connects with their own key (D-018).
//! The first assistant is requested spelling, grammar and punctuation corrections (D-019).
//!
//! The key lives only in macOS Keychain and in this process while it runs: no command returns
//! it, and it is never written to the journal, backups, the settings file, the request records
//! or diagnostics. Requests go from here, never from the renderer, over HTTPS to the provider's
//! API host. Writing corrections and interpreting assistants have independent evaluations. Models
//! are offered only when available to the key and evaluated for that particular surface.
//!
//! Keychain and the network can both wait for a long time, so neither is used while the session
//! lock is held. A key change bumps a generation; a check that started before it never applies
//! its result. This state has its own locks and never takes those of `AppState` (`launch`,
//! `secrets`, `backup`, `core`): AI commands use only this state, and erasing app data uses it
//! after the journal's erasure has released them.

mod application;
mod boundary;
mod cbt;
mod journal_act;
#[cfg(test)]
mod journal_act_tests;
pub use application::{journal_analysis, journal_questions, semantic_topics};
#[cfg(test)]
mod journal_analysis_tests;
#[cfg(test)]
mod question_tests;
#[cfg(test)]
mod semantic_tests;
pub use cbt::{CbtRequest, CbtResult};
/// Distinct Tauri state for the OpenAI connection.
pub struct OpenAi(pub Ai);
/// Independent correction-only connection, never used for interpreting assistants.
pub struct OpenRouter(pub Ai);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Provider {
    Claude,
    OpenAi,
    OpenRouter,
}

impl Provider {
    fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::OpenAi => "openai",
            Self::OpenRouter => "openrouter",
        }
    }
}

#[cfg(test)]
mod cbt_tests;
mod claude;
mod corrections;
#[cfg(test)]
mod evaluation;
mod evaluations;
pub mod http;
mod openai_corrections;
#[cfg(test)]
mod openai_corrections_tests;
mod openrouter;
#[cfg(test)]
mod openrouter_tests;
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

/// The single authored field explicitly consented to for mechanical corrections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CorrectionSurface {
    TodayWriting,
    WeeklyNotes,
    CbtAnswer,
}

/// A correction request the person consented to, as `CorrectionRequest` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CorrectionRequest {
    pub surface: CorrectionSurface,
    /// The model the preview named; the request is refused if it is no longer the chosen one.
    pub model: String,
    /// Exact previewed text: journal textblocks, or one complete plain notes/worksheet-answer field.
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
pub(crate) struct Session {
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
    provider: Provider,
    files: Files,
    keychain: Box<dyn SecretStore>,
    transport: Arc<dyn Transport>,
    /// IDs of the models that passed this provider/surface evaluation.
    tested: Vec<String>,
    /// Independent mechanical-correction evidence; CBT evidence cannot authorise this surface.
    correction_models: Vec<String>,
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
    semantic: Mutex<Option<semantic_topics::Operation>>,
    semantic_tested: bool,
    question: Mutex<Option<journal_questions::Operation>>,
    question_tested: bool,
    completed_questions: Mutex<HashSet<String>>,
}

/// What a key check found.
enum Checked {
    Accepted(Vec<AvailableModel>),
    Rejected,
    Unreachable,
    Cancelled,
}

/// The status of `settings`, offering only tested models.
fn status(
    provider: &'static str,
    settings: &Settings,
    tested: &[String],
    selected: Option<&str>,
) -> AiStatus {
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
    let chosen = selected.is_some_and(|model| models.iter().any(|offered| offered.id == model));
    AiStatus {
        provider,
        key_saved: settings.key_saved,
        check: settings.check,
        models,
        selected_model: selected.filter(|_| settings.key_saved).map(str::to_owned),
        model_unavailable: usable && selected.is_some() && !chosen,
        ready: usable && chosen,
    }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}
