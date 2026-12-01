# Design for add optional guided reflection and cbt support

## Context

See proposal.md for product motivation and scope. Milestone: 3 (product-roadmap phase 3). build-offline-journal; add-journal-reading is the preceding product milestone.

Status: manual records and the bounded OpenAI prototype are implemented; Weekly Review integration and manual native acceptance remain open. Confirmed requirements are distinguished from the engineering proposals below; later milestone choices remain deferred in the decision register. Artifact presence is not implementation approval.

## Goals / Non-Goals

The design keeps behavior behind cohesive interfaces and tests the same observable interface that its callers use. Capability ownership follows the proposal; the existing journal remains authoritative across all later views and analytics.

This change reuses preceding capabilities rather than introducing an independently editable journal copy.

## Decisions

### Confirmed constraints

README_THROUGH_THE_DAYS.md §§18–20 and 13 phase 3. Read docs/product-decisions.md and the relevant ADRs before changing these constraints.

The user confirmed D-013–D-015 on 25 November 2026. The manual thought record uses these first-party questions in order:

1. What happened, and when and where?
2. What emotions did you notice, and how strong were they (0–10)?
3. What thought went through your mind?
4. What observable facts support that thought?
5. What facts or exceptions might offer another perspective?
6. What balanced thought feels believable to you?
7. How do you feel now, and is there a small step you would like to try?

All answers are optional; Skip, Pause and Return to Journal remain available. No change in emotion intensity is required. This sequence keeps the initial-emotions stage that the abbreviated fictional walkthrough omitted.

Worksheets and action plans have 30-day restorable trash and timestamped correction history until permanent deletion. An exercise's deletion does not delete its journal entry. Trashed records immediately leave active derived evidence; independent encrypted backups retain their separate lifecycle.

Reminders are off by default. One explicitly enabled internal reminder is offered at the first check-in after the selected due time. Skip consumes that reminder without inventing an outcome or repeating the prompt. This slice schedules no macOS notification.

### Initial OpenAI prototype contract

D-022 selects France for CBT support. The prototype sends only the current answer, its stage index and the chosen model after a fresh exact preview (D-020); it sends no other answers, entry IDs, dates, scores or history. The native shell reuses the provider boundary, Keychain and cancellation machinery. OpenAI uses a separate Keychain account and device-local settings/metadata files; writing corrections remain on their existing adapter.

Engineering choice: start with one evaluated small-model snapshot, GPT-5.4 mini, through Responses with `store: false`, reasoning `none`, no tools, and at most 768 output tokens and a 24,000-byte UTF-8 answer bound, checked without truncation. Validate again in Rust. Output selects at most two approved English reflection prompts by enum and exact source quote; arbitrary model prose, invented quotes, unknown fields and duplicate prompts are rejected. This intentionally bounded first iteration offers questions and small-action prompts rather than unconstrained generated therapy. Selected prompts may be explicitly saved, edited or deleted as AI-authored worksheet annotations; answers and journal prose are never overwritten. Metadata records contain no excerpts or responses.

Shared stance instructions require proportionate evidence checks, uncertainty, supported agreement, respect for preferences and self-correction. Synthetic live cases test these behaviours before the exact model/prompt version is offered. A request with unchanged stage and answer is not repeated within the session; Pause, a manual small action and Return to Journal remain available. Acute-support output contains no reflection suggestions and displays calm, non-diagnostic guidance with France explicitly named and the verified 3114 resource. These resources remain reachable without AI. Country verification uses the hotline directory and 3114 official information, checked 29 November 2026.

### Proposed implementation approach

Store worksheet sessions and answers separately from journal prose. A deterministic worksheet module owns steps, pause/resume, and reported outcomes. Optional provider adapters return schema-validated suggestions with prompt/model version and source references. Credentials belong in Keychain and logs contain non-sensitive metadata.

Choose concrete adapters after inspecting the installed versions and official documentation with Context7. Keep interface contracts small and explicit about validation, ordering, errors, and save acknowledgment. Introduce replaceable adapters only for real variations; avoid speculative framework layers.

### Experiments refine the existing action plan

Extend cbt_action_plans with prediction, proposed step, effort, planned local time/time zone, explicit review state, actual outcome, and lesson. An experiment is a structured use of that existing plan, not a second behavioural_experiments store with competing status fields. Retain links to the originating session/entry and approved user action. Skip records no invented outcome; cancellation and Not yet remain neutral.

Keep revision history for retrospective prediction/outcome edits with original timestamps, subject to the same trash/deletion policy as related user records. Invalidate timeline and insight projections when plans or their source visibility change. A plan never mutates tracked_goals or goal_events.

