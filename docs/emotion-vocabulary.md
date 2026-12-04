# Expanded emotion vocabulary

## Choosing a word

Writing stays above the optional check-in. Mood and energy remain independent, nullable 0–10 answers. The compact emotion overview keeps the original nine words in each of four families; it does not display all 72 targets at once.

- Use **Explore** on a family heading to reach its 18 words. Opening a family focuses the saved word if it belongs there, otherwise the first word, without choosing it.
- **Search emotions** searches all 72 English labels, including words outside the open family. Surrounding whitespace and case do not matter. Every substring match is reachable; there is no result cap. Search does not translate, inspect descriptions or writing, change My Journal search, or contact a provider.
- **Clear search** returns to the underlying family or overview. **Back to overview** restores the query from before opening the family and returns keyboard focus to its heading, or to search if the heading is unavailable.
- A saved word stays named in **Chosen** with its **Clear** control even when filtered out. Clearing the word preserves custom words, writing and scores. **Another emotion** accepts the person's own words in any language.

Shapes and family colours stay attached to the same words across views. Selection uses a check and bold text as well as colour. Hovering, focusing, searching, exploring and Back change no entry or revision. Click, Space or native radio arrow selection explicitly chooses a word. In Gentle view the same optional words remain available below writing.

## Catalogue and compatibility

Vocabulary version 2 is the shared bundled asset in `crates/journal-core/assets/emotion-vocabulary.json`: 72 unique IDs, 18 per family. The 36 original records are preserved exactly against the frozen version-1 fixture, including their labels, descriptions and family assignments. The reviewed catalogue is [vocabulary.md](../openspec/changes/archive/2026-12-03-expand-emotion-vocabulary/vocabulary.md). Definitions describe felt experience without asserting circumstances or a diagnosis.

Journal schema 6 introduced the minimum-reader barrier for vocabulary v2, with no added SQL columns. A vocabulary version alone cannot protect older apps because entries store IDs. The later ACT implementation writes schema 7 and keeps the same vocabulary and emotion meanings; schema 7 is now the minimum editable-reader version. Every supported live schema 1–6 must publish and verify its encrypted pre-upgrade backup before the current upgrade commits. Folder, passphrase, registration and validation failures leave the original journal intact. Startup explains older-reader compatibility before the manual upgrade. The automatic remembered-passphrase path retains the existing protected-backup policy.

The encrypted envelope/backup format remains version 1. Active and trashed original/new choices, multilingual custom words, independent scores, authored writing, deletion times, reading notes, CBT/practice records and correction history retain their meaning through recovery. An unrecognised ID refuses the whole restore before replacing the live journal. The browser preview remains a simulation with its separate version-1 storage envelope; it is not a SQLite migration or encrypted backup implementation.

## Returning to an older app

The schema-5 app refuses schemas 6 and 7 before an editable journal opens; the schema-6 app also refuses the current schema 7. Read-only SQLite WAL inspection can create an empty `-wal` and a transient `-shm` coordination index; this is not a journal-data write. Compatibility verification compares the database bytes and WAL content strictly, and checks literal file equality separately on a checkpointed non-WAL copy. Do not promise that read-only inspection never touches coordination files.

To return to the older app, preserve the newer journal and companions aside, then use a compatible older build to restore its verified **pre-upgrade** backup into an isolated older-compatible store. Confirm recovery before using it. Post-upgrade records are not converted or merged into the old vocabulary. Restoring the same backup with the current build produces schema 7, so that operation is not a downgrade. See [ADR 0005](adr/0005-gate-expanded-records-with-a-reader-version.md), [ACT recovery](act-practices.md#persistence-deletion-and-recovery) and [the backup contract](backup-format.md).

## Verification

All data is synthetic. Public Check-in/Today and JournalApi tests cover all families, global/no-result search, Back query/focus, no browsing saves, hidden selection, multilingual custom words, independent zero/missing scores, Morning/Evening/date identity, reopen, native radio selection, Gentle view and writing-first order.

At emotion delivery, the final compiled browser addition contained 32 cases including selected-word visibility. The full suite passed all 190 WebKit/Chromium cases; the final focused emotion/writing run passed 38. Each engine reached all 72 family-view pointer centres at desktop/light and 720×560, 150% text/dark, with contained labels, separate targets and no horizontal page overflow. The global `e` query reached all 57 matches. Minimum family targets measured 108.8×60px with 13px text normally and 163.19×90px with 19.5px text enlarged. Actual light, dark and high-contrast captures were inspected; forced colours, reduced motion and accessibility checks passed. WebKit does not expose forced-colour palette emulation; Chromium verifies that fallback.

Core compatibility tests use real temporary SQLite journals, frozen schema-5 SQL and vocabulary-1/expanded-entry fixtures. They cover protected upgrades from schemas 1–5, failure preservation, every ID in active/trash encrypted recovery, unknown-ID rejection and preservation of the other record tables. Native state tests verify startup protection and original/expanded recovery plus restart.

`python3 tools/verify-emotion-reader.py --profile emotion` builds the actual schema-5 core from `ee357c58a677e7f1075e4173630fa3d37b0126fc` and current core offline with locked dependencies in temporary workspaces. It exercises refusal, explicit old-build pre-upgrade recovery with the newer journal aside, and current-build restore retaining its current schema 7. `--profile act` checks the actual schema-6 reader independently. `--native-smoke` additionally drives the debug app's new-word save, encrypted recovery through current journal-core, and a native restart. It uses no personal journal or Keychain.

The integrated emotion-delivery run also passed all 642 interface and 324 Rust cases (three live-only evaluations ignored), TypeScript, strict Clippy, frontend/debug macOS build, codesign verification and ten isolated native smoke launches. The actual prior-reader probe and its native save/encrypted-recovery/restart extension passed. Current combined application evidence is recorded in [development status](development-status.md).

Original physical keyboard, VoiceOver, hardware-offline and other native milestone acceptance remain open. Software checks do not close them. [Journal-led ACT and four offline reflections](act-practices.md) are delivered separately with protected schema 7; that work leaves vocabulary v2 and the emotion controls unchanged.
