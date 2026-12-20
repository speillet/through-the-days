//! Shared reflection vocabulary, independent of either answer format.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CbtStatus {
    InProgress,
    Paused,
    Completed,
}
