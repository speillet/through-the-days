# Design for source-backed insights

## Context

This is a P2 extension of existing local search, weekly reviews, and versioned metrics, not a prerequisite for the offline journal. See proposal.md for scope. Local Looking Back, independently gated question software and deterministic Personal Patterns are implemented. The question-model evaluation remains open; D-042 local reviewed-topic retrieval is delivered below.

## Goals / Non-Goals

Keep retrieval, numerical calculation, and optional answer wording separable. The person controls source scope and saved derived material. This layer does not diagnose, predict relapse, run arbitrary tools, or update the journal and goals.

## Decisions

### Reuse the existing local search authority

Start with the journal's SQLite FTS5/search interface and approved source scopes. Store stable source type/ID, chunk ID, revision/content hash, offset convention, journal/source date, and visibility for excerpts. Optional embeddings can be introduced later as a derived local adapter, not a second journal.

Use personal-memory for retrieval and pins, journal-questions for read-only answer presentation, and personal-patterns for comparisons. Reuse existing keyword/action/goal calculations rather than asking a model to perform arithmetic. A review summary can lead to primary records but is not another observation in its own source statistics.

### Verify evidence before optional model wording

A deterministic retriever selects a bounded, authorised set of snippets. Validate every returned source ID, date, range, and quote against that set before displaying generated content. Preserve original-language excerpts; generated explanations are English. Scope begins with the journal and expands only to explicitly selected delivered source types.

Reuse llm-assistance's provider boundary, per-request remote preview/consent, prompt versions, opt-in payload retention, and untrusted-source protections. Give the model no mutation tool or unrestricted command execution. Failure returns source-linked local search/counts instead of invented reassurance.

### Preserve privacy while tracking freshness

Use source revisions/fingerprints and engine/prompt versions in insight_runs metadata. Store an answer or raw payload only when the person chooses to retain it. Metadata is not a raw-text archive. Delete or invalidate chunks, quotes, cached answers, embeddings, and pins when a source is removed or visibility is revoked. Reproducibility holds while authorised revisions exist; it cannot justify retaining deleted text indefinitely.

Pinned memories are local source-linked cards with editable titles and removable derived excerpts. User-authored notes stay separate from generated answers; neither automatically becomes an approved win or goal event.

## Risks / Trade-offs

- Search relevance is not factual verification: quote matching, modest wording, exact source dates, and visible uncertainty remain mandatory.
- Snapshot retention can undermine deletion: retain version metadata by default, invalidate sensitive projections, and make any content-retention choice explicit.
- Sparse or biased entries cannot support broad generalisations: select and document minimum-evidence rules before association displays; show actual coverage.
- Optional embeddings increase private derivative data: keep them local, rebuildable, source-scoped, and independently removable.

## Migration Plan

Add versioned derived indexes and source-linked pin/result metadata after the relevant authoritative records exist. Rebuild derivatives from authorised sources. Test edits, trash, permanent deletion, visibility changes, and method-version changes using synthetic data before enabling the views.

## Decision gates

Before implementation, document retrieval offsets/normalisation, bounded query/context sizes, minimum evidence for associations, and any optional model choice. These choices refine this P2 draft and must not widen default source scope or weaken per-request consent.

## First local delivery slice

Start with Looking Back and source-linked pins. This slice performs no model
request and produces no generated interpretation. Ask My Journal, interpretation
feedback and Personal Patterns remain separately tracked work. D-018 excludes a
local model adapter; no new model or embedding installation is introduced.

The retrieval contract uses the existing disposable SQLite FTS5 search engine:
literal quoted query parts, Unicode case folding, Latin accent folding and the
existing Han/kana/Hangul/Thai character separation. It never accepts FTS operators
from input. A request requires an explicit inclusive journal-date range (at most
36,600 days), a nonblank query of at most 256 UTF-8 bytes and optional slot. Its
scope is active journal entries included in insights, using D-017 fields and only
permitted wins. Dates use the journal's four-digit year range 0001–9999.
Candidate input is bounded to 4,096 nonblank fields and 8 MiB of UTF-8 field text;
oversized scopes are refused rather than partially searched. Other source types
are refused rather than silently searched.

Each matching field must contain every indexed query part. Show at most five
field excerpts, newest journal date first, then Morning/Evening, entry ID and
field ID. Coverage states eligible entries/recorded dates and matching fields;
it is not evidence that an unmentioned experience never occurred. A token-free
or unsupported query returns no evidence, not generated reassurance. No episode,
pattern, cause, improvement or statistical association is inferred by retrieval.
D-041 resolves the local pattern minimum before task 3.1: fourteen distinct comparable recorded dates per group and measurement, separately for Morning and Evening.

