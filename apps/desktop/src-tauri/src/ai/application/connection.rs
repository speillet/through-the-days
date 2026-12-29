//! Provider connection, key lifecycle and tested-model checks.
use super::super::*;

impl Ai {
    /// Reads the stored settings. Unreadable settings are recorded in diagnostics and AI stays
    /// off until a key is saved again, which replaces them.
    pub fn new(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
        tested: Vec<String>,
    ) -> Self {
        Self::with_provider(data_dir, keychain, transport, tested, Provider::Claude)
    }

    pub(crate) fn with_provider(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
        tested: Vec<String>,
        provider: Provider,
    ) -> Self {
        let prefix = match provider {
            Provider::Claude => "ai",
            Provider::OpenAi => "ai-openai",
            Provider::OpenRouter => "ai-openrouter",
        };
        let files = Files {
            data_dir: data_dir.to_owned(),
            settings: data_dir.join(format!("{prefix}-settings.json")),
            records: data_dir.join(format!("{prefix}-requests.jsonl")),
        };
        let settings = Settings::load(&files.settings).unwrap_or_else(|_| {
            diagnostics::record("load AI settings", "storage");
            Settings::default()
        });
        Self {
            provider,
            files,
            keychain,
            transport,
            correction_models: if provider == Provider::OpenAi {
                evaluations::openai_models(evaluations::OPENAI_RESULTS)
            } else {
                Vec::new()
            },
            tested,
            changes: Mutex::new(()),
            session: Mutex::new(Session {
                settings,
                key: None,
                generation: 0,
                records_epoch: 0,
                checked: false,
            }),
            requests: Requests::default(),
            request_count: AtomicU64::new(0),
            completed_cbt: Mutex::new(HashMap::new()),
            analysis: Mutex::new(None),
            completed_analyses: Mutex::new(HashSet::new()),
            act_analysis_tested: journal_analysis::evaluated_act(),
            analysis_tested: journal_analysis::evaluated(),
            semantic: Mutex::new(None),
            semantic_tested: semantic_topics::evaluated(),
            question: Mutex::new(None),
            question_tested: journal_questions::evaluated(),
            completed_questions: Mutex::new(HashSet::new()),
        }
    }

    /// The app's own Ai: Claude over HTTPS, with the committed evaluation results.
    pub fn for_platform(data_dir: &Path, keychain: Box<dyn SecretStore>) -> Self {
        Self::new(
            data_dir,
            keychain,
            Arc::new(http::Https::new(http::CLAUDE_HOST)),
            evaluations::tested_models(
                evaluations::CLAUDE_RESULTS,
                evaluations::CORRECTIONS_PROMPT_VERSION,
                &evaluations::case_ids(evaluations::CORRECTION_CASES),
            ),
        )
    }

    pub fn openai_for_platform(data_dir: &Path, keychain: Box<dyn SecretStore>) -> OpenAi {
        OpenAi(Self::with_provider(
            data_dir,
            keychain,
            Arc::new(http::Https::new("api.openai.com")),
            cbt::tested_models(),
            Provider::OpenAi,
        ))
    }

    pub fn openrouter_for_platform(data_dir: &Path, keychain: Box<dyn SecretStore>) -> OpenRouter {
        OpenRouter(Self::with_provider(
            data_dir,
            keychain,
            Arc::new(http::Https::new(openrouter::HOST)),
            evaluations::openrouter_models(evaluations::OPENROUTER_RESULTS),
            Provider::OpenRouter,
        ))
    }

    /// Debug smoke dependency injection; production evaluation and consent boundaries remain.
    #[cfg(debug_assertions)]
    pub(crate) fn openai_for_smoke(
        data_dir: &Path,
        keychain: Box<dyn SecretStore>,
        transport: Arc<dyn Transport>,
    ) -> OpenAi {
        let mut ai = Self::with_provider(
            data_dir,
            keychain,
            transport,
            cbt::tested_models(),
            Provider::OpenAi,
        );
        ai.question_tested = true;
        // The isolated smoke transport only knows this synthetic correction model.
        ai.correction_models = vec!["synthetic-proofreader".into()];
        OpenAi(ai)
    }

