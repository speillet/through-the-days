//! corrections AI request application workflow.
use super::super::*;

impl Ai {
    pub(super) fn current_corrections_status(&self, settings: &Settings) -> AiStatus {
        if self.provider != Provider::OpenAi {
            return self.current_status(settings);
        }
        status(
            self.provider.id(),
            settings,
            &self.correction_models,
            settings.correction_model.as_deref(),
        )
    }

    pub fn correction_status(&self) -> AiStatus {
        self.current_corrections_status(&self.session().settings)
    }

    pub fn select_correction_model(&self, model: &str) -> Result<AiStatus, CommandError> {
        if self.provider != Provider::OpenAi {
            return self.select_model(model);
        }
        self.cancel();
        let mut session = self.session();
        let offered = self.current_corrections_status(&session.settings).models;
        if !offered.iter().any(|offered| offered.id == model) {
            return Err(CommandError::ai_model());
        }
        session.settings.correction_model = Some(model.to_owned());
        self.persist(&session.settings);
        Ok(self.current_corrections_status(&session.settings))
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
            let current = self.current_corrections_status(&session.settings);
            if current.model_unavailable
                || (current.check == KeyCheck::Accepted && current.models.is_empty())
            {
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
            let current = self.current_corrections_status(&session.settings);
            if !current.ready || current.selected_model.as_deref() != Some(request.model.as_str()) {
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
        let body = match self.provider {
            Provider::OpenAi => openai_corrections::body(&request.model, &request.segments),
            Provider::OpenRouter => openrouter::body(&request.model, &request.segments)
                .ok_or_else(CommandError::ai_model_unavailable)?,
            Provider::Claude => corrections::request_body(&request.model, &request.segments),
        };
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
            match self.provider {
                Provider::OpenAi => openai_corrections::request(&key, body),
                Provider::OpenRouter => openrouter::request(&key, body),
                Provider::Claude => corrections::request(&key, body),
            },
        );
        let mut result = match outcome {
            Outcome::Answered(response) => match self.provider {
                Provider::OpenAi => openai_corrections::read(&response, &request.segments),
                Provider::OpenRouter => {
                    openrouter::read(&response, &request.model, &request.segments)
                }
                Provider::Claude => corrections::read(&response, &request.segments),
            }
            .map_err(|failure| match failure {
                corrections::Failure::KeyRejected => records::Outcome::KeyRejected,
                corrections::Failure::RequestFailed => records::Outcome::RequestFailed,
                corrections::Failure::Unavailable => records::Outcome::Unreachable,
                corrections::Failure::Refused => records::Outcome::Refused,
                corrections::Failure::InvalidOutput => records::Outcome::InvalidOutput,
            }),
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
                surface: match request.surface {
                    CorrectionSurface::TodayWriting => Surface::TodayWriting,
                    CorrectionSurface::WeeklyNotes => Surface::WeeklyNotes,
                    CorrectionSurface::CbtAnswer => Surface::CbtAnswer,
                },
                provider: self.provider.id().to_owned(),
                model: Some(request.model.clone()),
                prompt_version: Some(corrections::PROMPT_VERSION.to_owned()),
                schema_version: (self.provider != Provider::Claude)
                    .then(|| corrections::SCHEMA_VERSION.into()),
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
}
