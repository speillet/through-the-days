# Expand emotion vocabulary with search and quadrant focus

## Why

The person wants more nuanced emotion words without enlarging the compact cloud below writing. They confirmed 72 emotions, local search and quadrant zoom, allowing a familiar overview and more precise choices without crowding every word into the circle.

## What Changes

- Expand the original English vocabulary from 36 to 72 words, 18 per existing family, while preserving all version-1 IDs, labels, descriptions and family assignments. [vocabulary.md](vocabulary.md) proposes the exact new copy for review.
- Keep the original nine words per quadrant in the compact overview. Labelled family controls open all 18 words of one quadrant in the same compact surface; local case-insensitive label search reaches all 72 words regardless of the current zoom.
- Keep geometric word identities, family colours, descriptions, explicit non-colour selection and keyboard access. Browsing, search and zoom save no answer; the chosen summary, Clear and custom text remain available when a choice is filtered out.
- Preserve writing-first order, independent nullable scores, Morning/Evening identity, autosave and Gentle view. Search is confined to the picker and sends nothing remotely; it does not change My Journal full-text search.
- **BREAKING:** protect the expanded identifiers from older readers with a minimum-reader barrier and a verified pre-upgrade backup before the new writer can save them. The engineering proposal is vocabulary version 2 with schema 6 first, followed by the separate ACT change at schema 7; confirm that sequence against the actual baseline before implementation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `daily-check-in`: additive vocabulary, compact representative overview, quadrant focus and local search without implicit selection.
- `local-persistence`: protected vocabulary-reader compatibility, preserving old and new identifiers through upgrade and encrypted recovery.

## Impact

This is a milestone-1 check-in refinement after `refine-feeling-controls`, before the separate phase-3 extension `add-act-practices`. It depends on the existing journal authority, versioned vocabulary, protected migration/recovery and writing-first controls. Original README requirements in README_THROUGH_THE_DAYS.md §§4.2, 5, 10–12, 14.1 and 19.3 remain controlling; D-010/D-011/D-027/D-028 preserve answer ownership and D-029 records the new confirmed interaction decisions.

The bundled Rust/TypeScript vocabulary, native validation, check-in rendering, reader/version gate, recovery verification and their public tests will change. New dependencies, network requests and data collection are unnecessary. No application behavior is implemented by this planning change, and no existing milestone or native acceptance task is closed.

Non-goals are ACT implementation, AI inference from selected emotions, a combined or clinical grade, replacing the person's custom words, global journal label search, and rendering 72 tiny targets simultaneously. Vocabulary copy, exact layout and schema numbers remain engineering proposals for review; the 72-word/search/zoom product choice is settled. There is no unresolved product decision blocking this plan. A later explicit implementation request starts the apply workflow; all delivery tasks remain unchecked.