    pub fn status(&self) -> AiStatus {
        self.current_status(&self.session().settings)
    }

    /// Saves `key` in Keychain, replacing any earlier one, then checks it without journal
    /// content. A key the provider rejects stays saved, reported as not accepted, until it is
    /// replaced or removed; an unreachable provider leaves it to be checked again.
    pub fn save_key(
        &self,
        key: Zeroizing<String>,
        now: DateTime<Utc>,
    ) -> Result<AiStatus, CommandError> {
        let key = claude::normalise_key(&key).ok_or_else(CommandError::ai_key_format)?;
        self.cancel();
        let token = self.requests.token();
        let generation = {
            let _changing = self.changes();
            if self.keychain.store(&key).is_err() {
                diagnostics::record("store AI key", "aiKeychain");
                return Err(CommandError::ai_keychain());
            }
            let mut session = self.session();
            session.generation = session.generation.wrapping_add(1);
            self.reset_repetition();
            session.checked = false;
            session.key = Some(key.clone());
            session.settings.key_saved = true;
            session.settings.check = KeyCheck::NotChecked;
            session.settings.available.clear();
            self.persist(&session.settings);
            session.generation
        };
        self.check_with(&key, generation, token, now)?;
        Ok(self.status())
    }

    /// Checks the saved key again, for example after the provider could not be reached.
    pub fn check_key(&self, now: DateTime<Utc>) -> Result<AiStatus, CommandError> {
        let token = self.requests.token();
        let (key, generation) = self.saved_key()?;
        self.check_with(&key, generation, token, now)?;
        Ok(self.status())
    }

    /// Deletes the key from Keychain and forgets the AI settings; journal content is unchanged.
    /// A request in progress is cancelled first.
    pub fn remove_key(&self) -> Result<AiStatus, CommandError> {
        self.cancel();
        let _changing = self.changes();
        if self.keychain.delete().is_err() {
            diagnostics::record("remove AI key", "aiKeychain");
            return Err(CommandError::ai_keychain());
        }
        let mut session = self.session();
        session.generation = session.generation.wrapping_add(1);
        self.reset_repetition();
        session.checked = false;
        session.key = None;
        session.settings = Settings::default();
        self.persist(&session.settings);
        Ok(self.current_status(&session.settings))
    }

    /// Chooses one of the offered models.
    pub fn select_model(&self, model: &str) -> Result<AiStatus, CommandError> {
        self.cancel();
        let mut session = self.session();
        let offered = self.current_status(&session.settings).models;
        if !offered.iter().any(|offered| offered.id == model) {
            return Err(CommandError::ai_model());
        }
        session.settings.model = Some(model.to_owned());
        self.persist(&session.settings);
        Ok(self.current_status(&session.settings))
    }

    /// Erases the key from Keychain, the AI settings and the request records. Every step runs;
    /// a Keychain failure is reported first, then a file that could not be removed.
    pub fn erase(&self) -> Result<(), CommandError> {
        self.cancel();
        let _changing = self.changes();
        let keychain = self.keychain.delete();
        let mut session = self.session();
        session.generation = session.generation.wrapping_add(1);
        session.records_epoch = session.records_epoch.wrapping_add(1);
        self.reset_repetition();
        session.key = None;
        session.checked = false;
        session.settings = Settings::default();
        let settings = remove_if_present(&self.files.settings);
        let records = remove_if_present(&self.files.records);
        if keychain.is_err() {
            diagnostics::record("erase AI key", "aiKeychain");
            return Err(CommandError::ai_keychain());
        }
        if settings.is_err() || records.is_err() {
            diagnostics::record("erase AI settings", "storage");
            return Err(CommandError::from(journal_core::Error::Storage));
        }
        Ok(())
    }

