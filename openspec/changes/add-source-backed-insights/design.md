# Design for source-backed insights

## Context

This is a P2 extension of existing local search, weekly reviews, and versioned metrics, not a prerequisite for the offline journal. See proposal.md for scope. The first local Looking Back slice is implemented; questions, generated interpretations and comparisons remain future work.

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
Pattern minimum-evidence choices remain open before task 3.1.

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
