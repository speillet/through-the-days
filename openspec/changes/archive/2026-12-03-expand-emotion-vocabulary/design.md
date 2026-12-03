# Expanded vocabulary discovery and reader compatibility

## Context

See proposal.md for the request and scope. The 72-word/search/zoom choice is confirmed in D-029, while D-010/D-011/D-027/D-028 preserve answer ownership, coloured shapes, the compact cloud and writing-first order. Reviewed definitions are in vocabulary.md; docs/emotion-vocabulary.md records implementation evidence.

Observed baseline at `e540459900618c9a588f952d027a5f25e86cebd5`:

- Rust and TypeScript share `crates/journal-core/assets/emotion-vocabulary.json`, currently vocabulary version 1 with 36 words. Rust compiles it with `include_str!`; there is no remote vocabulary service.
- Entry payloads store a string emotion ID and separate custom text, without a per-entry vocabulary version. Rust save/recovery validation and the browser-memory save boundary reject an unknown nonempty ID. Ordinary core reads deserialize the payload without validating that ID again; older UI label lookups can therefore hide an unfamiliar label before the next save fails.
- SQLite schema 5 is independent of vocabulary version 1 and backup format 1. Backup verification/restoration applies entry validation to active and trashed rows. An older reader can open a same-schema journal but cannot safely save or recover new emotion IDs it does not know.
- The current wheel destructures exactly nine positions per family before responsive CSS applies. A tenth member would throw even in the natural narrow layout. Shape paths are keyed by ID but missing paths are not currently a type-level error.
- The current maximum cloud is about 35rem at normal text size. Public tests pin the 36-word overview, nine per family, all pointer centres, descriptions, independent answers, writing-first DOM/keyboard order and encrypted recovery.

## Goals / Non-Goals

**Goals:** expand selectable nuance without crowding the starting map; keep the chosen word recoverable and visible through temporary filters; gate incompatible readers before writes; preserve the existing journal transaction and source-ownership boundaries.

**Non-Goals:** reclassifying original words, changing stored labels into copied text, creating a new journal-search index, adding inference or telemetry, implementing ACT, or forcing 72 shapes into one fixed circle. The separate ACT proposal depends on this reader-safe vocabulary foundation.

## Decisions

### Confirmed product constraints

The vocabulary has 72 words and discovery uses local search plus quadrant zoom. The compact original overview remains below writing. Search covers every English label, even outside the zoomed family. Browsing never becomes a journal answer; custom text in any language, Clear, scores, Gentle view and Morning/Evening identity remain independent. Exact copy, dimensions and schema numbers are engineering proposals for review before application work.

### Additive catalogue and representative overview

Use the reviewed vocabulary.md catalogue to prepare vocabulary version 2: preserve all original 36 records exactly and append 36 new IDs, nine per family. Keep an explicit stable set of the original nine overview representatives per family rather than assuming that any first nine array positions are the permanent product contract. Never rename, recycle or silently substitute an old saved ID.

Reuse the same bundled asset across Rust and TypeScript, updating both catalogue contracts together. Do not add a new JSON property without updating Rust's strict deserialization model. A separate dictionary service, copied external-app vocabulary and relabelling existing entries were rejected: they add ownership/compatibility costs and are unnecessary for 72 first-party choices.

### Search and quadrant navigation remain presentation state

Keep the query, focused family, return context, hovered word and keyboard-focused word in the picker. They never enter Entry, its revision, an autosave callback or a provider request. Entry continues to be the journal-core-owned whole aggregate, saved in the existing acknowledged revision transaction only after an explicit word/Clear/custom-text change.

The proposed state flow is:

```text
empty query + overview   -> original 9 shapes per quadrant
activate family          -> remember invoking control and prior query/view;
                            show all 18 family words with an empty query
nonempty query anywhere  -> search all 72 English labels, regardless of family focus
clear query              -> return to the underlying overview or family view
Back from family focus   -> restore previous overview/query and invoking-control focus
```

Search trims surrounding whitespace and performs a case-insensitive label-substring match. It does not interpret descriptions, IDs, custom text or journal writing, translate queries or call AI. This deterministic scope avoids an accidental global search or a clinical interpretation. No-result copy offers query clearing while preserving the saved choice. No matches are silently truncated.