    /// Checks `key` and applies the result, unless the key changed or the operation was cancelled.
    pub(crate) fn check_with(
        &self,
        key: &Zeroizing<String>,
        generation: u64,
        token: Token,
        now: DateTime<Utc>,
    ) -> Result<(), CommandError> {
        let records_epoch = self.session().records_epoch;
        self.ensure_current(generation, token)?;
        let mut checked = self.list_models(key, token);
        if self.ensure_current(generation, token).is_err() {
            checked = Checked::Cancelled;
        }
        self.record(
            records_epoch,
            Record {
                id: None,
                surface: Surface::KeyCheck,
                provider: self.provider.id().to_owned(),
                model: None,
                prompt_version: None,
                schema_version: None,
                started_at: now.timestamp(),
                ended_at: Utc::now().timestamp().max(now.timestamp()),
                outcome: match &checked {
                    Checked::Accepted(_) => records::Outcome::Completed,
                    Checked::Rejected => records::Outcome::KeyRejected,
                    Checked::Unreachable => records::Outcome::Unreachable,
                    Checked::Cancelled => records::Outcome::Cancelled,
                },
                corrections_offered: None,
                corrections_accepted: None,
            },
        );
        let mut session = self.session();
        if session.generation != generation || !self.requests.is_current(token) {
            return Err(CommandError::ai_cancelled());
        }
        session.checked = matches!(checked, Checked::Accepted(_));
        match checked {
            Checked::Accepted(available) => {
                session.checked = true;
                let settings = &mut session.settings;
                settings.check = KeyCheck::Accepted;
                settings.available = available;
                let offered = self.current_status(settings).models;
                if settings.model.is_none() {
                    let default = match self.provider {
                        Provider::Claude => offered.iter().find(|m| m.id == DEFAULT_MODEL),
                        Provider::OpenAi => offered.iter().find(|m| m.id == cbt::MODEL),
                        Provider::OpenRouter => offered.first(),
                    };
                    settings.model = default.map(|m| m.id.clone());
                }
                if self.provider == Provider::OpenAi
                    && settings.correction_model.is_none()
                    && self
                        .current_corrections_status(settings)
                        .models
                        .iter()
                        .any(|model| model.id == openai_corrections::DEFAULT_MODEL)
                {
                    settings.correction_model = Some(openai_corrections::DEFAULT_MODEL.to_owned());
                }
            }
            Checked::Rejected => session.settings.check = KeyCheck::Rejected,
            Checked::Unreachable => session.settings.check = KeyCheck::Unreachable,
            Checked::Cancelled => return Err(CommandError::ai_cancelled()),
        }
        self.persist(&session.settings);
        Ok(())
    }

    /// Lists the models available to `key`, following the listing's pages.
    fn list_models(&self, key: &Zeroizing<String>, token: Token) -> Checked {
        let mut models = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_MODEL_PAGES {
            let request = match self.provider {
                Provider::OpenAi => cbt::models_request(key),
                Provider::OpenRouter => openrouter::models_request(key),
                Provider::Claude => claude::models_request(key, after.as_deref()),
            };
            let response = match self
                .requests
                .run_with(token, Arc::clone(&self.transport), request)
            {
                Outcome::Answered(response) => response,
                Outcome::Unreachable | Outcome::TimedOut => return Checked::Unreachable,
                Outcome::Cancelled => return Checked::Cancelled,
            };
            let page = match self.provider {
                Provider::OpenAi => cbt::read_models(&response),
                Provider::OpenRouter => openrouter::read_models(&response, &self.tested),
                Provider::Claude => claude::read_models(&response),
            };
            match page {
                ModelsPage::Listed { models: page, next } => {
                    models.extend(page);
                    match next {
                        Some(next) => after = Some(next),
                        None => break,
                    }
                }
                ModelsPage::Rejected => return Checked::Rejected,
                ModelsPage::Unavailable => return Checked::Unreachable,
            }
        }
        Checked::Accepted(models)
    }
}