An excerpt preserves exact original text, bounded to the first indexed match and
up to 64 Unicode scalars of context on each side, capped at 384 scalars overall.
Its original half-open UTF-16
field offsets, entry revision and SHA-256 field fingerprint are authoritative.
FTS highlight markup is decoded only against the exact indexed text; inserted
script-separation spaces cannot become invented source text. Results are rebuilt
from current records; no result/snippet cache or second persistent index exists.

Pins retain person-authored title, visibility, optimistic revision, creation
identity and the immutable source pointer, without copying excerpts. Resolve
quotes only from the same currently permitted source revision. Changed or revoked
sources yield metadata with no excerpt. Deleting a pin never changes its source;
content-free creation/deletion identities prevent delayed creation retries from
resurrecting it. Schema 12 requires protected upgrades, a frozen schema-11 fixture,
canonical encrypted recovery and native protection for card-only/identity-only
journals. Corrupt pin metadata must not block independent journal writing.

Verification uses the existing Journal facade, typed native/memory ports and App
journeys, with temporary SQLite databases and synthetic records. Gentle view
keeps authored pins and source reading available while hiding optional coverage
counts. The first local slice does not implement interpretation feedback merely
by omitting generated wording; task 2.4 stays open until delivered.

## Ask My Journal delivery

The next slice implements tasks 2.1–2.4. The person first finds up to five
Looking Back passages with explicit words/dates/slot, removes any unwanted
passage, then asks a question of that selected set. Natural-language questions
are not silently used as literal search terms. The question is bounded to
1,024 UTF-8 bytes; the chosen source context retains Looking Back's limits.

Journal builds a current manifest from the selected exact source references,
not renderer-supplied quotes. It rechecks source revisions, scope, coverage and
original offsets before preview, sending, displaying and explicitly retaining
an answer. Only journal entries are supported. Weekly summaries, CBT/ACT and
imports remain unavailable and cannot inflate original observation counts.

The first model protocol returns passage IDs and finite interpretation kinds,
not free-form quotations, dates, counts or narrative. The app supplies English
framings for recalled writing, qualifying a claim, uncertainty, a supported view,
a personal preference and correction of an earlier interpretation. Details stay
in the dated original passages. This deliberately bounds answer expressiveness
in exchange for verifiable evidence and English output, following the existing
bounded assistant protocols. Nothing is diagnosed, inferred as an event or
changed in the journal. Empty evidence, stopping and urgent human support have
separate modes. Individual interpretations can be rejected or hidden; neither
choice endorses another interpretation or creates a win.

Reuse Ai's OpenAI connection, single request coordinator, cancellation,
generation checks and metadata-only request records. Each preview is single-use,
including failed attempts, and shows the question, selected passages and every
other sent field. A separately versioned eight-case evaluation of the small
model gates this surface independently of CBT, ACT and semantic topics. No
passing real-model evaluation means no remote sending; local evidence remains.

Only an explicit Save answer retains selected interpretation kinds, review
choices, source pointers, methods and a separately chosen title. Neither the
question, search words, raw reply nor a copied quotation is retained. A scope
fingerprint over permitted entry identities/revisions makes saved answers stale
after additions, edits, exclusions or deletion in that date/slot scope. Stale
answers expose title/method metadata only. Source text resolves only for current
permitted references, so deletion never leaves a private quote archive.

Schema 13 adds answer records and content-free creation/deletion identities,
with a frozen schema-12 fixture, protected upgrade, canonical encrypted recovery
and native safety protection even for identity-only journals. Journal writes
never decode question records. Existing agreed verification seams remain the
Journal facade, Ai's injected provider interface, typed adapter parity and App
journeys. Synthetic verification is recorded in docs/ask-my-journal.md. Model activation additionally requires the real eight-case evaluation; a passing injected provider does not approve the model.


Individual interpretation feedback is owned by journal-questions, where the
wording appears. This moves the original still-proposed personal-memory feedback
requirement without discarding it or claiming local retrieval generates an answer.
Exactly repeated completed questions with the same scope/evidence are refused
within the model session; failed or cancelled attempts may use fresh consent.
The repetition memory contains hashes only and resets with connection/model state.


## Local Personal Patterns delivery

D-041 selects fourteen distinct comparable recorded dates per group, separately
for Morning and Evening and for every compared measurement. Missing scores never
count; lexical rates require word-bearing dates and nonzero eligible words.
Below the threshold, show available records and Not enough data, without a
computed comparative conclusion. This is a display rule, not statistical power.

The local slice covers tasks 3.1 and the delivered-view integration of 3.3.
The D-042 continuation below implements task 3.2; no embedding/model adapter or
paid request is part of this slice. Ask My Journal's pending real-model task 2.2
stays independent. Existing saved lexical runs keep their original versioned
metadata; comparisons are fresh temporary calculations and do not create or
rewrite runs. Future semantic rescans retain their own method-versioned runs.

