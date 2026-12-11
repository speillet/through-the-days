# Explore tags, keywords, and independent goals

## Why

The person needs to revisit themes and recognise reported actions without conflating annotations, word occurrences, interpretations, and goal progress.

## What Changes

- Deliver milestone 4 (product-roadmap phase 4).
- Deliver manual tags and exact counts first, then richer matching and independent goals with transparent units.
- Track verified vertical slices separately from the remaining phase-4 scope.
- First delivered slice: task 1.1, manual tags and source-linked reading filters; see docs/manual-tags.md.

## Capabilities

### New Capabilities

- tags-and-search: Manual and approved tags, aliases, merging, and filtered rereading.
- keyword-analysis: Auditable exact and approved lexical-family counts (D-039).
- goal-counters: Independent tracking modes, explicit lapse events, and retained history.

### Modified Capabilities

None. Existing queries retain their behavior; the new optional tag filter is owned by tags-and-search.

## Impact

Dependencies: build-offline-journal and add-journal-reading; preserve existing reading behavior.

Sources: README_THROUGH_THE_DAYS.md §§15–17, 8, 19–20.

Out of scope: Automatic diagnostic labels, inferred lapses, a single psychological score, or treating zero mentions as proof of absence.

ADR 0009 records the checked keyword normalization, counted-unit and offset rules. O-006 is resolved by D-038.

Status: local tags, approved lexical suggestions, keyword counts/families and versioned rescans are implemented and verified. Independent avoid/reduce/build goals, explicit events, audited correction and permission-aware summaries are implemented. Conditional imported-source and countdown non-mutation acceptance remain unchecked until phase 5.

## Confirmed phase-4 scope on December 10, 2026

D-038 resolves the default avoid-counter unit to completed 24-hour intervals.
D-039 confirms local functions first; semantic AI topics and model rescans are
tracked in add-semantic-topic-exploration. Remaining technical counting choices
are recorded and tested before keyword implementation. No semantic functionality
is claimed by the local slice.

The verification correction applies global Gentle view to local counters and
keyword metrics without modifying records or per-surface display choices. Source
passages, authored reasons, manual tags and explicit configuration stay usable.
