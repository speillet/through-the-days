# Expanded vocabulary implementation plan

Implementation started on December 2, 2026 after the explicit request. Checked tasks below have evidence in docs/emotion-vocabulary.md; ACT follows separately and original physical native acceptance remains open.

## 1. Review the bounded catalogue and compatibility sequence

- [x] 1.1 Review the proposed additions in vocabulary.md against D-029, freeze the exact version-1 preservation baseline, and verify 72 unique IDs with 18 words per family before copying the approved catalogue into the runtime asset; record any copy changes in these artifacts.
- [x] 1.2 Verify the actual schema-5/backup-format-1 baseline and proposed schema-6 vocabulary then schema-7 ACT sequence against the reader-version ADR and current code; record the checked engineering decision and old-reader fixture/probe to use before dependent implementation, updating both changes coherently if a version is already taken.

## 2. Reader-safe additive vocabulary and recovery

- [x] 2.1 Deliver the additive shared vocabulary and minimum-reader gate together, preserving all original records and current payload ownership; extend the existing catalogue/save/reopen and protected-migration tests to prove new IDs are accepted only in the upgraded journal, all schemas 1–5 preserve supported content, and failures leave the original journal unchanged.
- [x] 2.2 Extend encrypted recovery through its public core/native boundary for active and trashed original/new-ID entries, multilingual custom text and unchanged authored records; verify unknown IDs fail without replacing the live journal, and update backup/recovery documentation with the implemented compatibility and retention behavior in this slice.
- [x] 2.3 Exercise the previous schema-5 reader against a disposable upgraded journal and verify refusal before data writes with identical database/WAL content, plus byte-identical files for a checkpointed non-WAL copy (read-only SQLite may create coordination files); verify explicit rollback through that older build's pre-upgrade backup recovery, preserving the newer journal aside, and document why a new-build restore retains its current barrier.

## 3. Compact discovery without implicit answers

- [x] 3.1 Replace the fixed nine-index assumption with the explicit original overview representatives and stable shapes for all 72 IDs; implement labelled 18-word family focus and Back context/focus restoration, verifying through public Check-in plus JournalApi tests that browsing saves nothing and original/new choices, Clear, scores and custom text stay independent.
- [x] 3.2 Implement local case-insensitive label search over all 72 words regardless of family focus, with every match reachable and a clear no-result state; verify query editing/clearing, off-family results, hidden selected summaries, Back query restoration and non-English custom-text preservation without a provider request, and update the picker usage documentation in this slice.
- [x] 3.3 Verify existing entry identity, Morning/Evening save/reopen, native radio keyboard selection, missing/zero/Clear, Gentle view and writing-first DOM/keyboard behavior remain intact through the public Today/Check-in tests, correcting any regression before integrated browser verification.

## 4. Integrated visual and application evidence

- [x] 4.1 Run the compiled WebKit/Chromium journeys and inspect all 72 pointer centres through overview, family focus and search, including keyboard return focus, long labels, narrow/enlarged text, light/dark, forced colours and reduced motion; record actual target/readability and no-horizontal-overflow evidence without reusing the 36-word baseline as proof.
- [x] 4.2 Run the appropriate TypeScript, interface and Rust migration/recovery checks, build the frontend and macOS app, and exercise an isolated native new-word save/restart/recovery smoke with synthetic records; record the commands/results and leave original physical native acceptance explicitly open rather than treating builds or browser checks as proof of it.

## 5. Final specification reconciliation

- [x] 5.1 Reconcile the final implementation, catalogue, version decision, README/status/acceptance coverage and affected daily-check-in/local-persistence scenarios; sync only behavior supported by the recorded evidence into main specs, retaining incomplete or later ACT scope as planned work.
- [x] 5.2 Run strict specification validation, archived-task validation and diff checks, then prepare the feature commit/PR with the compatibility/rollback limit, exact verification evidence and completed specification-reconciliation checklist; do not claim milestone or physical acceptance closure.

## Workflow follow-up

- Keep this change active while its own implementation or acceptance work remains unfinished. Archive only after delivered scope and actual evidence agree; a GitHub merge alone does not archive a product change.
- Start `add-act-practices` under its separate apply workflow after this reader-safe vocabulary foundation is delivered, rechecking the proposed next schema step before its protected migration.

## PR CI follow-up — December 3, 2026

The initial PR interface run passed 641 cases and timed out in the older small-win CRUD/insights case. Its four long text fixtures now use real paste with Enter submission; all original ownership/error/removal assertions and incremental typing tests remain. Ten independent CI-option runs, 34 related UI cases and the full 642-case suite pass locally. No product behavior, main-spec, timeout or retry changes.

The second PR run validates specs, all unit/core/native cases and 181/182 browser cases. The remaining WebKit case reaches its 30-second total budget during 57 centre clicks. Those same clicks are partitioned by family into four bounded tests retaining all 57 global results; a separate case keeps full-ID/geometry/keyboard/restart assertions. The final browser suite has 190 cases. No product requirement, timeout, retry or coverage reduction.
