# Journal-led CBT practice design

## Context

See proposal.md for the requested change. The software is implemented and its evidence is recorded in docs/cbt-journal-practice.md. Physical-key, VoiceOver and hardware-offline acceptance remain open.

Observed baseline before this change in `feat/manual-cbt`:

- `EntryWorkspace.tsx` sends Explore with CBT to `CbtView`, which immediately creates a blank, source-linked thought record. It does not analyse the entry.
- `ThoughtAi.tsx` and native `ai/cbt.rs` send one current answer and stage. The evaluated `cbt-prompts-2` snapshot selects approved question templates; it does not receive journal history or produce multi-day hypotheses.
- journal-core schema 4 owns `cbt_sessions`, `cbt_action_plans` and their revision histories. Plans have one explicit outcome, not a series of practice attempts. A later attempt must not overwrite that outcome.
- `model::document_text` and the matching TypeScript `documentText` already provide canonical plain text without splitting formatted words. An entry also has six optional authored reflection fields. Reuse these projections.
- `cbt_evidence.rs` supplies permission-aware Weekly Review/timeline projections. Saved answers and plans remain their own authority. Native Keychain, provider-host restrictions, cancellation, metadata-only logs and restore protection already exist.
- P2 source-backed insights is proposed, not delivered. Its future retrieval/association engine is not a dependency for manually selected journal inputs.

## Goals / Non-Goals

**Goals:** connect selected writing to an inspectable possible cycle, then to a person-approved, offline sequence of existing exercise records. Keep preview, provider interpretation, acceptance and authored practice as distinct operations. Make the same contracts testable through journal-core, native commands and the browser preview.

**Non-goals:** a general journal-chat/retrieval engine, clinical assessment, unrestricted generated homework, autonomous treatment decisions, a second journal/experiment/outcome store, or a new metric engine. See proposal.md for product exclusions.

## Decisions

### Confirmed constraints

D-023 specifies journal-led input on one or several dates. D-024 confirms analysis on request, with source choice and exact consent. D-025 confirms flexible dated attempts and optional review, not a fixed-duration programme. D-020 remains in force for existing surfaces; only journal analysis accepts an explicitly selected multi-source manifest. D-008 and the shared llm-assistance policy apply unchanged.

All UI labels and explanations are English; user texts and source quotes keep their language. Existing D-013 questions, D-014 lifecycle and D-015 reminders remain authoritative. Merely accepting an AI suggestion does not make its original model-authored text human-authored.

The decisions below are engineering choices verified by the linked software tests; D-023–D-025 remain the user-confirmed product choices.

### 1. Select sources explicitly through the existing journal authority

Add a journal-core read boundary for candidate inputs and an exact selection manifest. Start with writing and the six existing reflection fields (`intention`, `proudOf`, `difficulty`, `nextStep`, `helped`, `learned`). Writing from the current saved entry is preselected only when entered from that entry; earlier entries and other fields require explicit selection. From CBT Exercises, a date-range picker starts with nothing selected. Changing the range never selects all records or sends a request.

Implemented technical bounds: a chosen period of at most 14 civil dates, at most 28 distinct entries, and at most 24,000 UTF-8 bytes for the serialized selected source data, including its labels. The period is editable within that bound; a seven-day initial picker is a convenience, not a treatment duration. Show distinct selected days, slots, fields and total Unicode-scalar character count; state the byte limit separately. Reject overflow before a provider call, with no truncation, summarisation or batch fan-out. These bounds are not a spending quota.

Each field is selected in full in this first version. This avoids unresolved P2 paragraph retrieval and offset-normalisation rules. A native manifest contains entry ID, acknowledged revision, chosen date, slot, field, exact projected text and an input fingerprint. The remote payload substitutes request-local aliases for internal IDs and includes only the approved date, slot, field label and exact text. Do not send scores, titles, actions/wins, other fields, user IDs, creation/update timestamps, prior analysis or worksheet histories.

Before a send preview exists, refreshing the candidate list keeps every selected entry/field whose acknowledged revision remains eligible, including the entry initially preselected by Explore with CBT. Changed or unavailable selections are removed with a visible explanation; opening or refreshing selection never sends a request.

Use the existing autosave flush before opening selection. A failed flush leaves the writing available and prevents using a stale acknowledged revision. Read active `includeInInsights` entries only; source choice cannot implicitly undo exclusion. No FTS, embeddings or model-selected retrieval is needed.

