# Tasks for AI providers and writing corrections

Status: phase 3 in progress: the Claude connection (2.1–2.3) and corrections of Today's writing, Weekly Review notes and seven-stage thought-record answers (1.1, 3.1–3.3) are delivered; no model is offered, so no correction action appears, until the owner's live evaluation (3.4) records a passing run. D-018, D-019 and D-020 fix providers, model choice, correction behavior and request limits. Task 3.3 is verified; the shared interpreting-assistant policy closure, live correction evaluation and further correction-provider tasks remain open (9/13 complete).

## 1. Shared policy and evaluation

- [x] 1.1 Define the versioned correction prompt and the synthetic correction cases (multilingual text, formatted runs, a correct but plain sentence, embedded instructions, a hard day described, long entries); document how live evaluations run and are recorded without private payloads.
  - Evidence: prompt `corrections-1` in `src-tauri/src/ai/corrections.rs`; eleven cases in `src-tauri/ai-evaluations/correction-cases.json`; `ai::evaluation` tests judge recorded synthetic answers (a careful answer passes every case; missing fixes, rewording, translation, an obeyed embedded instruction, a comment and a refusal fail). How to run and record a live evaluation: design, Evaluation.
- [ ] 1.2 Define the shared stance instructions and synthetic stance cases for surfaces that answer or interpret the person's content (moved from add-cbt-companion); they gate CBT suggestions and later assistants, not corrections.

## 2. Claude connection

- [x] 2.1 Add, replace and remove a Claude key in Settings, stored only in Keychain; verify it never reaches the journal, backups, exports, logs, request records or the renderer, and that development builds use their own Keychain item.
  - Evidence: `cargo test -p through-the-days` (`ai::tests`, `keychain::tests`): save, replace and remove in an in-memory Keychain; the key is absent from every file of the data folder (journal, backup plan, AI settings, request records) and of the backup folder after a backup, and from the status the renderer receives; development builds use `com.throughthedays.app.dev.ai`. Vitest `AiSection.test.tsx` and Playwright `ai-settings.spec.ts` in WebKit and Chromium: the key is typed once in a password field and absent from the page and Web Storage afterwards. Erasing app data removes it. Diagnostics take only static operation names and codes.
- [x] 2.2 Check the key and list the models available to it without journal content; offer only tested models with Claude Opus 5.5 preselected; verify an invalid key, an unreachable provider and a model that is no longer available.
  - Evidence: `ai::tests` with a scripted provider: only `GET /v1/models` with `x-api-key` and `anthropic-version: 2026-10-21`, every page read; offered models are those available and tested, Opus 5.5 preselected only when tested; a 401 is "not accepted" without AI; a network failure, timeout or 5xx is "could not be checked yet" and checked again on request; a model no longer listed or no longer tested asks to choose again. No model is offered by the app yet: `ai-evaluations/claude.json` records no run until task 3.4.
- [x] 2.3 Build the native request boundary: HTTPS to the chosen provider host only, timeout and cancellation, refusal and failure states, and metadata-only request records kept on this Mac outside the journal (D-021; see design: Request records). Include tests and documentation.
  - Evidence: `ai::tests` and `ai::corrections` tests with a scripted provider: HTTPS to `api.anthropic.com` only, a timeout, cancellation that applies nothing, and typed failures (unavailable, key rejected, request failed, refused, invalid output, cancelled, timed out); a refusal is never retried on another model (D-021); records in `ai-requests.jsonl` keep metadata only (surface, provider, model, prompt version, times, outcome, corrections offered and accepted), never the key, the text or the answer.

## 3. Writing corrections

