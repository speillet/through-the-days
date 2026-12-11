# Design for explore tags, keywords, and independent goals

## Context

See proposal.md for product motivation and scope. Milestone: 4 (product-roadmap phase 4). build-offline-journal and add-journal-reading; preserve existing reading behavior.

Status: the local tag, keyword and goal slices below are implemented and verified. Conditional conversation-import acceptance remains open; D-038 and D-039 record confirmed product choices.

## Goals / Non-Goals

The design keeps behavior behind cohesive interfaces and tests the same observable interface that its callers use. Capability ownership follows the proposal; the existing journal remains authoritative across all later views and analytics.

This change reuses preceding capabilities rather than introducing an independently editable journal copy.

## Decisions

### Confirmed constraints

README_THROUGH_THE_DAYS.md §§15–17, 8, 19–20. Read docs/product-decisions.md and the relevant ADRs before changing these constraints.

### Proposed implementation approach

Keep source annotations, matches, and interpreted events separate. Index versioned source text and invalidate stale results on edits. Compute goal displays from retained events and periods through one goal interface; content-analysis adapters cannot mutate goal history.

Choose concrete adapters after inspecting the installed versions and official documentation with Context7. Keep interface contracts small and explicit about validation, ordering, errors, and save acknowledgment. Introduce replaceable adapters only for real variations; avoid speculative framework layers.

### Versioned analytics reuse

Appendix INT-08 refines the existing counting methods: vocabulary/model changes create new analysis-run metadata rather than relabelling historical results. Shared calculations are consumed by personal-patterns in the separate add-source-backed-insights P2 proposal. Keyword mentions, uncertain semantic topics, and any later explicitly reported event type remain separate; no new clinical episode tracker is implied.

### Verification interfaces

Use known-count Unicode fixtures, repeated edits, tag merges, source filters, DST boundaries, two goals, accidental lapse corrections, and hidden-counter exports.

Relevant acceptance cases are mapped in docs/acceptance-coverage.md. Each implementation slice carries its own tests and user/developer documentation.

## Risks / Trade-offs

Tokenization and offset conventions can make counts irreproducible; settle them before indexing. Goal mode and day conventions must remain explicit and independently tested.

## Migration Plan

Work first with synthetic data. Version persistent formats and derived indexes. Validate migrations against prior supported fixtures and recoverable snapshots. A failed migration or restore must preserve the prior usable journal; derived indexes can be rebuilt. New views and optional adapters can be disabled independently of writing.

## Decision gates

O-006 is resolved by D-038. Choose offset indexing, multilingual tokenization and exact normalization rules before keyword implementation.

These are explicit gates before dependent implementation, not assumptions settled by this draft. Reopen the relevant interview branch when this milestone is requested. Technical details that do not change behavior can be selected during the prototype and recorded with evidence.

## Manual tag slice: checked implementation design

The first vertical slice is task 1.1, independently deliverable while keyword,
suggestion and goal choices remain open. It includes entry and date annotations,
optional types, aliases, favourites, autocomplete, rename/merge and combined
reading filters. Suggestions, keyword metrics and goals remain unchecked.

An Exploration domain owns a tag library and a narrow renderer port. The journal
facade remains the single persistence authority. Schema 8 stores one versioned
library aggregate; optimistic library revisions prevent lost edits across views.
Reading uses a tag-catalog read port, without importing Exploration storage.
Tags annotate sources; they neither change entry revisions nor imply events.

Renaming retains the former name as an alias. Merging keeps the original tag and
annotation identities with a redirect to the survivor; it does not rewrite source
history. Entry annotations follow entry identity across edits and date changes.
Date annotations follow the explicit journal date and include either saved slot.
Trash hides entries from results and retains annotations for restoration;
permanent deletion removes entry annotations in the same transaction. Independent
date annotations remain. Unknown filters match nothing.

Protected migration backs up schema 7 before upgrading. The frozen schema-7
fixture tests compatibility. Canonical restore validates the library, redirect
graph, revision and references; a tag-only journal requires a safety backup before
replacement. No real journal, networking or paid AI requests are needed.

## Confirmed sequencing (D-038 and D-039)

The user chose completed 24-hour intervals as the avoid-mode default. The stored
unit remains explicit; elapsed instants are independent of DST or display zone.
The user also chose local phase-4 delivery first. Semantic AI classification,
model evaluation and model-versioned comparisons now belong to the separate
add-semantic-topic-exploration change, rather than being silently disabled here.

