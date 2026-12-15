//! Local journal authority for Through the Days.
//!
//! Callers never issue SQL or coordinate partial saves: each operation validates its input,
//! commits a complete entry aggregate or nothing, and reports an [`Error`] whose English message
//! contains no journal text. Encrypted backups follow `docs/backup-format.md`.

mod domains;
mod error;
mod persistence;
mod preservation;
pub use domains::reading::memory::{
    MEMORY_BYTES, MEMORY_EXCERPT, MEMORY_FIELDS, MEMORY_METHOD, MEMORY_OFFSETS, MemoryCoverage,
    MemoryExcerpt, MemoryQuery, MemoryResult, MemorySourceRef,
};
pub use domains::reading::memory_cards::{MEMORY_CARD_METHOD, MemoryCard, MemoryCardView};
pub use domains::reading::topic_recall::{
    TopicRecallAnalysis, TopicRecallChoice, TopicRecallCoverage, TopicRecallExcerpt,
    TopicRecallQuery, TopicRecallReport, TopicRecallSource,
};

pub(crate) use domains::journal::{emotions, model, preferences};
pub(crate) use domains::practice::{
    action_plans, cbt, evidence as cbt_evidence, guided, hypotheses as cbt_hypotheses,
    paths as cbt_practice, sources as cbt_sources,
};
pub(crate) use domains::reading::{queries as reading, reviews};
pub(crate) use persistence::{schema, store};
pub(crate) use preservation::{files as fsutil, plan, recovery, registry};

pub use domains::exploration::keywords::{
    Keyword, KeywordCounts, KeywordDay, KeywordLibrary, KeywordMatch, KeywordMethod, KeywordReport,
    KeywordRequest, KeywordRun, KeywordSelection, KeywordSourceRevision, KeywordTagSuggestion,
};
pub use domains::exploration::tags::{
    KeywordTagProvenance, Tag, TagAnnotation, TagChange, TagKind, TagLibrary, TagOrigin, TagTarget,
};

pub use action_plans::{CbtActionPlan, CbtEffort, CbtOutcome, CbtPlanKind, CbtPlanTrashItem};
pub use cbt::{CbtAnswer, CbtSession, CbtStatus, CbtTrashItem, RetainedCbtPrompt};
pub use cbt_evidence::{CbtEvidence, CbtPlanSource, CbtWorksheetSource, GuidedSource};
pub use cbt_hypotheses::{
    CbtAnalysisApproach, CbtApproach, CbtCycle, CbtExercise, CbtHypothesis, CbtHypothesisKind,
    CbtHypothesisValidation, CbtQuote,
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

pub use domains::goals::calculation::{GoalPeriod, GoalReport};
pub use domains::goals::model::{
    Goal, GoalAudit, GoalChange, GoalColour, GoalDefinition, GoalEvent, GoalEventInput,
    GoalEventKind, GoalMode, GoalSurface, GoalUnit, GoalVisibility,
};

pub use domains::exploration::semantic::model::{
    SemanticFieldSelection, SemanticManifest, SemanticPassage, SemanticSelection, SemanticSource,
    SemanticSourceChoice,
};

pub use domains::exploration::semantic::model::{
    SemanticConfidence, SemanticMode, SemanticModelMatch, SemanticModelReply, SemanticRelation,
    SemanticReview,
};

pub use domains::exploration::semantic::retention::{
    SemanticCounts, SemanticMethod, SemanticReviewedMatch, SemanticRun, SemanticRunView,
};

pub use domains::exploration::semantic::model::{
    SEMANTIC_BYTES, SEMANTIC_CATALOGUE, SEMANTIC_DATES, SEMANTIC_FIELDS, SEMANTIC_PASSAGES,
};
pub use domains::reading::question_answers::{
    QuestionAnswer, QuestionAnswerView, QuestionMethod, QuestionRetention, QuestionReview,
    QuestionReviewedInterpretation, QuestionSourcePointer,
};
pub use domains::reading::questions::{
    QUESTION_CONTEXT_VERSION, QuestionInterpretation, QuestionKind, QuestionManifest, QuestionMode,
    QuestionModelReply, QuestionPassage,
};

pub use domains::reading::patterns::{
    PATTERN_METHOD, PATTERN_MINIMUM_DATES, PatternDifference, PatternGoalChoice, PatternGroup,
    PatternGrouping, PatternKeywordChoice, PatternKeywordCounts, PatternKeywordMeta,
    PatternKeywordSelection, PatternMetric, PatternOptions, PatternOutcomes, PatternRange,
    PatternReport, PatternRequest, PatternSelection, PatternSlot, PatternSource,
};
