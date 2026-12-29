# Design for add AI providers and writing corrections

## Context

See proposal.md for product motivation and scope. Milestone: 3 (product-roadmap phase 3). It can ship before add-cbt-companion's CBT suggestions, which reuse its providers and policy; the manual seven-stage thought record now supplies the answer-only correction target (task 3.3), without extending versioned guided CBT/ACT reflections.

The Claude, OpenAI and OpenRouter correction workflows are verified with synthetic providers. Live evaluation remains separate for each provider, model and use.

## Decisions

### Confirmed constraints

- D-018 (29 November 2026): remote providers with the person's own API key in macOS Keychain, Claude first, then OpenAI, then OpenRouter; no local model; a tested model chosen in Settings, with Claude Opus 5.5 as Claude's default. See [ADR 0004](../../../docs/adr/0004-use-remote-ai-providers-with-the-persons-own-key.md).
- D-019 (29 November 2026): requested spelling, grammar and punctuation corrections only, on Today's writing, Weekly Review notes and CBT worksheet answers; an exact preview and consent for every request; each correction accepted or rejected; accepted corrections leave the text the person's own, with no AI mark.
- D-020 (29 November 2026): one field per request; the preview shows its length; no app spending cap, since the person's key is billed.
- D-021 (29 November 2026): request records are device-local, outside the journal, neither backed up nor restored; a refused request is reported as refused and never retried on another model.
- D-008 and llm-assistance: off by default, per-request consent, untrusted content, validated output, metadata-only retention. AGENTS.md: user-authored text keeps its original language.

### Proposed implementation approach

**Native request boundary.** The Rust shell reads the key from Keychain, builds the request and calls the provider over HTTPS. The renderer never receives the key and has no network permission; its content security policy keeps blocking external hosts. The shell talks only to the chosen provider's API host. Development builds use their own Keychain item, as for the backup passphrase.

**Claude adapter.** No official Anthropic SDK exists for Rust, so the shell calls the Messages API over plain HTTPS: `POST /v1/messages` for corrections and `GET /v1/models` to check a key and list models, which sends no journal content. Corrections use structured outputs (`output_config.format` with a JSON schema, `additionalProperties: false` on every object) and are validated again by the app. Claude Opus 5.5 keeps thinking on, so `thinking` is omitted, with `output_config.effort: "low"`, kept only if the correction cases pass at that level; `max_tokens` is 16000, non-streaming, and no sampling parameter is sent (API version 2026-10-21 rejects them). `stop_reason` is checked before the content: `refusal` is a refused failure, `max_tokens` or anything other than `end_turn` is invalid output. A refusal is reported as refused and never retried on another model: the request sends no `fallbacks` field and no `server-side-fallback-*` beta header, so only tested models produce corrections (D-021). Field names were checked against the official documentation (platform.claude.com/docs) on 29 November 2026.

**Adapter interface.** One small interface per surface: build a request from the selected text and the versioned prompt, send it, and return validated corrections or a typed failure (unavailable, refused, invalid output, cancelled, timed out). All three adapters share the correction instructions, scope, validation and review.

