//! Metadata-only records of AI requests, kept on this Mac in `ai-requests.jsonl`.
//!
//! One JSON line per request: what it was for, the provider and model, the prompt version, when
//! it started and ended, its outcome and how many corrections it offered and the person
//! accepted. Never the key, the text sent or the response. Only the latest [`RECORDS_KEPT`] are
//! kept. The file lives in the application data folder, outside the journal, so backups never
//! carry it, and erasing app data removes it.

use journal_core::fs::write_file_atomically;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

/// Records kept; older ones are dropped as new ones are added.
pub const RECORDS_KEPT: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Surface {
    /// Checking a key by listing the models available to it.
    KeyCheck,
    /// Corrections of Today's writing.
    TodayWriting,
    /// Corrections of one weekly reflection's notes, without its generated summary or sources.
    WeeklyNotes,
    /// Corrections of one seven-stage thought-record answer.
    CbtAnswer,
    CbtSuggestions,
    CbtJournalAnalysis,
    ActJournalAnalysis,
    SemanticTopics,
    JournalQuestions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// The provider answered and the answer was used.
    Completed,
    /// The provider did not accept the key.
    KeyRejected,
    Unreachable,
    TimedOut,
    Cancelled,
    /// The provider refused the request as invalid.
    RequestFailed,
    /// The model declined the request.
    Refused,
    /// The answer could not be checked, so nothing was shown.
    InvalidOutput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    /// Identifies a correction request, so the corrections the person accepts can be counted
    /// once the review closes.
    #[serde(default)]
    pub id: Option<String>,
    pub surface: Surface,
    pub provider: String,
    pub model: Option<String>,
    pub prompt_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<String>,
    /// Unix seconds.
    pub started_at: i64,
    pub ended_at: i64,
    pub outcome: Outcome,
    pub corrections_offered: Option<u32>,
    pub corrections_accepted: Option<u32>,
}

/// Adds `record`, keeping the latest [`RECORDS_KEPT`]. Lines that cannot be read are dropped.
pub fn append(path: &Path, record: &Record) -> io::Result<()> {
    let mut records = read(path)?;
    records.push(record.clone());
    write(path, &records)
}

/// Records how many corrections of the request `id` the person accepted. A request that is no
/// longer kept is left alone.
pub fn set_accepted(path: &Path, id: &str, accepted: u32) -> io::Result<()> {
    let mut records = read(path)?;
    let Some(record) = records
        .iter_mut()
        .rev()
        .find(|record| record.id.as_deref() == Some(id))
    else {
        return Ok(());
    };
    record.corrections_accepted = Some(accepted.min(record.corrections_offered.unwrap_or(0)));
    write(path, &records)
}

fn write(path: &Path, records: &[Record]) -> io::Result<()> {
    let skip = records.len().saturating_sub(RECORDS_KEPT);
    let mut bytes = Vec::new();
    for record in &records[skip..] {
        serde_json::to_writer(&mut bytes, record).map_err(io::Error::other)?;
        bytes.push(b'\n');
    }
    write_file_atomically(path, &bytes)
}

/// The kept records, oldest first; a missing file has none.
pub fn read(path: &Path) -> io::Result<Vec<Record>> {
    match fs::read(path) {
        Ok(bytes) => Ok(bytes
            .split(|byte| *byte == b'\n')
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}