## Local keyword slice: verified calculation contract

Tasks 1.2, 2.1, 2.2 and 4.1 use a pure Exploration calculation with saved Journal
sources supplied through the entry read port. ADR 0009 records the checked literal normalization, multilingual counted units
and UTF-16 field offsets, verified by public known-count fixtures.

A keyword definition owns its primary term, explicitly approved family, case
choice, visibility and optional lexical tag-suggestion rule. A separate narrow
keyword port exposes saved definitions, on-demand analysis and explicit tag
approval. Do not call providers. Suggestions never become annotations without
approval and stale source/definition evidence conflicts before assignment.

Schema 9 stores a separate optimistic keyword-library aggregate. Runs
retain method/version, bounds, counts, coverage and a source fingerprint without
copying source passages. Current reports are recalculated; entry edits, deletion,
Trash or permission changes hide stale passages immediately. Removing a keyword
also removes its run metadata. Hidden keywords stay out of derived comparisons.
Exact occurrences, family occurrences and manual annotations are never summed.

Rolling 7/30/90 days and calendar week/month show their inclusive chosen-date
bounds. Denominators include only eligible journal fields and permitted wins;
zero words give missing normalized frequency. Empty saved entries still count
as observed dates. Journal is the available corpus until the separate import
milestone provides imported sources; no ChatGPT data is fabricated here.

Published historical counts are nullable: hidden definitions or changes to the
eligible source identity/revision scope suppress numbers, while method metadata
and content-free source revisions remain distinct. This projection runs at reads;
journal writing does not depend on deserializing or mutating exploration data.
The conditional Journal/ChatGPT/Both scenario remains explicitly unchecked until
phase 5 supplies imported sources; current main specs claim Journal only.

## Independent goals: implementation and checked boundaries

D-038 uses completed 24-hour intervals by default. Each goal retains its own
start clock time, IANA time zone and unit. Explicit local calendar days count
local date boundaries. Ambiguous or nonexistent local times are refused, matching
existing action-plan clock handling. Once events exist, mode/unit/zone cannot
change; old milestone thresholds must remain, while new ones can be added.
Start-time corrections cannot exclude any retained event.

A Goals domain owns definitions, explicit events, content-free correction audits
and permission-aware reports. It does not read entry or analysis content. Its
renderer port has four operations; journal, annotation and provider ports cannot
change goals. Goal mutations emit their own refresh event without invalidating
keyword source text. Reduce totals reported occurrences; build counts distinct
reported activity dates in a labelled rolling local-day window. Neither has an
abstinence streak. Urges and commitments never start a new period.

Schema 10 stores independently revisioned goals and content-free creation-ID
ledger tombstones. An acknowledged creation/event retry returns the current
record, preserving corrections and undo. Deletion removes the goal, its events
and audit, while its identity prevents a delayed creation retry resurrecting it.
Canonical encrypted recovery validates records and retains the ledger; goal-only
journals, including ledger-only journals, require normal safety recovery.
Writing never reads or mutates this metadata.

Each surface is independently opt-in except the Goals page. A hidden goal can be
managed by title without exposing its progress. Today, the selected Calendar date
and Book View have compact permitted summaries; future dates have no forecast.
Reports contain no reasons or event notes. The export projection requires explicit
permission; file/screenshot export tools remain a later milestone. OS screenshots
cannot be blocked by this permission. Reminders are optional, one-off, in-app and
shown on the Goals page; dismissing one invents no outcome. Edited creation/event
forms block supported quit/navigation until saved or cancelled; background flush
never confirms a lapse.

Local phase-4 acceptance does not claim that phase-5 import exists. Repeated
conversation-import non-mutation is retained in conditional task 5.1. Semantic
AI remains in its separate change. Original physical Mac acceptance stays open.

## Gentle-view verification correction

The verification pass reproduced a global-visibility regression: optional pinned
goal counters and keyword statistics ignored Gentle view. Apply the existing
product-guardrails requirement (README section 24) as a display overlay. Keep
goal titles, authored reasons and explicit configuration available; hide progress,
journey/audit panels, event prompts and reminders. Current/historical keyword
counts, numeric date strips and match-total pagination are hidden while source
passages, method metadata, manual tags and navigation remain available. No goal,
keyword/run, reminder acknowledgement or per-surface visibility is saved by this
overlay. Turning it off restores the previously permitted display.
