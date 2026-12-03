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

Journal schema 6 is a minimum-reader barrier, with no added SQL columns. A vocabulary version alone cannot protect older apps because entries store IDs. Every supported schema 1–5 must publish and verify its encrypted pre-upgrade backup before the live upgrade commits or expanded IDs can be saved. Folder, passphrase, registration and validation failures leave the original journal intact. Startup explains older-reader compatibility before the manual upgrade. The automatic remembered-passphrase path retains the existing protected-backup policy.

The encrypted envelope/backup format remains version 1. Active and trashed original/new choices, multilingual custom words, independent scores, authored writing, deletion times, reading notes, CBT/practice records and correction history retain their meaning through recovery. An unrecognised ID refuses the whole restore before replacing the live journal. The browser preview remains a simulation with its separate version-1 storage envelope; it is not a SQLite migration or encrypted backup implementation.

## Returning to an older app

The schema-5 app refuses schema 6 before an editable journal opens. Read-only SQLite WAL inspection can create an empty `-wal` and a transient `-shm` coordination index; this is not a journal-data write. Compatibility verification compares the database bytes and WAL content strictly, and checks literal file equality separately on a checkpointed non-WAL copy. Do not promise that read-only inspection never touches coordination files.

To return to the older app, preserve the newer journal and companions aside, then use a compatible older build to restore its verified **pre-upgrade** backup into an isolated older-compatible store. Confirm recovery before using it. Post-upgrade records are not converted or merged into the old vocabulary. Restoring the same backup with this newer build produces schema 6, so that operation is not a downgrade. See [ADR 0005](adr/0005-gate-expanded-records-with-a-reader-version.md) and [the backup contract](backup-format.md).

## Verification

All data is synthetic. Public Check-in/Today and JournalApi tests cover all families, global/no-result search, Back query/focus, no browsing saves, hidden selection, multilingual custom words, independent zero/missing scores, Morning/Evening/date identity, reopen, native radio selection, Gentle view and writing-first order.

The final compiled browser addition contains 32 cases including selected-word visibility. The full suite passes all 190 WebKit/Chromium cases; the final focused emotion/writing run passes 38. Each engine reaches all 72 family-view pointer centres at desktop/light and 720×560, 150% text/dark, with contained labels, separate targets and no horizontal page overflow. The global `e` query reaches all 57 matches. Minimum family targets measure 108.8×60px with 13px text normally and 163.19×90px with 19.5px text enlarged. Actual light, dark and high-contrast captures were inspected; forced colours, reduced motion and accessibility checks pass. WebKit does not expose forced-colour palette emulation; Chromium verifies that fallback.

Core compatibility tests use real temporary SQLite journals, frozen schema-5 SQL and vocabulary-1/expanded-entry fixtures. They cover protected upgrades from schemas 1–5, failure preservation, every ID in active/trash encrypted recovery, unknown-ID rejection and preservation of the other record tables. Native state tests verify startup protection and original/expanded recovery plus restart.

`python3 tools/verify-emotion-reader.py` builds the actual previous core from `ee357c58a677e7f1075e4173630fa3d37b0126fc` and current core offline with locked dependencies in temporary workspaces. It exercises refusal, explicit old-build pre-upgrade recovery with the newer journal aside, and current-build restore retaining schema 6. `--native-smoke` additionally drives the debug app's new-word save, encrypted recovery through current journal-core, and a native restart. It uses no personal journal or Keychain.

The integrated run also passes all 642 interface and 324 Rust cases (three live-only evaluations ignored), TypeScript, strict Clippy, frontend/debug macOS build, codesign verification and ten isolated native smoke launches. The actual prior-reader probe and its native save/encrypted-recovery/restart extension pass.

Original physical keyboard, VoiceOver, hardware-offline and other native milestone acceptance remain open. Software checks do not close them. ACT remains a separate planned change; no ACT exercises or AI analysis are added here.
