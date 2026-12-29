//! cbt AI request application workflow.
use super::super::*;

impl Ai {
    /// One current answer, exactly as consented to. This method has no journal access.
    pub fn request_cbt(
        &self,
        request: CbtRequest,
        now: DateTime<Utc>,
    ) -> Result<CbtResult, CommandError> {
        use std::hash::{Hash, Hasher};
        let records_epoch = self.session().records_epoch;
        let token = self.requests.token();
        if self.provider != Provider::OpenAi || request.model != cbt::MODEL {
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
                provider: self.provider.id().into(),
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
}