- [x] 3.1 Today's writing: request, exact preview and consent, validated corrections, per-correction and accept-all review through the editor's normal save and undo; out-of-date corrections after edits; failures leave the text unchanged. Include slice tests and documentation.
  - Evidence: Vitest `WritingCorrections.test.tsx` (no action without a tested model; the preview names provider, model and length and shows exactly the segments sent; Cancel sends nothing; accept one, reject one, accept all, undo, out of date after an edit, nothing to correct, a refusal and a cancellation leave the text unchanged; consent asked for every request; no mark added) and `features/editor/corrections.test.ts` (segments, marks kept, punctuation inserted and deleted, Japanese and Thai text, out of date, relocation after an added paragraph, one undo for several corrections); Playwright `ai-corrections.spec.ts` in Chromium; `ai::tests` for the native request (only the consented segments are sent, the key only in its header, a check before the first request of a session, model gone, too long). The action is offered only once a model passed task 3.4.
- [x] 3.2 Weekly Review notes: the same flow through the notes save, including a notes conflict while corrections are open.
  - Evidence: eight App cases in WeeklyCorrections.test.tsx, six compiled WebKit/Chromium cases, native exact-scope/metadata regression and all 94 synthetic native AI cases; full 661-case Rust workspace, strict Clippy/fmt/TypeScript, 839 interface cases, 308 browser cases, 21 hook cases and 23 rebuilt/signed isolated native scenarios pass. See docs/weekly-note-corrections.md. Existing model/live-evaluation gates stay unchanged.
- [x] 3.3 CBT worksheet answers, once add-cbt-companion delivers the manual worksheets.
  - Evidence: fifteen App cases, eight new compiled WebKit/Chromium cases, exact-scope/metadata regression and all 95 synthetic native AI cases; full 662-case Rust workspace, strict Clippy/fmt/TypeScript, 854 interface cases, 316 browser cases without retries, 21 hook cases and 23 rebuilt/signed isolated native scenarios pass. See docs/worksheet-answer-corrections.md. Model evaluation and activation gates remain unchanged.
- [ ] 3.4 Run the correction cases for Claude Opus 5.5 and every other offered Claude model; record model and prompt versions and results before enabling them, and repeat for any changed version.
  - Ready for the owner: `ANTHROPIC_API_KEY=… npm run eval:corrections` (add `TTD_EVAL_MODEL=<model id>` for another model) appends the run to `src-tauri/ai-evaluations/claude.json`; commit that file to offer the models that passed. Not run here: it is billed to the owner's key.

## 4. Further providers

- [ ] 4.1 Add the OpenAI adapter behind the same interface; offer it only after its correction cases pass for each offered model.
  - Native foundation (December 19, 2026): independent request admission and the OpenAI Responses envelope reuse the mechanical validator and existing provider/session authority. Renderer/IPC integration, correction model selection, independent evaluation assets and the manual live runner remain unfinished; the production correction-model list stays empty. Three public native cases, the full 665-test locked Rust workspace (six independent live-only evaluations ignored), strict Clippy/fmt/TypeScript and 43 existing focused interface/contract cases pass. Separate standards/spec reviews find no actionable issues. This task remains unchecked. See docs/development-status.md.
- [ ] 4.2 Add the OpenRouter adapter under the same gate, offering only tested models.

## Workflow follow-up

- Archive once this scope and its verification evidence are delivered; CBT suggestions remain in add-cbt-companion.
- Keep each provider and model behind its evaluation gate; a changed prompt or model version is evaluated again before it is enabled.

OpenAI CBT continuation (29 November 2026): the shared connection, Keychain/model gating and request boundary now serve bounded CBT prompt selection; live evidence is recorded under add-cbt-companion. OpenAI writing corrections remain unfinished, so their provider/surface tasks stay unchecked. See docs/cbt-development.md.

## 5. December 2 request and correction repairs

- [x] 5.1 Preserve cancellation across Keychain, initial/paginated key checks and content sends; report provider-neutral failures and keep surface-specific output semantics. Native synthetic AI cases pass 76/76 with three live-only cases deliberately ignored; error contracts pass 4/4. No model or prompt is newly enabled.
- [x] 5.2 Apply touching corrections without corruption, preserve editor focus on result arrival, derive undo/redo review state from the actual document and reject partial grapheme spans natively. Editor/review cases pass 22/22 and native correction cases pass 10/10 after observed failing regressions. Original live-evaluation and surface gates remain unchecked.
