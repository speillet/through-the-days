//! Device-local AI settings, kept in `ai-settings.json` in the application data folder.
//!
//! They record whether a key was saved in Keychain, the outcome of the last key check, the
//! models that check listed and the chosen model. They never hold the key, and they live outside
//! the journal, so backups and restores never carry them.

use journal_core::fs::write_file_atomically;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

/// The outcome of the last key check.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeyCheck {
    /// Not checked yet: the check runs before the first request.
    #[default]
    NotChecked,
    Accepted,
    /// The provider did not accept the key.
    Rejected,
    /// The provider could not be reached; the check runs again before the first request.
    Unreachable,
}

/// A model the key can use, as the provider listed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AvailableModel {
    pub id: String,
    /// English display name, such as "Claude Opus 5.5".
    pub name: String,
    /// The model's context window in tokens, when the provider gave it.
    #[serde(default)]
    pub max_input_tokens: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// A key for this provider was saved in Keychain on this Mac.
    pub key_saved: bool,
    pub check: KeyCheck,
    /// The models available to the key at the last accepted check.
    pub available: Vec<AvailableModel>,
    /// The model the person chose, or the default preselected for them.
    pub model: Option<String>,
    /// OpenAI corrections have their own choice. Older settings carry only the CBT choice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_model: Option<String>,
}

impl Settings {
    /// Reads the settings; a missing file is the default, AI off.
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn store(&self, path: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_file_atomically(path, &bytes)
    }
}