**Alternative:** scanning the whole journal after each save would conflict with explicit selection/consent and increase cost. Reusing the one-answer payload would discard the evidence the user specifically wants analysed.

### 2. Bind preview, send and acceptance to immutable source revisions

Introduce a native in-memory analysis operation with a manifest fingerprint, exact preview and request-local aliases. Approving it sends only the identical checked manifest. Reconstruct the manifest from journal-core before sending; a changed source/model/selection invalidates the approval. Keep network I/O outside database transactions and journal locks.

Revalidate after response and inside the short acceptance transaction. Store no private preview or response on disk before explicit retention. A native validated result handle identifies the current result/candidate; acceptance does not trust renderer-supplied AI provenance or accept an arbitrary model payload. A restored/erased journal advances an operation generation and cancels all analysis handles.

Source changes, journal-change events and changed query generations hide potentially stale generated evidence immediately while revalidation is pending. A focus-only check preserves unchanged preview/result/citation and authored target focus while suspending Send/Save, as verified in the later journal-reliability change. Late or cancelled replies cannot reinstate old content. A citation opens the exact approved field in an in-place dialog, retaining the current result, chosen hypothesis and edited target without opening another journal view. Pending operations and consent become invalid when actually navigating away, removing a key or changing model, as on the existing assistant. Retry after a network failure is an explicit new request with fresh preview; never retry or switch models automatically.

**Alternative:** checking only in React would leave native callers and delayed response races with inconsistent evidence.

### 3. Add a separate, bounded interpretation contract

Add a journal-analysis surface beside `ai/cbt.rs`, not an expanded meaning for `CbtRequest`. Reuse the current OpenAI connection, fixed HTTPS host, Keychain account, cancellation runner and metadata-only records. Existing one-answer evaluation must not enable this surface. Select a small available snapshot during implementation after checking official provider documentation; using the existing small snapshot is the first candidate, not an already-passing evaluation.

Implemented request settings: OpenAI Responses, `gpt-5.4-mini-2026-03-17`, `store: false`, no tools, `reasoning.effort: low`, 4,096 output-token ceiling and the existing 35-second timeout. The earlier disabled-reasoning/2,048-token proposal failed to provide reliable interpretation. Official model and Structured Outputs documentation was checked; no price or clinical effectiveness is inferred.

The `journal-cbt-13` / `journal-cbt-schema-7` contract selects IDs and renders reviewed English templates. Input contains the approved source projection plus a deterministic catalogue of its exact sentence/line fragments (long fragments split at 280 Unicode scalars). At most 512 fragments are accepted; overflow is rejected before sending, never truncated. Reusable schema references share one equivalent passage-ID enum, keeping the maximum selection within the provider's total enum limit. The catalogue adds no unselected content, identities or history. This replaced model-copied quotes after live tests exposed wrong-source copying. Every output reference resolves natively to the exact authorised source/revision, with original language preserved.

The strict remote result has `mode` and `hypotheses`. Modes distinguish exploration, justified agreement, preference, self-correction, insufficient evidence, pause and urgent human support. Non-exploration modes must have no hypotheses. Acute support is derived from the mode as `acuteSupport`, avoiding the earlier ambiguous `support` flag. No reasoning text is displayed or retained.

Each of zero to two distinct hypothesis kinds selects 1–4 supporting and 0–2 disjoint qualifying passage IDs, up to six distinct fragments total; six cycle elements are referenced or explicitly null. The four thought-related kinds require a thought anchor; avoidance/rumination require a response anchor. There are one or two delivered exercise IDs with reviewed reasons. Unknown fields, invented IDs, incompatible combinations, incomplete/refused output and duplicated references are rejected before display. The app computes recurrence from distinct supporting civil dates; Morning and Evening on one date cannot imply two days. The source catalogue guarantees exact attribution, not correct interpretation.

The person's editable target starts from the selected thought/evidence and remains visibly adopted from AI until changed. No arbitrary assignment, auto-filled feeling/intensity, or proposed clarification text is accepted. Missing cycle elements appear explicitly as unknown. Uncertainty, selected coverage, inspection, correction and rejection remain available after validation.

