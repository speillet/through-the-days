//! Shared AI session, generation, persistence and request-record coordination.
use super::super::*;

impl Ai {
    pub(crate) fn current_status(&self, settings: &Settings) -> AiStatus {
        status(
            self.provider.id(),
            settings,
            &self.tested,
            settings.model.as_deref(),
        )
    }

    pub(crate) fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn changes(&self) -> MutexGuard<'_, ()> {
        self.changes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cancels the request in progress; its result, if any, is never applied.
    pub fn cancel(&self) {
        self.requests.cancel();
        *self.semantic.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *self.question.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *self.analysis.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// The saved key, read from Keychain once per session, with the current generation.
    pub(crate) fn saved_key(&self) -> Result<(Zeroizing<String>, u64), CommandError> {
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

    pub(crate) fn reset_repetition(&self) {
        self.completed_questions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        self.completed_cbt
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        self.completed_analyses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    pub(crate) fn ensure_current(&self, generation: u64, token: Token) -> Result<(), CommandError> {
        if self.session().generation != generation || !self.requests.is_current(token) {
            Err(CommandError::ai_cancelled())
        } else {
            Ok(())
        }
    }

    /// Stores the settings; a failure is recorded in diagnostics and the session goes on.
    pub(crate) fn persist(&self, settings: &Settings) {
        let stored = paths::create_private_dir(&self.files.data_dir)
            .and_then(|()| settings.store(&self.files.settings));
        if stored.is_err() {
            diagnostics::record("store AI settings", "storage");
        }
    }

    pub(crate) fn record(&self, epoch: u64, record: Record) {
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