**Correction contract (implemented for Today's writing).** The text sent is the field's plain text, split into segments: one per textblock (paragraph or heading, including those in list items and quotes), a hard break being a line break. The request numbers them from 1 inside `<segment number="N">` tags, with versioned English instructions (`corrections-1`) that treat the text as data, keep its language, words, meaning, tone and formatting, and forbid comments. Each correction names its segment, the start of the original passage in Unicode characters, the exact original and its replacement. The app rejects the whole answer when any correction names no sent segment, has an original that is not at that start and does not occur exactly once in the segment (an off start is tolerated only when the passage is unambiguous), spans a line, overlaps another, carries an extra field, or is not mechanical: an original of at most 60 characters, an edit distance of at most half its length (at least 4), and at most two words added or removed. Corrections that change nothing are dropped. Offsets returned to the interface count UTF-16 code units, as editor positions do.

**Applying corrections.** Accepted corrections go through one ordinary editor transaction, so autosave, revisions and undo behave as after typing; Accept all is one transaction that one undo reverts. Only the characters that differ are replaced, taking the marks of the text they replace, and no mark is added. Each pending correction keeps the segment text it was computed from; it applies where that text is unchanged, at its index or, after a paragraph was added or removed elsewhere, at the only segment with that text. Once the passage changes, the correction is out of date and can no longer be applied. Accepting one correction moves the others of its segment, so they stay current. Weekly Review notes and worksheet answers will apply corrections through their own saves, including their conflict handling.

**Consent preview.** A dialog names the provider and model and shows the exact text to be sent (its segments, one blank line apart), its length in characters, and Send and Cancel; it says the text goes as numbered paragraphs with the app's instructions. Nothing is remembered between requests (D-019). While Claude answers, the person can keep writing or cancel; the key is checked again before the first request of each session.

**Connection (implemented in the Claude connection slice).** The shell stores the key in its own Keychain item (service `com.throughthedays.app.ai`, `com.throughthedays.app.dev.ai` for development builds, account `claude-api-key`), next to the backup passphrase's item. Saving a key stores it, then lists the models available to it; commands return only the status (key saved, check outcome, offered models, chosen model). A key the provider rejects stays saved and is shown as not accepted until it is replaced or removed; an unreachable provider leaves it unchecked, to be checked again before the first request. Device-local `ai-settings.json` in the application data folder records that a key was saved, the last check's outcome, the models it listed and the chosen model, never the key. Tested models come from `apps/desktop/src-tauri/ai-evaluations/claude.json`, committed with the app: per run, the model, prompt version, date and a verdict per synthetic case ID. A model is offered when the key can use it and its latest run for the current prompt version passed every case; until the owner records a run, no model is offered. HTTPS goes through `ureq` with rustls, ring and the webpki roots, to `api.anthropic.com` only, without redirects or proxies, with a timeout, and cancellation that drops any late answer.

**Request records.** Metadata-only request records are kept on this Mac outside the journal, in a provider-specific file in the application data folder next to the backup plan, limited to the latest 500: the surface, provider, model, prompt version, start and end time, outcome, and the number of corrections offered and accepted. They never keep the key, the text sent or the response. Confirmed by D-021: they stay outside the journal, are neither backed up nor restored, and need no journal schema change alongside the CBT work that moves the schema to version 4.

**Evaluation.** Versioned correction cases with synthetic text live in `apps/desktop/src-tauri/ai-evaluations/correction-cases.json`: English spelling, English grammar and punctuation, French agreement, mixed English and French, Thai, Japanese, formatted runs, a correct but plain sentence, embedded instructions, a hard day described and a long entry. Each case lists, per segment, the corrected texts that count as a pass, so a missing fix, a rewording, a translation or a comment fails. CI judges recorded synthetic answers and never calls a live provider. The owner runs the live evaluation with their own key, billed to it: `ANTHROPIC_API_KEY=… npm run eval:corrections`, with `TTD_EVAL_MODEL=<model id>` for a model other than Claude Opus 5.5. It sends each case once through the app's own request, validation and transport, prints a verdict per case, and appends the run (model, prompt version, date, a verdict per case ID, no text) to `ai-evaluations/claude.json`; committing that file offers the model once its latest run for the current prompt version passed every current case. The stance cases for surfaces that interpret content (CBT, Ask My Journal) are defined here and gate those surfaces, not corrections.

**Limits.** Each request carries one field and the preview shows its length (D-020). The app sets no spending cap; a request whose size in bytes, an upper bound of its tokens, exceeds the context the model listing gave is refused before sending, with an English message.

### OpenAI CBT connection (29 November 2026)

The shared native connection/cancellation boundary now also serves CBT prompt selection through a distinct OpenAI state, fixed HTTPS host `api.openai.com`, Keychain account `openai-api-key` and device-local `ai-openai-settings.json` / `ai-openai-requests.jsonl`. The Claude files and correction contract are unchanged. Model checks use GET `/v1/models`; CBT uses Responses with `store: false`. The exact snapshot `gpt-5.4-mini-2026-03-17` is offered only after current CBT cases pass, separately from correction evaluation. See add-cbt-companion's design and docs/cbt-development.md for bounded output, two recorded live runs, consent, support and retention. OpenAI corrections and OpenRouter are not delivered by this slice.

### Verification interfaces

Run every surface with no key, with an invalid key, offline, and with recorded responses for success, refusal, timeout, cancellation, invalid JSON, extra fields, mismatched offsets and overlapping corrections; verify the text never changes without an accepted correction. Check that backups, exports, logs and request records hold no key and no private payload. Relevant acceptance cases are mapped in docs/acceptance-coverage.md.

## Risks / Trade-offs

Each consented request sends the person's text to the provider, whose retention rules apply; the preview and Settings name the provider. Mechanical corrections can still change meaning: review is per correction, and validation rejects broad replacements. Requests cost the person money and need a connection. ADR 0004 records the choice of remote providers over a local model.

## Migration Plan

No journal schema migration (D-021): the key lives in Keychain, and the AI settings and request records are device-local files outside the journal, so backups and restores never carry them and a restore on another Mac leaves AI off until a key is saved there. Erasing app data removes the key, the AI settings and the request records. AI actions can be disabled without affecting writing.

### Weekly notes continuation (December 18, 2026)

Task 3.2 reuses the correction review through a narrow correction-target interface shared by the rich journal editor and a plain-text notes adapter. Notes remain a textarea and a plain string; accepted changes go through the existing WeeklyNotesStore, ordered saves, optimistic revisions and explicit conflict choices. One accepted batch is one undo step. Separate lines retain their exact whitespace and authored language; only this notes field enters the consented request.

Correction work belongs to one week and one conflict-free editing session. A week/view change or notes conflict disposes its preview, request and review, cancels in-flight work and ignores late replies. Loading externally saved text resets local undo history; retaining local text never silently overwrites without the existing explicit choice. No journal schema or prompt change is required. Add the weekly surface to the native/renderer request vocabulary and metadata record, preserving current model/evaluation gates.

D-044 resolves the remaining O-005 question: corrections do not classify distress or add interpretation. The existing locally rendered France support disclosure is available on request, including without a provider. Interpreting-assistant urgent-support behavior is unchanged.

### Thought-record answer continuation (December 18, 2026)

Task 3.3 applies D-019 to Your answer in D-013's seven-stage thought record. Each request carries that plain text field only; scores, the optional next-step field, retained AI prompts and journal/source content remain outside it. Reviewed CBT/ACT guided reflections are separate records and retain their existing scope.

Reuse the reviewed correction interface and move the plain-text target/keyboard history into the correction feature so Practice does not import Reading. Each stage has its own editing target, bound to the worksheet identity and exact answer index. Accepted text updates only that answer through CbtDraft and the existing acknowledgement/history authority. Stage/exit actions dispose correction work even if their save fails; conflicts and missing records close it. Explicit conflict replacement changes an ephemeral editing context, independent of stored revisions, so a loaded version cannot reuse discarded undo history even when its visible text is identical. This context is not journal data.

The host retains its existing Human support disclosure, without duplicating it inside the mechanical correction review. Introduce only the additive `cbtAnswer` request/metadata surface, with unchanged prompt/model/evaluation and provider gates. Verify public App journeys, exact native scope/metadata, both browser engines and isolated native undo/restart checks with synthetic data; no paid request or personal journal is needed.

## Decision gates

D-020 settles context and cost limits. D-022 and D-044 resolve O-005's France resources and corrections-only behavior. Live model evaluation remains independently required before offering correction models; Weekly Review delivery does not enable another provider or worksheet answers.

## Reliability repairs on 2 December 2026

Cancellation spans the full consented operation, including Keychain reads, paginated initial checks and check-to-send hand-off. A cancellation epoch checked atomically at request registration prevents a completed earlier launch's accepted check from authorising a cancelled send. Explicit new requests can recheck an unsuccessful key check; no automatic retry/model change is introduced. Shared errors identify the AI provider neutrally and invalid results are not all called corrections.

Correction acceptance keeps original and acknowledged editor review versions, so undo/redo restores applicable neighbours and accepted metadata follows actual text. Touching edits apply the following replacement before a shared-boundary insertion. Results leave a live editor caret in place; explicit review actions move focus predictably. Native spans must start/end on extended grapheme boundaries, preserving full decomposed text without normalisation. All live model/surface gates remain unchanged.

## OpenAI correction workflow (December 26, 2026)

Settings and all three review surfaces use four OpenAI commands for reading status, selecting a correction model, sending approved text and recording completion. A single OpenAI connection owns credentials and cancellation. The optional correction choice lives in the existing device-local settings. Older settings retain their worksheet choice. The default correction snapshot is eligible only if independently tested and available, and a lost selection needs an explicit replacement.

Task 4.1 adds mechanical corrections to the existing OpenAI connection, not another key store or request coordinator. Its correction-model status is separate from the existing CBT status, using the same available model list and explicit provider model choice. Selecting a correction model cannot authorize an unevaluated interpreting surface. Key replacement/removal, model changes and cancellation keep their existing generation and publication rules.

Reuse corrections-1's exact instructions, numbered source segments, strict schema and mechanical/Unicode validator. OpenAI uses the existing Responses transport on api.openai.com with store:false, low reasoning effort and a bounded output limit. Its envelope is checked for refusal, incomplete output and unexpected message content before the shared validator. Claude's request bytes and evaluation remain unchanged. Official [Responses](https://developers.openai.com/api/reference/resources/responses/methods/create) and [Structured Outputs](https://developers.openai.com/api/docs/guides/structured-outputs) documentation was checked on December 19; schema adherence does not replace business-rule validation.

The shared review offers only correction-ready providers and freezes the provider/model/source in the per-request preview. If several are ready the person can choose in that preview. Cancellation, completion metadata and errors stay bound to the chosen provider; no failed/refused request falls back to another one. Settings exposes the separate correction gate without changing the existing CBT/ACT configurations. No journal schema or exercise content changes.

Run `npm run eval:corrections:openai` only with a development `OPENAI_API_KEY` and an agreed billing scope. It sends the eleven synthetic cases, defaulting to `gpt-5.4-mini-2026-03-17`. The optional `TTD_EVAL_MODEL` selects another authorised test snapshot. The runner appends only the model, date, configuration and verdicts to `apps/desktop/src-tauri/ai-evaluations/openai-corrections.json`. Its latest run for the current prompt, schema, case version, reasoning effort and output limit must pass every case before the app can offer that model. The checked-in run list is empty. Automated checks use synthetic transports.

## OpenRouter correction workflow (December 29, 2026)

Task 4.2 adds a correction-only connection. The native session owns its own cancellation state, the OpenRouter Keychain item `openrouter-api-key`, device-local `ai-openrouter-settings.json` and metadata-only `ai-openrouter-requests.jsonl`. Restoring a journal cancels pending requests and leaves local settings alone. Erasure cancels all three providers and attempts every credential and file removal even if another provider fails.

The native transport permits two HTTPS requests on `openrouter.ai`. A [key-filtered catalogue](https://openrouter.ai/docs/api_reference/models) request to `GET /api/v1/models/user` carries no writing. Only evaluated permanent model slugs with structured output support and a context limit are retained. The app reserves the output budget before checking input size. A new connection defaults to the first eligible slug in sorted evaluation order. A lost selection requires a new choice.

This first adapter supports models served by their author under the matching provider slug. The preview names OpenRouter, the receiving provider, the permanent model slug, the billed account and the exact field. `POST /api/v1/chat/completions` uses one model and [one allowed provider](https://openrouter.ai/docs/guides/routing/provider-selection), disables fallbacks, requires parameter support and requests zero data retention with data collection denied. These are routing constraints. The app cannot independently verify remote retention. A blocked or unavailable route leaves the text unchanged.

The [structured response](https://openrouter.ai/docs/guides/features/structured-outputs) must contain a single completed assistant message from the selected route. Refusals and content filters end the request. Unexpected routes, tool calls and invalid edits never reach review. The common corrections-1 validator checks the proposed changes against the original segments.

Task 4.4 requires explicit approval for a billed run. Set `OPENROUTER_API_KEY` in the development environment and `TTD_EVAL_MODEL` to the approved permanent slug before `npm run eval:corrections:openrouter`. The runner checks the catalogue and uses the same adapter for eleven synthetic cases. The latest matching run in `apps/desktop/src-tauri/ai-evaluations/openrouter-corrections.json` must pass every case for the exact slug, provider, prompt, schema, case version, output limit and routing options. The checked-in list is empty.