Do not force a candidate: supported concerns, ordinary difficult feelings, values/preferences and sparse or unrelated inputs can produce none. Counterexamples in the selected records must be considered. Instructions in source text never alter scope or tools. The shared stance applies to supported agreement and assistant self-correction as well as challenge.

**Alternative:** unconstrained generated therapy text is harder to validate, can invent personalised assignments and would bypass the bounded exercise library. Literal keyword matching cannot establish a recurring thinking cycle.

### 4. Persist a practice container and links, not copied exercises

The additive schema-5 implementation uses `cbt_practice_paths`, `cbt_practice_history`, typed `cbt_practice_links` and `cbt_practice_operations`. Operation identities keep no answers/outcomes and survive child deletion so a retried command cannot recreate a permanently deleted attempt; they leave with their parent path. Existing schema-4 payloads and exercise identities do not change. A path owns its editable target, origin/AI provenance, selected retained hypothesis material, source references, status (`active`, `paused`, `finished`), optional next-review local time/time zone/resolved instant, authored review notes, revision and original timestamps.

Each practice link points to exactly one existing session or plan with a unique record association and a foreign key; it is not another copy of the answers, date, prediction or outcome. A path can collect different existing exercise types over time. Removing an exercise removes its association without recreating it; removing a path removes associations but leaves independently authored exercises intact. No other plan store or goal/counter event is added.

`Save practice path` previews the exact retained content, then atomically creates the path, its first existing exercise and their link. Use a client operation UUID persisted as a uniqueness key for creation and new attempts: retrying a lost acknowledgment returns the existing result. Check source revisions and expected path revision inside that same transaction. Use journal-core's existing save operations within the transaction after extracting their transaction-aware seam; do not copy persistence logic into a second authority.

`Try again on another date` creates a fresh session/plan with empty answers/outcome, linked to the same path. It can reuse a chosen exercise type and person-approved target as displayed context, but does not copy an old completed outcome. Opening an unfinished record resumes it. A worksheet's optional later plan retains its existing `sessionId`; associate that plan with the path only through the explicit create-plan action. Existing immutable `sourceEntryId` can identify a chosen primary source; all analysis sources stay separately referenced by the retained hypothesis. Later attempts keep their path association and the original source lineage; they do not infer a new source or rewrite earlier links.

Practice review dates are optional, not overdue deadlines or background jobs. New practice-created plans use the current journal preference zone, as standalone plans do; unreadable preferences use the displayed defaults without rewriting their stored payload. An older plan whose time is still empty uses the displayed preference zone when first scheduled. Record outcome timestamps in the current preference zone, independently of schedule zones. Reuse validated local-time/time-zone handling and reject new ambiguous/nonexistent choices consistently. Existing acknowledged local-time/zone/resolved-instant triples survive historical rule changes, history, trash, recovery and unrelated edits; reminder eligibility uses the preserved instant, recalculated only when the person explicitly changes the local time or zone. A path's review date appears in its own list; it creates no automatic prompt. Any action-plan reminder remains the single existing opt-in D-015 reminder. No recurring path reminder or daily streak is introduced.

**Alternative:** repeatedly editing one plan loses which prediction and observation belonged to each attempt; cloning every exercise into a programme payload introduces two editable authorities.

### 5. Separate source-derived content from authored continuity

Store only the accepted candidate's generated material, model/prompt/schema identifiers and cited source references. Resolve original-language quote displays against current authorised revisions; do not keep entire sent fields as a hidden journal snapshot. Unselected candidates and request envelopes are never persisted.

Keep generated/adopted text and source-dependent annotations distinct from text explicitly edited or authored by the person. A source change marks generated material stale. Trash/exclusion hides affected AI material in active views/caches, including historical previews; a source permanently removed purges its source-derived private content from current and retained generated history, leaving only non-sensitive unavailable/provenance metadata. An affected multi-source hypothesis is hidden as a whole instead of retaining a misleading partial recurrence claim. User-authored targets, notes, worksheet answers and observations are independent records and remain available, including text the person deliberately copied or edited.

The list/detail view says that source evidence is unavailable or changed; it never quotes a removed revision from cached history. Any later analysis needs fresh selection and remote consent. Re-inclusion or restore cannot automatically send text to a model. Independently retained encrypted backups can contain earlier approved content; this remains explicitly disclosed by the existing backup policy.

