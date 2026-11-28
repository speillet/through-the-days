# Tasks for AI providers and writing corrections

Status: phase-3 draft; no tasks are complete. D-018 and D-019 fix providers, model choice and correction behavior. O-005's context and cost limits gate enabling the first provider. Worksheet-answer corrections wait for add-cbt-companion's manual worksheets.

## 1. Shared policy and evaluation

- [ ] 1.1 Define the versioned correction prompt and the synthetic correction cases (multilingual text, formatted runs, a correct but plain sentence, embedded instructions, a hard day described, long entries); document how live evaluations run and are recorded without private payloads.
- [ ] 1.2 Define the shared stance instructions and synthetic stance cases for surfaces that answer or interpret the person's content (moved from add-cbt-companion); they gate CBT suggestions and later assistants, not corrections.

## 2. Claude connection

- [ ] 2.1 Add, replace and remove a Claude key in Settings, stored only in Keychain; verify it never reaches the journal, backups, exports, logs, request records or the renderer, and that development builds use their own Keychain item.
- [ ] 2.2 Check the key and list the models available to it without journal content; offer only tested models with Claude Opus 5.5 preselected; verify an invalid key, an unreachable provider and a model that is no longer available.
- [ ] 2.3 Build the native request boundary: HTTPS to the chosen provider host only, timeout and cancellation, refusal and failure states, and metadata-only `llm_requests` with its schema migration. Include tests and documentation.

## 3. Writing corrections

- [ ] 3.1 Today's writing: request, exact preview and consent, validated corrections, per-correction and accept-all review through the editor's normal save and undo; out-of-date corrections after edits; failures leave the text unchanged. Include slice tests and documentation.
- [ ] 3.2 Weekly Review notes: the same flow through the notes save, including a notes conflict while corrections are open.
- [ ] 3.3 CBT worksheet answers, once add-cbt-companion delivers the manual worksheets.
- [ ] 3.4 Run the correction cases for Claude Opus 5.5 and every other offered Claude model; record model and prompt versions and results before enabling them, and repeat for any changed version.

## 4. Further providers

- [ ] 4.1 Add the OpenAI adapter behind the same interface; offer it only after its correction cases pass for each offered model.
- [ ] 4.2 Add the OpenRouter adapter under the same gate, offering only tested models.

## Workflow follow-up

- Archive once this scope and its verification evidence are delivered; CBT suggestions remain in add-cbt-companion.
- Keep each provider and model behind its evaluation gate; a changed prompt or model version is evaluated again before it is enabled.
