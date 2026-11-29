# Design for add AI providers and writing corrections

## Context

See proposal.md for product motivation and scope. Milestone: 3 (product-roadmap phase 3). It can ship before add-cbt-companion's CBT suggestions, which reuse its providers and policy; worksheet-answer corrections wait for the manual worksheets.

Status: the Claude connection is implemented and tested with synthetic providers. Sections marked implemented describe verified code; remaining approaches await their tasks and verification. Confirmed user decisions are listed first; engineering choices are not additional product decisions.

## Decisions

### Confirmed constraints

- D-018 (29 November 2026): remote providers with the person's own API key in macOS Keychain, Claude first, then OpenAI, then OpenRouter; no local model; a tested model chosen in Settings, with Claude Opus 5.5 as Claude's default. See [ADR 0004](../../../docs/adr/0004-use-remote-ai-providers-with-the-persons-own-key.md).
- D-019 (29 November 2026): requested spelling, grammar and punctuation corrections only, on Today's writing, Weekly Review notes and CBT worksheet answers; an exact preview and consent for every request; each correction accepted or rejected; accepted corrections leave the text the person's own, with no AI mark.
- D-020 (29 November 2026): one field per request; the preview shows its length; no app spending cap, since the person's key is billed.
- D-021 (29 November 2026): request records are device-local, outside the journal, neither backed up nor restored; a refused request is reported as refused and never retried on another model.
- D-008 and llm-assistance: off by default, per-request consent, untrusted content, validated output, metadata-only retention. AGENTS.md: user-authored text keeps its original language.

### Proposed implementation approach

**Native request boundary.** The Rust shell reads the key from Keychain, builds the request and calls the provider over HTTPS. The renderer never receives the key and has no network permission; its content security policy keeps blocking external hosts. The shell talks only to the chosen provider's API host. Development builds use their own Keychain item, as for the backup passphrase.

**Claude adapter.** No official Anthropic SDK exists for Rust, so the shell calls the Messages API over plain HTTPS: `POST /v1/messages` for corrections and `GET /v1/models` to check a key and list models, which sends no journal content. Corrections use structured outputs (`output_config.format` with a JSON schema) and are validated again by the app. Claude Opus 5.5 keeps thinking on; corrections start at `effort: low`, kept only if the correction cases pass at that level. Check `stop_reason` before reading content (`refusal`, `max_tokens`); a refusal is reported as refused and never retried on another model, so no server-side refusal fallback is used (D-021). Confirm request fields against the official documentation at implementation; parameters drift.

**Adapter interface.** One small interface per surface: build a request from the selected text and the versioned prompt, send it, and return validated corrections or a typed failure (unavailable, refused, invalid output, cancelled, timed out). OpenAI and OpenRouter adapters implement the same interface later; no speculative layers before they exist.

**Correction contract.** The text sent is the field's plain text, split into numbered segments (one per paragraph, list item or quote line). Each correction names its segment, the exact original passage, its start offset and its replacement. The app rejects a correction whose original does not match the sent text at that offset, which overlaps another, crosses a segment boundary, or carries extra fields. A replacement that changes much more than spelling, agreement or punctuation is rejected; the exact bound is tuned on the correction cases.

**Applying corrections.** Accepted corrections go through the same editor transaction as typing, so autosave, revisions and undo behave as usual and the marks of the replaced range are kept. Each pending correction keeps the segment text it was computed from; once that segment changes, its corrections are out of date. Weekly Review notes and worksheet answers apply corrections through their own saves, including their conflict handling.

**Consent preview.** A dialog names the provider and model and shows the exact text to be sent, its length, and Send and Cancel. Nothing is remembered between requests (D-019).

**Connection (implemented in the Claude connection slice).** The shell stores the key in its own Keychain item (service `com.throughthedays.app.ai`, `com.throughthedays.app.dev.ai` for development builds, account `claude-api-key`), next to the backup passphrase's item. Saving a key stores it, then lists the models available to it; commands return only the status (key saved, check outcome, offered models, chosen model). A key the provider rejects stays saved and is shown as not accepted until it is replaced or removed; an unreachable provider leaves it unchecked, to be checked again before the first request. Device-local `ai-settings.json` in the application data folder records that a key was saved, the last check's outcome, the models it listed and the chosen model, never the key. Tested models come from `apps/desktop/src-tauri/ai-evaluations/claude.json`, committed with the app: per run, the model, prompt version, date and a verdict per synthetic case ID. A model is offered when the key can use it and its latest run for the current prompt version passed every case; until the owner records a run, no model is offered. HTTPS goes through `ureq` with rustls, ring and the webpki roots, to `api.anthropic.com` only, without redirects or proxies, with a timeout, and cancellation that drops any late answer.

**Request records.** Metadata-only request records are kept on this Mac outside the journal, in `ai-requests.jsonl` in the application data folder next to the backup plan, limited to the latest 500: the surface, provider, model, prompt version, start and end time, outcome, and the number of corrections offered and accepted. They never keep the key, the text sent or the response. Confirmed by D-021: they stay outside the journal, are neither backed up nor restored, and need no journal schema change alongside the CBT work that moves the schema to version 4.

**Evaluation.** Versioned correction cases with synthetic text: English, French and mixed-language entries; Thai and Japanese text; formatted runs; a correct but plain sentence; embedded instructions; a hard day described; long entries. They run against each provider, model and prompt version before that version is offered, and results are recorded without private payloads. CI uses recorded synthetic responses and never calls a live provider. The stance cases for surfaces that interpret content (CBT, Ask My Journal) are defined here and gate those surfaces, not corrections.

**Limits.** Each request carries one field and the preview shows its length (D-020). The app sets no spending cap; a field longer than the model's context is refused before sending, with an English message.

### Verification interfaces

Run every surface with no key, with an invalid key, offline, and with recorded responses for success, refusal, timeout, cancellation, invalid JSON, extra fields, mismatched offsets and overlapping corrections; verify the text never changes without an accepted correction. Check that backups, exports, logs and request records hold no key and no private payload. Relevant acceptance cases are mapped in docs/acceptance-coverage.md.

## Risks / Trade-offs

Each consented request sends the person's text to the provider, whose retention rules apply; the preview and Settings name the provider. Mechanical corrections can still change meaning: review is per correction, and validation rejects broad replacements. Requests cost the person money and need a connection. ADR 0004 records the choice of remote providers over a local model.

## Migration Plan

No journal schema migration (D-021): the key lives in Keychain, and the AI settings and request records are device-local files outside the journal, so backups and restores never carry them and a restore on another Mac leaves AI off until a key is saved there. Erasing app data removes the key, the AI settings and the request records. AI actions can be disabled without affecting writing.

## Decision gates

D-020 settles context and cost limits. Resolve O-005's crisis-resource behavior before CBT suggestions, including whether a correction request on text that indicates an acute crisis shows crisis-support guidance.
