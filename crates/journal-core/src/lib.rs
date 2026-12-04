//! Local journal authority for Through the Days.
//!
//! Callers never issue SQL or coordinate partial saves: each operation validates its input,
//! commits a complete entry aggregate or nothing, and reports an [`Error`] whose English message
//! contains no journal text. Encrypted backups follow `docs/backup-format.md`.

mod action_plans;
mod cbt;
mod cbt_evidence;
mod cbt_hypotheses;
mod cbt_practice;
mod cbt_sources;
mod emotions;
mod error;
mod fsutil;
mod guided;
mod model;
mod plan;
mod preferences;
mod reading;
mod recovery;
mod registry;
mod reviews;
mod schema;
mod store;

pub use action_plans::{CbtActionPlan, CbtEffort, CbtOutcome, CbtPlanKind, CbtPlanTrashItem};
pub use cbt::{CbtAnswer, CbtSession, CbtStatus, CbtTrashItem, RetainedCbtPrompt};
pub use cbt_evidence::{CbtEvidence, CbtPlanSource, CbtWorksheetSource, GuidedSource};
pub use cbt_hypotheses::{
    CbtAnalysisApproach, CbtApproach, CbtCycle, CbtExercise, CbtHypothesis, CbtHypothesisKind,
    CbtQuote,
};
pub use cbt_practice::{
    CbtPractice, CbtPracticeAttempt, CbtPracticeCreated, CbtPracticeStart, CbtPracticeStatus,
    CbtPracticeTrash, CbtRetainedAnalysis, CbtRetainedSource, CbtTargetOrigin,
};
pub use cbt_sources::{
    CBT_SOURCE_BYTES, CBT_SOURCE_DAYS, CbtJournalSource, CbtRemoteSource, CbtSourceField,
    CbtSourceManifest, CbtSourceSelection,
};
pub use emotions::{Emotion, EmotionFamily, EmotionVocabulary, emotion_vocabulary};
pub use error::Error;
pub use guided::{
    GuidedCatalog, GuidedExercise, GuidedStep, GuidedTemplate, GuidedTrashItem, guided_catalog,
};
pub use model::{Action, Depth, Entry, Reflection, Slot, Win, document_text};
pub use plan::{BackupPlan, DailyBackup};
pub use preferences::Preferences;
pub use reading::{
    DayObservations, Measure, Observation, ReadingReport, ScoreMetric, SearchRequest,
};
pub use recovery::{
    BackupInfo, BackupSnapshot, probe_backup_folder, validate_passphrase, verify_backup,
};
pub use registry::{BackupRecord, list_backups};
pub use reviews::{Milestone, WeeklyReview};
pub use schema::schema_version;
pub use store::{Journal, TrashItem, erase_journal_files};

/// File helpers that the desktop shell shares with this crate, so the files it keeps in the
/// application data folder are written the same way as the journal's own.
pub mod fs {
    pub use crate::fsutil::{TEMPORARY_PREFIX, sync_directory, write_file_atomically};
}
