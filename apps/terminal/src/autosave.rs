//! When changes are saved, as on the desktop: after a short quiet moment, when the person
//! leaves, and on quit. A failed save keeps the changes and says why until a save succeeds; a new
//! change retries once the person pauses, except after a conflict, where saving again would meet
//! the same newer revision.

use chrono::{DateTime, TimeDelta, Utc};

/// Quiet time after the last edit before changes are saved.
pub const AUTOSAVE_DELAY: TimeDelta = TimeDelta::milliseconds(700);

/// Why changes could not be saved. They stay on screen in every case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFailure {
    /// Lists or quotations nested more deeply than the journal accepts.
    TooDeep,
    /// The saved entry changed or disappeared since it was opened.
    Conflict,
    /// The journal could not be written, for example on a full disk.
    Storage,
}

impl SaveFailure {
    /// What went wrong with the writing.
    pub fn message(self) -> &'static str {
        match self {
            Self::TooDeep => {
                "These lists or quotations are nested more deeply than your journal allows. Remove a level; your text is kept."
            }
            Self::Conflict => {
                "This entry changed since it was opened. Your text is kept; press Control-R to load the saved version instead."
            }
            Self::Storage => {
                "Your writing could not be saved. It is kept here; diary tries again when you save or leave."
            }
        }
    }

    /// What went wrong with the weekly notes, which are plain text.
    pub fn notes_message(self) -> &'static str {
        match self {
            Self::Conflict => {
                "These notes changed since they were opened. Press Control-S to keep your text, or Control-R to load the saved notes."
            }
            Self::TooDeep | Self::Storage => {
                "Your notes could not be saved. They are kept here; diary tries again when you save or leave."
            }
        }
    }

    /// What went wrong with the check-in answers, which are never nested.
    pub fn answers_message(self) -> &'static str {
        match self {
            Self::Conflict => {
                "This entry changed since it was opened. Your answers are kept; press Control-R to load the saved version instead."
            }
            Self::TooDeep | Self::Storage => {
                "Your answers could not be saved. They are kept here; diary tries again when you save or leave."
            }
        }
    }
}

/// The save state of changes typed on screen.
#[derive(Debug, Clone, Default)]
pub struct Autosave {
    last_edit: Option<DateTime<Utc>>,
    failure: Option<SaveFailure>,
    /// Whether something changed since the last failed save, so that a pause tries again.
    retry: bool,
}

impl Autosave {
    /// Records a change made at `now`.
    pub fn edited(&mut self, now: DateTime<Utc>) {
        self.last_edit = Some(now);
        self.retry = true;
    }

    /// Whether `dirty` changes should be saved now: the person stopped a moment ago. After a
    /// failure, only a new change or an explicit save tries again; after a conflict, only an
    /// explicit save.
    pub fn due(&self, dirty: bool, now: DateTime<Utc>) -> bool {
        let retry = match self.failure {
            None => true,
            Some(SaveFailure::Conflict) => false,
            Some(_) => self.retry,
        };
        retry
            && dirty
            && self
                .last_edit
                .is_some_and(|edited| now.signed_duration_since(edited) >= AUTOSAVE_DELAY)
    }

    pub fn failure(&self) -> Option<SaveFailure> {
        self.failure
    }

    pub fn mark_saved(&mut self) {
        self.failure = None;
        self.retry = false;
    }

    /// Records a failed save. Its reason stays shown until a save succeeds, as on the desktop.
    pub fn mark_failed(&mut self, failure: SaveFailure) {
        self.failure = Some(failure);
        self.retry = false;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{AUTOSAVE_DELAY, Autosave, SaveFailure};
    use chrono::{DateTime, Utc};

    fn now() -> DateTime<Utc> {
        "2026-12-04T09:00:00Z".parse().unwrap()
    }

    /// As on the desktop, a change after a failure retries quietly once the person pauses, and
    /// the failure stays on screen until a save succeeds.
    #[test]
    fn saving_is_due_after_a_quiet_moment_and_not_again_after_a_failure() {
        let mut autosave = Autosave::default();
        assert!(!autosave.due(true, now() + AUTOSAVE_DELAY));
        autosave.edited(now());
        assert!(!autosave.due(true, now()));
        assert!(!autosave.due(false, now() + AUTOSAVE_DELAY));
        assert!(autosave.due(true, now() + AUTOSAVE_DELAY));
        autosave.mark_failed(SaveFailure::Storage);
        assert!(!autosave.due(true, now() + AUTOSAVE_DELAY));
        autosave.edited(now());
        assert_eq!(autosave.failure(), Some(SaveFailure::Storage));
        assert!(autosave.due(true, now() + AUTOSAVE_DELAY));
        autosave.mark_saved();
        assert_eq!(autosave.failure(), None);
        autosave.mark_failed(SaveFailure::Conflict);
        autosave.edited(now());
        assert!(!autosave.due(true, now() + AUTOSAVE_DELAY));
    }
}