Opening a quadrant moves focus to the selected word if it belongs there, otherwise the first available word, without checking it. Back restores the invoking family control; if it is unavailable after returning to the prior query, focus returns to search. Search typing retains input focus. The family header and Back remain keyboard reachable. Leaving the entry may reset temporary browsing state; reopening always recovers the person's recorded choice and stable shapes.

Retain the chosen-word summary, Clear and custom-text field outside the filtered results. Filtering a selected word out never clears it or substitutes a visible result. A new search match or focused-family word saves through the same independent change callback as an original overview choice. Tab/focus alone records no answer; native radio selection by Space or arrow keys retains the existing explicit form behavior.

### Geometry scales by view without shrinking text

Preserve the 36 original silhouettes and familiar overview placement. Replace the unguarded nine-index layout assumption with view-specific placement: the overview has its explicit nine representatives; the focused family and search results use naturally wrapping geometric targets with bounded vertical scrolling when needed. Every one of the 72 IDs receives an original stable silhouette and readable upright label. The same ID keeps its shape and family colour across views; positions remain stable within the same result/view context.

Keep the approximate 35rem cloud footprint as an engineering starting point. Do not impose a tiny font, clip long words, reuse empty paths or overlap targets to meet a diameter. Maintain family headings/colour orientation in the overview and clear family context in focused/search views. Narrow and enlarged text use natural reflow. Preserve visible focus, explicit check/border/bold selection, system-colour fallback and reduced-motion behavior. No continuous floating animation or moving target is needed.

### Vocabulary version and minimum reader version are separate

Follow the accepted [reader-version ADR](../../../../docs/adr/0005-gate-expanded-records-with-a-reader-version.md). Vocabulary version 2 identifies the catalogue; it is not itself a journal compatibility guard because entries contain only IDs. The delivery sequence is:

| Delivery | Vocabulary | SQLite/minimum-reader barrier | Purpose |
|---|---|---|---|
| Previous baseline | 1 | 5 | 36 original words and existing CBT/practice records. |
| This change first | 2 | 6 | Add 72-word support and refuse older schema-5 readers before writes, even without additional SQL columns. |
| Separate ACT change afterwards | 2 | 7 | Add ACT persistence through its own protected migration while retaining all vocabulary-2 IDs. |

The implementation allocation was checked at `ee357c58a677e7f1075e4173630fa3d37b0126fc`: schema 5 and backup format 1; schema 6 was free and is allocated to this vocabulary barrier. ACT schema 7 remains proposed and must be rechecked before ACT implementation; if another delivered change has consumed a number, revise both changes coherently before their dependent tasks. Do not ship new-ID writes on the old schema-5 compatibility marker. Merely incrementing the JSON version, adding frontend fallbacks, or storing an unknown ID in the custom field would leave old readers unsafe or change the person's answer.

The vocabulary step can advance only the compatibility marker; existing payload ownership and tables remain intact. Journal startup must complete the protected upgrade before exposing an editable journal. New empty journals start with the correct barrier before their first write. The later ACT step is separate and must not be used to postpone this protection until after expanded words have already shipped.

## Risks / Trade-offs

- **An older app appears to open new words but cannot save/back them up** → commit the protected reader barrier before accepting any expanded identifier; execute an isolated schema-5-reader refusal check.
- **Bumping a schema without new columns restricts downgrades** → explain compatibility before upgrading and keep the verified prior backup; this cost prevents silent answer loss or validation failures in an apparently editable old app.
- **More choices create visual overload** → retain the familiar overview and use family focus/search, with every result reachable and no arbitrary cap.
- **Filtering hides the answer or loses focus** → keep selection/custom text outside results and restore prior query/invoker on Back; test no-save behavior through the public journal boundary.
- **Long or newly added words lack geometry** → review all 72 rendered targets and both IDs/copy catalogues, including Disappointed, Enthusiastic, Embarrassed and Overwhelmed.
- **Family placement is mistaken for a correction or diagnosis** → preserve independent scores and chosen words; definitions describe felt experience without asserting that the person's circumstances are true.