Offer two explicitly chosen, non-overlapping periods, or one date range divided
by a reported preset activity (including Any reported activity). Activity groups
classify entries once, not once per matching action; No activity reported means
only no such report in that entry. Never infer inactivity from missing writing.
All ranges use the existing 36,600-day bound and four-digit journal dates.

Reuse the canonical reading aggregation for each eligible slot/group, and the
canonical keyword calculator for exact/approved-family counts and per-1,000-word
rates. A narrow read-only keyword projection resolves a current visible saved
definition without using the command that appends a saved keyword run. Method,
definition revision, approved terms, denominator/coverage and source fingerprint
travel with each result. A new calculation cannot relabel older saved runs.

Goal values are explicit opt-in as-of snapshots at each period's end, with their
actual stored rolling window, unit and time zone. They are never presented as
arbitrary period totals or summed across overlapping windows. No goal appears
without selection for this comparison; goals hidden from the Goals library are
not offered or accepted. Selection grants only this temporary local display and
does not change saved surface permissions. Activity groups do not join independent
goal snapshots or plan outcomes to unrelated entries. Period comparisons include
current permission-aware plan outcomes on each plan's chosen date, preserving
Done, Partly, Not yet, No longer relevant and unknown independently. Linked-source
exclusions propagate, and reviews/path references do not duplicate a plan.

The Journal facade remains the authority, with narrow internal reading, keyword,
goal and practice-evidence interfaces. PatternsPort exposes options and read-only
analysis; native and synthetic adapters implement the same contract. No database
migration, retained comparison or second metrics engine is introduced. UI state
invalidates on input/source changes and discards obsolete responses. Gentle view,
showScores, selected metrics, hidden keywords and goal permissions constrain the
presentation; source reading remains available. Journal text is never an action
instruction, and this view has no provider or mutation capability.

Use the existing public Journal, typed-adapter and App/browser seams to verify
known arithmetic, threshold boundaries, unequal writing volumes, missing values,
slot separation, duplicate action reports, goal clock/window semantics, unknown
outcomes, source revocation and unchanged authoritative records. Native smoke uses
a disposable development journal. The verified deterministic delivery is
recorded below; optional semantic retrieval remains separate.

Local delivery verification: nine public core SQLite cases, adapter/App tests, fourteen compiled browser cases and twenty isolated native launches pass. Full Rust workspace: 648 passed, six live-only ignored; strict Clippy and debug app signing pass. See docs/personal-patterns.md.

## Local reviewed-topic retrieval continuation

Task 3.2 first reuses saved semantic-topic projections for optional local recall.
D-018 excludes a local model adapter. No embedding data exists or is introduced;
an optional future embedding adapter would need its own consent, deletion and
evaluation contract. This slice does not introduce semantic score comparisons.

D-042 confirms accepted associations only for this local retrieval continuation.
Choose a visible saved topic and explicit dates/slot. Results are original spans
from existing analyses, not a rescan of the entire journal. Show at most five
distinct spans; preserve all supporting run identities and method/review versions
for each. Never silently pick the newest review or combine historical methods.
Rejected/unreviewed interpretations are not accepted evidence. Existing explicit
remote rescans retain their own runs through the semantic-topics authority.

Journal owns the read projection. Reading consumes narrow keyword and semantic
evidence ports; the semantic owner reuses its whole-manifest freshness projection.
Bound matching saved analysis metadata to 256 runs before reconstructing source
catalogues. Refuse larger scopes. Current selected fields, entries/dates and
words are deduplicated separately from matched spans; absent/unanalysed writing
is not negative evidence. Stable span identity is entry/revision/field/UTF-16
offsets, never catalogue-local passage IDs. Quotes resolve only from current
permitted revisions. Semantic manifest hashes cannot stand in for memory-pin
field hashes, so recall offers original-source navigation without creating a pin.

No schema migration, retained query/result, provider call or new metrics engine.
Deleting saved semantic runs independently removes this derived access while
leaving the journal unchanged. Gentle view preserves source reading and methods
while hiding optional counts. Input/source/focus changes invalidate results;
obsolete asynchronous responses cannot repopulate them. Book return preserves
the local topic/date/slot choice. Existing literal search, pins and questions
keep their own contracts.

Verification uses the already agreed public Journal, typed-adapter and App/browser
interfaces: nonliteral multilingual evidence, accepted-only filtering, duplicate
spans with distinct provenance, bounded coverage, revisions/exclusions/deletion,
read-only authorities and source navigation. Native smoke uses a disposable
journal and never connects a provider. Original manual acceptance stays open.

Reviewed-topic delivery verification: six public SQLite cases plus the existing semantic suite, four App journeys, two synthetic API cases and the semantic-change notification case. Fourteen new compiled browser cases and the added native IPC/interface recall scenario pass. Full Rust workspace: 654 passed, six live-only ignored; strict workspace Clippy, debug build and signature verification pass. See docs/reviewed-topic-retrieval.md.
