# Tasks for AI providers and writing corrections

Status: phase 3 in progress: the Claude connection (2.1, 2.2) is delivered; no model is offered until the correction evaluation (3.4) passes. D-018, D-019 and D-020 fix providers, model choice, correction behavior and request limits. Worksheet-answer corrections wait for add-cbt-companion's manual worksheets.

## 1. Shared policy and evaluation

- [ ] 1.1 Define the versioned correction prompt and the synthetic correction cases (multilingual text, formatted runs, a correct but plain sentence, embedded instructions, a hard day described, long entries); document how live evaluations run and are recorded without private payloads.
- [ ] 1.2 Define the shared stance instructions and synthetic stance cases for surfaces that answer or interpret the person's content (moved from add-cbt-companion); they gate CBT suggestions and later assistants, not corrections.

## 2. Claude connection

- [x] 2.1 Add, replace and remove a Claude key in Settings, stored only in Keychain; verify it never reaches the journal, backups, exports, logs, request records or the renderer, and that development builds use their own Keychain item.
  - Evidence: `cargo test -p through-the-days` (`ai::tests`, `keychain::tests`): save, replace and remove in an in-memory Keychain; the key is absent from every file of the data folder (journal, backup plan, AI settings, request records) and of the backup folder after a backup, and from the status the renderer receives; development builds use `com.throughthedays.app.dev.ai`. Vitest `AiSection.test.tsx` and Playwright `ai-settings.spec.ts` in WebKit and Chromium: the key is typed once in a password field and absent from the page and Web Storage afterwards. Erasing app data removes it. Diagnostics take only static operation names and codes.
- [x] 2.2 Check the key and list the models available to it without journal content; offer only tested models with Claude Opus 5.5 preselected; verify an invalid key, an unreachable provider and a model that is no longer available.
  - Evidence: `ai::tests` with a scripted provider: only `GET /v1/models` with `x-api-key` and `anthropic-version: 2026-10-21`, every page read; offered models are those available and tested, Opus 5.5 preselected only when tested; a 401 is "not accepted" without AI; a network failure, timeout or 5xx is "could not be checked yet" and checked again on request; a model no longer listed or no longer tested asks to choose again. No model is offered by the app yet: `ai-evaluations/claude.json` records no run until task 3.4.
- [ ] 2.3 Build the native request boundary: HTTPS to the chosen provider host only, timeout and cancellation, refusal and failure states, and metadata-only request records kept on this Mac outside the journal (D-021; see design: Request records). Include tests and documentation.
  - Progress: HTTPS to `api.anthropic.com` only, timeout, cancellation and the unreachable, timed-out and cancelled outcomes are built and tested for key checks, with bounded metadata-only records in `ai-requests.jsonl`. Refusal and invalid-output states arrive with the first correction request (3.1).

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