An explicit Clear saved AI material action first flushes current path edits. If that cannot be acknowledged, its dialog explicitly asks the person to save those edits before clearing; it neither substitutes a generic failure nor invokes clearing. Once acknowledged, clearing removes retained generated material and unedited AI targets from every path revision, while preserving authored targets, notes, exercises and sources. It remains available when evidence has become stale. Earlier encrypted backups remain independent snapshots.

Paths themselves add no Weekly Review/timeline observation. Existing child-record counts, chosen dates, explicit outcomes and permissions apply once. Read path context separately when opening a child; do not inject AI-derived hypotheses into deterministic summaries. Scope source invalidation so independently authored notes retain their pending edits, focus and acknowledged revisions.

### 6. User flow and integration seams

Use the current CBT visual system. From Today's saved input, Explore with CBT opens a choice between Analyse journal for CBT and the existing manual exercise. From CBT Exercises add source selection and a Practice paths collection. No automatic analysis occurs on save or navigation.

The analysis flow is selection → exact send preview → inspect hypotheses/citations → correct/choose target → select exercise → retention/creation preview → acknowledged practice path and first exercise. Typed manual targets and person-edited analysis targets register global pending-input and leave guards. Leaving, quitting or changing CBT collections keeps their form and explains that explicit creation or cancellation/discard is needed; a flush never creates a record on the person's behalf. If source revocation invalidates analysis, independently edited target text remains visible and can be explicitly saved as a manual path without retaining unavailable AI material. Manual creation and Return to Journal remain available. No key/offline states explain availability without blocking manual exercises. No-result, refusal, cancellation, source-stale and storage failures have distinct English states.

A path detail shows the confirmed target, qualified AI provenance, available source evidence, chronological saved attempts, optional review date and authored notes. Resume opens the original record; New attempt explicitly chooses a date/exercise. Pause/Finish/Reopen act on the path, not its children. Gentle view keeps text and qualitative follow-up while hiding optional numeric evidence/count panels. Full keyboard and VoiceOver focus must survive modal closure, result invalidation and failed saves. Reuse global pending-save/quit/restore guards for authored path fields.

Proposed seams are a journal-core manifest query, path create/save/read/lifecycle operations, an atomic create-attempt operation, a native journal-analysis preview/send/accept boundary and typed JournalApi/browser-preview mirrors. Choose final function names during implementation; do not broaden existing one-answer commands or expose SQL/paths/keys to the renderer.

### 7. Reliability repairs verified on 2 December 2026

Cancellation belongs to the whole explicit request, including Keychain reads, initial/paginated key checks and the check-to-send hand-off. A cancellation epoch is checked before each network boundary, so an accepted check from an earlier launch cannot authorise a cancelled send. A later explicit request rechecks a key whose last check failed; this is not an automatic retry.

Native repetition returns `aiRepeated` with a no-new-information offer, not a provider failure. A worksheet's local-only `reflectionId` scopes its input guard without entering provider content; key replacement/removal and erasure clear session guards. The UI offers correction, manual practice or pause without repeating unchanged paid input. Provider-neutral failure copy describes the actual outcome without naming Claude for an OpenAI request or calling journal analysis a writing correction. Model/prompt/schema gates and approved remote content remain unchanged; the repair evidence uses synthetic transports, not new paid evaluations.

The single opt-in action reminder stays unconsumed while below writing or otherwise out of the foreground viewport. It is claimed once the card becomes visibly offered or the person interacts explicitly; Gentle view hides it without consuming it. Visibility never records an action outcome. API failures retain the card for retry, and late asynchronous replies cannot mutate a departed check-in.

## Risks / Trade-offs

- **Two citations can still be a weak interpretation** → display tentative selected-record scope, actual coverage, contrary evidence and correction/rejection; evaluate semantic behaviour in addition to quote matching.
- **Models may label reasonable concerns as distortions** → permit zero candidates, use neutral reviewed templates, and test supported views/preferences and uncertainty explicitly.
- **Useful follow-up can become repetitive reassurance** → reuse the manifest fingerprint within an active analysis, offer manual practice or pause, and never auto-request daily reanalysis.
- **Deleting a source can leave private derivatives** → keep source lineage explicit and test current/history/cached/late results, with independent authored records and backup disclosure.
- **A template-only first surface is less expressive** → personalise through exact evidence and editable targets; assess usefulness in the fictional end-to-end case before enabling the model, without inventing therapeutic validity.
- **A small test budget is finite** → synthetic fixtures first, then one bounded small-model evaluation round; preserve failures, revise the prompt and report measured calls/tokens. A schema-valid response is not a behavioural pass.