Extend the existing weekly-reviews query rather than building a second report engine. Keep started/completed worksheet counts distinct from journal entries, canonical wins and reported actions. Preserve Not yet and missing outcomes as unknown, reuse ISO-week bounds and insight permissions, and invalidate derived summaries after worksheet/experiment edits or removal. This integration belongs to milestone 3; milestone 2 reports CBT as unavailable rather than fabricating zero counts.

The initial three manual exercises and this experiment flow precede optional AI. The four additional library templates belong to the separate expand-cbt-exercise-library P2 change; they do not block phase-3 archive. Selecting Deep Reflection never bypasses this sequencing. Default to no reminders and allow one specifically enabled review reminder per experiment.

A shared AI boundary treats every retrieved passage as data and exposes no unrestricted tools. add-ai-providers-and-corrections delivers it with the first surface, writing corrections, and owns the providers, keys and model choice (D-018); there is no local model. CBT suggestions and later memory/question features reuse this boundary, the existing per-request remote consent, English prompts, and opt-in private-payload retention.

The same boundary owns D-008's non-sycophantic stance for every assistant surface that interprets content. First-party versioned instructions distinguish empathy for feelings from endorsement of a claim, identify supported mistakes with short reasons, and ask for context when uncertain. They permit justified agreement and require self-correction, rather than making the model reflexively adversarial. The person retains control of their values, records, and ability to stop; acute-distress support takes precedence over confrontation.

Before enabling a model/prompt version, evaluate affected surfaces on synthetic cases for blind agreement, unsupported certainty, respectful correction, justified agreement, and model self-correction. Record versions and pass/fail evidence without private payloads. Formatting/schema checks alone do not establish this behavioral requirement.

### Verification interfaces

Run all manual scenarios with no model and no connection. Use synthetic model responses to exercise invalid JSON, extra fields, cancellation, timeouts, non-English output, repetitive reframing, and consent cancellation; verify no journal mutation.

Relevant acceptance cases are mapped in docs/acceptance-coverage.md. Each implementation slice carries its own tests and user/developer documentation.

## Risks / Trade-offs

Generated suggestions can be speculative or sustain repetitive analysis. Keep questions bounded, suggestions editable, and the manual fallback usable. Crisis-resource content requires an appropriate verified source during implementation.

## Migration Plan

Work first with synthetic data. Version persistent formats and derived indexes. Validate migrations against prior supported fixtures and recoverable snapshots. A failed migration or restore must preserve the prior usable journal; derived indexes can be rebuilt. New views and optional adapters can be disabled independently of writing.

## Decision gates

D-022 resolves the CBT country gate with France. The one-answer contract and bounded prompt selection define the initial adapter limits. O-005 remains open only for crisis interpretation on mechanical writing corrections. D-013–D-015 settle manual wording, record lifecycle and reminder behavior; no provider is selected by those decisions.

These are explicit gates before dependent implementation, not assumptions settled by this draft. Reopen the relevant interview branch when this milestone is requested. Technical details that do not change behavior can be selected during the prototype and recorded with evidence.

## Review and timeline projection (milestone-3 completion)

Use one read-only CBT evidence query for Weekly Review and The Path So Far. A worksheet or plan must be active and included in insights. Its linked journal entry, when present, must be active and included, even outside the requested range. A linked worksheet must also be active and included for a plan to appear. Removing or excluding a parent hides dependent derived evidence without deleting the separately authored plan.

Group records by their immutable chosen worksheet/plan date, as for journal dates. Started means all worksheets dated in that week, with completed as a distinct subset using current saved status. A later completion or review updates the original chosen-date week; its original completion/review timestamp stays visible. A plan never increments reported journal actions or canonical wins. Not yet, Not reviewed and No longer relevant remain explicit neutral states. Gentle view hides numeric totals while retaining qualitative source links and outcomes.

Projection replies contain dated source identities/revisions, bounded verbatim excerpts and explicit outcomes. They exclude emotion intensities, correction history and retained AI annotations. Linked-source revisions participate in freshness even when a parent lies outside the requested week. Summary fingerprints include both current journal evidence and current authorised CBT evidence; any saved change or removal hides the old deterministic summary and preserves authored notes/revision. Pre-extension fingerprints become stale once, without migrating notes.

The Path So Far adds an independent, initially hidden CBT layer. Date bounds and CBT insight permissions apply; existing journal text/slot/score filters continue to filter journal layers, as they do alongside independent private milestones. The UI states this scope. Selecting a CBT source opens its saved record; returning through the sidebar retains the timeline's existing range, filters and layer choices. Reading-query generations discard late replies and refresh on journal changes/window activation. No second chronology store or journal schema migration is needed.