## Migration Plan

1. Before implementation, verify the baseline schema/backup versions and the proposed schema-6 vocabulary then schema-7 ACT sequence. Resolve the proposed ADR against actual code; record any revised engineering sequence in both changes before dependent edits.
2. Package the reviewed additive asset, strict validation, picker discovery and reader gate together. Keep version-1 IDs valid before running any migration or verifying a pre-upgrade backup.
3. Use the existing protected upgrade for every supported schema 1–5: publish, decrypt, verify and register the original journal backup before changing the live database. Reuse the existing transaction/conflict check and staged migration validation. A folder, passphrase, verification, registration or migration failure leaves the prior journal unchanged and no expanded-ID write enabled.
4. Create empty journals at the new compatibility version. Supported old images are upgraded in staged copies before canonical validation; active and trashed entries retain IDs, multilingual custom text, scores, deletion times and all existing records. No backup envelope/format change is proposed.
5. Validate every new identifier on save and encrypted recovery, while still rejecting unrecognised IDs without partial writes or source substitution. Exercise a previous schema-5 reader against a disposable upgraded journal and prove refusal before writes with the original journal files unchanged.
6. Rollback uses the older compatible build's recovery flow to restore its verified pre-upgrade backup, keeping the newer journal and companions aside under existing recovery protections. Do not overwrite or merge post-upgrade new-ID records into a vocabulary that cannot represent them. A normal restore performed by the new app rebuilds to its current schema and therefore does not remove its compatibility barrier or constitute a downgrade. Never test this with a personal journal.

## Verification interfaces and acceptance

Use the shared catalogue contracts plus public Today/Check-in and JournalApi/native recovery boundaries; do not make a new suite for private position or search helper functions. Check the reviewed catalogue contains all 72 unique IDs, 18 per family, and that every original record matches the frozen version-1 baseline exactly. Planned tests cover:

- Overview representatives, all 18 focused-family words, global case-insensitive search from another family, no results and every reachable match, including newly added long labels.
- Hover, Tab/focus, zoom, query editing, clear-query and Back causing no entry/revision write; chosen summary/Clear/custom text surviving a hidden result, and explicit choices saving only the intended independent answer.
- Saved/reopened original and new choices, Morning/Evening independence, missing/zero scores, custom multilingual text, Gentle view and writing-first document/keyboard/visual order.
- Pointer centres and keyboard selection for all 72 shapes through their available views, narrow/enlarged layouts, both appearances, forced colours and reduced motion, with no clipping, collisions or horizontal page overflow.
- Protected upgrades from schemas 1–5, backup failures, previous-reader refusal, active/trashed original/new-ID encrypted recovery, invalid-ID rejection and explicit backup-based rollback without changing the prior live journal on failed validation.

Run the relevant existing TypeScript, interface, compiled WebKit/Chromium, Rust migration/recovery and isolated native smoke checks plus the frontend/macOS build when implementation is explicitly requested. Record actual evidence before syncing verified main specs; syntax-valid plans and old 36-word acceptance totals prove none of the new behavior. Original physical native acceptance remains open and this planning change is not archived.

## Implementation review — December 2, 2026

The full catalogue was reviewed against D-029: 72 unique IDs, 18 per family, all 36 original records equal to the frozen version-1 asset. New definitions describe subjective felt experience without asserting circumstances or diagnoses; no proposed addition copy changed. The previous-reader probe uses the actual schema-5 core at `ee357c58a677e7f1075e4173630fa3d37b0126fc`, temporary synthetic journals and encrypted pre-upgrade recovery. The browser preview has a separate simulation-envelope version (1), not a SQLite schema marker; it retains that envelope and uses the same expanded catalogue validator.

The actual old-reader WAL probe confirmed refusal with identical database bytes but creation of an empty WAL and transient SHM index during SQLite read-only inspection. Verification therefore distinguishes journal data from coordination metadata: database bytes/WAL content remain unchanged, and an additional checkpointed non-WAL probe requires every file byte-identical. Warming the files first would hide this observation and is not used. This clarifies the compatibility evidence without claiming immutable SQLite coordination files.