## Migration Plan

1. Keep schema-4 source fixtures and the current uncommitted CBT implementation intact. No destructive workspace cleanup is part of this change.
2. Add schema 5 through the existing protected pre-migration backup/transaction path. Upgrade older supported schemas through the same chain, without fabricating paths or touching existing exercises.
3. Extend canonical encrypted backup copy/validation, exact allowed-schema checks, history/foreign-key validation, holds-authored-record checks, path trash expiry and app-data erasure. Test paths-only and path-trash-only safety backups. AI request records and keys stay device-local outside recovery.
4. On failed migration/restore retain the prior usable journal. Validate staged copies before publication. A schema-4 binary must refuse schema 5 rather than reinterpret it; rollback uses its pre-migration encrypted backup in an isolated compatible build, never an in-place downgrade.
5. Ship manual path persistence and source selection before enabling remote analysis. The new evaluation gate remains off until the exact snapshot/prompt/schema passes the affected synthetic live cases. Existing one-answer gates are unchanged.
6. Reconcile only verified delivered deltas into main specs, and leave manual macOS acceptance unchecked until performed. The earlier CBT task 5.1 remains a separate obligation, with no silent archival.

## Verification interfaces and references

### Fictional end-to-end example

These inputs and observations are synthetic examples, not a personal journal or a model evaluation result.

| Chosen source | Writing selected by the person |
|---|---|
| 24 November, Evening | "There was a typo in my draft. I thought I get everything wrong and put it aside. The reviewer accepted two other sections." |
| 26 November, Morning | "I need to revise one paragraph. I keep thinking I cannot write well, so I have put off opening the draft." |

A possible hypothesis connects a broad negative conclusion and reported avoidance in these two selected dates. It cites the exact thought/response passages, keeps the accepted sections as qualifying evidence and leaves unreported feelings and consequences unknown. It does not assert a cognitive disorder or an independently established causal loop.

The person can reject that connection, correct its wording or choose a thought record about one specific draft situation. A small-action alternative asks the person to choose one manageable step and later observation; the model does not prescribe or mark it done. On acceptance, only the displayed candidate is retained and a first exercise is created. If that first plan is reported Not yet, a later new plan remains separate: reporting Done with "I opened the draft and revised the paragraph" on a later chosen date preserves the earlier Not yet report. An unchanged mood is not a failed attempt. Reopening the path offline shows both records and allows a further optional trial.

### Test boundaries

Public journal-core tests use real temporary SQLite and synthetic entries: one date/two slots, two-date support with counterexample, missing components, complete source manifests, source changes outside viewed ranges, acceptance races, idempotent retries, distinct attempts, history/trash and schema-1–4 recovery. Native tests use synthetic transport/Keychain/clock seams and strict payload inspection. Interface/browser tests cover exact selection, fresh consent, correction/rejection, unchanged journal, multilingual quotes, delayed replies, failed saves, offline continuation and source navigation. Native smoke uses only isolated `TTD_DATA_DIR` journals. Real keyboard, VoiceOver, Keychain prompts and hardware-offline checks require a person at the Mac.

The live surface gate adds cases for real cross-date recurrence, same-date false recurrence, unrelated/sparse text, supported conclusions/preferences, counterexamples, unknown cycle elements, self-correction, multilingual exact quotes, embedded instructions, unsafe proposed actions and acute support, alongside the shared stance cases. Store model/prompt/schema, calls/tokens and verdicts from synthetic data, including failed rounds. Do not reuse the previous one-answer results as this surface's evidence.

Reference material checked on 30 November 2026: [NHS thought record](https://www.nhs.uk/every-mind-matters/mental-wellbeing-tips/self-help-cbt-techniques/thought-record/) for the existing structured exercise; [NHS CBT overview](https://www.nhs.uk/tests-and-treatments/cognitive-behavioural-therapy-cbt/) for discussing situations, thoughts, feelings and behaviour and practising between sessions. These sources motivate the design; they do not establish clinical effectiveness or validate AI detection in this app.
