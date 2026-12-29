# Acceptance coverage

Every numbered case in the [product acceptance tests](acceptance-tests.md), linked from product-reference section 20, is assigned below. Milestone 1 is the first usable offline journal; later rows stay deferred until their milestone. Rows with cited software evidence record executed coverage; other rows are verification plans, not completed acceptance claims.

| README case | Observable behavior | Milestone | Capability and requirement |
|---|---|---|---|
| 1 | Morning and Evening stay independent | 1 | [journal-entries](../openspec/changes/build-offline-journal/specs/journal-entries/spec.md) — Two independent slots |
| 2 | One entry is enough without pressure, warnings, or fabricated scores | 1 | [journal-entries](../openspec/changes/build-offline-journal/specs/journal-entries/spec.md) — Two independent slots / One entry is enough |
| 3 | Autosave and draft recovery after restart | 1 | [local-persistence](../openspec/changes/build-offline-journal/specs/local-persistence/spec.md) — Atomic acknowledged revisions |
| 4 | Edited scores update Calendar and Trends | 2 | [calendar-reading](../openspec/changes/add-journal-reading/specs/calendar-reading/spec.md) — Consistent saved observations |
| 5 | Retrieve exact older dates | 2 | [calendar-reading](../openspec/changes/add-journal-reading/specs/calendar-reading/spec.md) — Month navigation and markers |
| 6 | Chronological long-form book reading | 2 | [book-reading](../openspec/changes/add-journal-reading/specs/book-reading/spec.md) — Complete pagination |
| 7 | Midnight, DST, and stable journal dates | 1; goal calculations in 4 | [journal-entries](../openspec/changes/build-offline-journal/specs/journal-entries/spec.md) — Chosen civil date |
| 8 | Keyboard, VoiceOver, colour independence, reduced motion | 1, then each added surface | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — Accessible original interface |
| 9 | Offline create, read, and edit | 1 | [local-persistence](../openspec/changes/build-offline-journal/specs/local-persistence/spec.md) — Local authority |
| 10 | Private content stays local by default | 1; sharing in 6 | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — Private defaults |
| 11 | Idempotent import and distinct evidence kinds | 5 | [chatgpt-import](../openspec/changes/add-chatgpt-analytics/specs/chatgpt-import/spec.md) — Idempotent provenance |
| 12 | Migration, backup, and restore integrity | 1, advanced by D-005 | [local-data-protection](../openspec/changes/build-offline-journal/specs/local-data-protection/spec.md) — Safe restore |
| 13 | Partial skippable check-in survives restart | 1 | [daily-check-in](../openspec/changes/build-offline-journal/specs/daily-check-in/spec.md) — Skippable reflection |
| 14 | Timeline ranges, both slots, gaps, navigation | 2 | [progress-insights](../openspec/changes/add-journal-reading/specs/progress-insights/spec.md) — Navigable progress timeline |
| 15 | Manual tags delivered: core tags tests, Tags.test.tsx and tags.spec.ts; local lexical suggestions verified by keywords.rs, Keywords.test.tsx and keywords.spec.ts | 4 | [tags-and-search](../openspec/changes/add-personal-exploration/specs/tags-and-search/spec.md) — Approved suggestions |
| 16 | Auditable counts, denominators, methods, reindexing | 4 | [keyword-analysis](../openspec/changes/add-personal-exploration/specs/keyword-analysis/spec.md) — Separate denominators |
| 17 | Local goals: goals.rs, Goals.test.tsx, goals.spec.ts and native goal-only safety recovery; imported countdown non-mutation remains conditional on phase 5 | 4 | [goal-counters](../openspec/changes/add-personal-exploration/specs/goal-counters/spec.md) — Explicit lapses and retained history |
| 18 | Offline resumable manual thought record | 3, before AI | [cbt-worksheets](../openspec/changes/add-cbt-companion/specs/cbt-worksheets/spec.md) — Offline thought record |
| 19 | Bounded requested AI without silent mutation | 3: corrections in 3a, CBT after manual worksheets | [llm-assistance](../openspec/changes/add-ai-providers-and-corrections/specs/llm-assistance/spec.md) — User control and bounded reflection |
| 20 | Source identity, per-request consent, approved exports | 3, 5, and 6 | [llm-assistance](../openspec/changes/add-ai-providers-and-corrections/specs/llm-assistance/spec.md) — Per-request remote consent |
| 21 | English UI even on a French Mac | 1, then each added surface | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — English first-party content |
| 22 | Multilingual original text and Unicode search | 1; search in 2; import in 5 | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — Faithful user text |
| 23 | English AI prompts, output validation, and fallbacks | 3; original copy in 1 | [llm-assistance](../openspec/changes/add-ai-providers-and-corrections/specs/llm-assistance/spec.md) — Validated English suggestions |
| 24 | Depth switching retains one entry | 1; worksheets in 3 | [daily-check-in](../openspec/changes/build-offline-journal/specs/daily-check-in/spec.md) — Writing depth preserves entry identity |
| 25 | Independent nullable progress and unchanged completion | 1 | [daily-check-in](../openspec/changes/build-offline-journal/specs/daily-check-in/spec.md) — Optional perceived progress |
| 26 | Explicit multiple wins and no double counting | 1 | [daily-check-in](../openspec/changes/build-offline-journal/specs/daily-check-in/spec.md) — User-owned small wins |
| 27 | ISO-week counts, staleness, and preserved notes | 2 | [weekly-reviews](../openspec/changes/add-journal-reading/specs/weekly-reviews/spec.md) — Local weekly reflection; Authorship and source freshness |
| 28 | Long-range layers, gaps, and reading context | 2; later layers as delivered | [personal-timeline](../openspec/changes/add-journal-reading/specs/personal-timeline/spec.md) — Long-range source navigation; Optional available layers |
| 29 | Manual experiment prediction, review, and learning | 3 | [cbt-worksheets](../openspec/changes/add-cbt-companion/specs/cbt-worksheets/spec.md) — Prediction-to-learning experiments |
| 30 | Verified personal evidence and independently gated read-only questions | 4.1 (P2) | [journal-questions](../openspec/changes/add-source-backed-insights/specs/journal-questions/spec.md) — Explicit source scope and answer evidence |
| 31 | Local period/activity comparisons: patterns.rs, patterns.test.ts, PatternsView.test.tsx, patterns.spec.ts and native patterns smoke verify per-slot/measurement thresholds, lexical denominators, current goal snapshots, unknown outcomes and read-only permissions. Reviewed-topic retrieval is verified separately; semantic score comparisons remain outside this slice | 4.1 (P2) | [personal-patterns](../openspec/changes/add-source-backed-insights/specs/personal-patterns/spec.md) — Qualified associations |
| 32 | Gentle view preserves data and integrity warnings; exploration regression covers pinned goals, reminders, keyword statistics and restored choices (Goals.test.tsx, Keywords.test.tsx, exploration-gentle.spec.ts and native reading smoke) | 1, then every delivered surface | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — Gentle view |
| 33 | Independent clearing and source-deletion propagation | 1, then each derivative feature | [product-guardrails](../openspec/changes/build-offline-journal/specs/product-guardrails/spec.md) — Independent derived-data control |
| 34 | Selected private formats and idempotent round trip | 6 | [private-data-portability](../openspec/changes/ship-macos-and-approved-exports/specs/private-data-portability/spec.md) — Versioned identity-preserving round trip |
| 35 | Untrusted source instructions and opt-in payload retention | 3; questions in 4.1 | [llm-assistance](../openspec/changes/add-ai-providers-and-corrections/specs/llm-assistance/spec.md) — Untrusted source content |
| 36 | Supportive correction, calibrated disagreement, and self-correction | 3, then every affected assistant surface | [llm-assistance](../openspec/changes/add-ai-providers-and-corrections/specs/llm-assistance/spec.md) — Compassionate evidence-based challenge; Calibrated respectful disagreement; Shared stance instructions and evaluation |
| 37 | Requested corrections with exact consent, mechanical changes only and per-correction review | 3 (3a) | [writing-corrections](../openspec/changes/add-ai-providers-and-corrections/specs/writing-corrections/spec.md) — Spelling, grammar and punctuation only; Each correction reviewed by the person |

## Coverage requiring more than one capability

- Completion integrity and score-range scenarios add validation beyond case 2; optional pride has its separate 1–10 range.
- Case 7 includes goal-counters — Transparent time and visibility with local goals delivered; export data projection is permission-gated, while export tools remain phase 6.
- Case 12 also uses local-persistence — Safe migrations and local-data-protection — Encrypted local backups before real use.
- Case 12 also uses desktop-shell — Stored display preferences: preferences that cannot be read are kept until an explicit reset, never stop a backup and travel unchanged with it (D-016), and a restored journal keeps its backup's display preferences.
- Case 13 also uses local-persistence — Progressive autosave and errors.
- Case 20 combines llm-assistance consent, chatgpt-import source identity, conversation-analysis provenance, and approved-exports preview/approval.
- Case 22 also uses calendar-reading — Local search and filtering and chatgpt-import — Separate original-language store.
- Case 23 additionally uses llm-assistance — English adapter instructions; source-copy originality is covered by product-guardrails — Accessible original interface.

- Cases 24–35 consolidate the new/refined appendix behavior. The [appendix assessment](appendix-integration.md) maps all 22 original appendix TEST IDs without copying them into competing requirements.
- Case 30 additionally uses personal-memory — Verified dated evidence for Looking Back and pinned source cards.
- Case 34 also covers private-data-portability — Explicit private export selection and Portability does not widen sharing.
- Case 35 also uses llm-assistance — Explicit private-payload retention and English adapter instructions.
- Case 37 also uses writing-corrections — Requested corrections on three surfaces and Corrected text stays the person's own, llm-assistance — Per-request remote consent, and ai-providers — Keys only in Keychain and Off until the person connects a provider.

## Additional interview acceptance cases

| Decision | Observable evidence |
|---|---|
| D-001 | The first milestone launches locally for personal use without accounts or a hosted backend. Wider distribution remains milestone 6. |
| D-002 | Writing at 00:30 can be explicitly attached to the previous civil date; changing time zone or crossing midnight does not shift existing entries. |
| D-003 | Trash restores a free slot within 30 days, handles an occupied slot without overwriting, and supports explicit permanent deletion. Backup retention is explained separately. |
| D-004 | Privacy copy accurately describes the unencrypted application database and does not assume FileVault is enabled. |
| D-005 | A fictional journal survives backup/clean restore; wrong passphrase, corruption, and interrupted writes preserve the current journal. |
| D-006 | A clean supported Mac can restore with only the backup and its portable passphrase; Keychain storage is optional. |
| D-007 | A due daily backup runs while active, catches up next launch, and reports pending rather than success when its credential is unavailable. Writing and reading stay usable while a backup runs, even on a slow backup drive. |

## Implementation evidence

AI connection acceptance (cases 19, 20, 23, 35–37) is partial: ai::tests and keychain::tests verify key isolation, provider checks, model gating, cancellation and metadata-only records with synthetic providers and an in-memory secret store; AiSection.test.tsx and ai-settings.spec.ts cover Settings and the synthetic browser preview. PR #105's Application run 46246601694 passes core, native-shell and interface jobs, including WebKit and Chromium. No live key, model evaluation or native Keychain prompt was exercised. openspec/specs/ai-providers/ describes only this connection scope; add-ai-providers-and-corrections remains active.

Today's correction request/review is also implemented behind the evaluation gate: WritingCorrections.test.tsx, editor/corrections.test.ts and ai-corrections.spec.ts cover exact consent, accepted/rejected edits, formatting, undo and stale passages; ai::corrections, ai::evaluation and ai::tests exercise validation, refusals without a model fallback (D-021), failures and synthetic evaluation verdicts. openspec/specs/writing-corrections/ records that gated contract. No live evaluation has passed; no native model or correction action is enabled. The December 18 continuations below verify Weekly Review notes and seven-stage thought-record answers with synthetic providers. Shared interpreting-assistant closure, correction-model live evaluation, further correction providers and original native manual acceptance remain unchecked.

Keep tests at observable interfaces. Persistence and migration tests use real temporary databases; browser tests validate the React surface; native Mac checks cover the application shell, VoiceOver, and platform behavior that browser automation cannot establish.

Each task carries verification evidence for its own slice. Record the command or manual scenario, the actual result, and limitations when the task is implemented. Mark a requirement implemented only after its scenarios are verified; OpenSpec validation alone is not that evidence.

## Milestone 1 evidence

The isolated milestone-1 branch was checked on November 23, 2026 with synthetic data. `npm run check`, 416 interface tests, 147 Rust tests and 52 WebKit/Chromium tests pass. Clippy, frontend compilation and the macOS debug build pass. Three native launches verify writing/save, exact recovery after restart and English UI with French system-language settings. [Milestone 1 status](milestone-1-status.md) records commands, scope and remaining acceptance.

| Acceptance cases | Concrete evidence | Limits |
|---|---|---|
| 1–3, 7, 13 | `crates/journal-core/tests/journal.rs`, persistence/schema suites; autosave/clock/exit state tests; writing/editor browser suites. | Only acknowledged revisions are durable; native OS termination limits are documented. |
| 9–10, 12 | Core recovery/migration suites and native state tests cover coherent snapshots, wrong keys, corruption, partial writes, clean restore, daily/catch-up, recovery after failed open and managed erasure. Privacy guards exclude interface network APIs/remote assets. | OS networking disabled, actual Keychain/file dialogs and physical exFAT checks remain unexecuted. |
| 8, 21–22 | English-copy, privacy and Unicode guards; browser keyboard, reduced-motion, appearance, small-window and accessibility checks. | Automated scans do not establish VoiceOver or every native interaction. |
| 24–26, 32 | WritingDepth/GentleView/check-in/domain tests and browser writing scenarios verify the same entry survives depth/visibility changes, nullable progress and explicitly promoted wins without double counting. | Later reading-surface combinations belong to milestone 2. |
| 33 | Trash removes active source access; native erasure covers the journal, its companions, managed set-aside journals, device settings and credentials. Independent encrypted backups remain separate. | Full derivative-surface acceptance remains unchecked; future derivatives are not present here. |

The milestone-1 task file retains unfinished acceptance. Later-milestone rows in the ownership table remain plans. Verified main-spec sync is limited to entries, check-in, editor and persistence; the active change is not archived.

### November 23, 2026 audit

This historical snapshot predates the reading continuation below. The active `through-the-days-reading` worktree passed 422 interface tests, 151 Rust tests, and 62 WebKit/Chromium end-to-end tests. TypeScript, Clippy, the frontend build, and the native debug bundle build passed. Three native launches covered writing/save and recovery with English interface copy on French system settings.

| Cases | Evidence available | Remaining scope |
|---|---|---|
| 1–3, 7, 9, 12–13, 24–26 | Core journal/persistence/migration/recovery suites; frontend state/check-in/writing-depth suites; writing/editor/protection browser suites; native writing/restart smoke. | Native disabled-network run and broader original milestone integration review. |
| 4–6, 14, 22 | Rust reading queries verify Unicode search invalidation, separate slots, scored drafts and metric denominators. Reading component/browser suites verify Calendar sources and complete Book text, selection, resize, keyboard navigation and return position. | Historical 7/14/30-day ranges, empty gaps, hidden-series persistence and Enter source navigation now pass in both engines. Cross-view edit combinations and native reading interactions remain. |
| 27–28, 32–33 | Weekly notes survive save retry/navigation/restart; source changes hide stale summaries; milestones support editing/deletion; notes/milestones survive encrypted backup/restore. Insight exclusions preserve original Calendar reading. | The explicit three-entry/two-date example now passes with separate metric denominators, canonical wins and authored notes outside entry counts. Full layer/context navigation, Gentle-view combinations and complete source-removal audit remain. |
| 8, 10, 21 | Automated keyboard, privacy/language guards and accessibility suites; six reading views have no serious/critical axe violations in either appearance; native smoke preserves multilingual text with English UI on French locale. | VoiceOver, real-key navigation, full screen, native dialogs/Keychain, networking disabled, and physical exFAT backup/restore. |

Later-milestone acceptance cases remain unimplemented. Passing tests above do not establish every scenario in a mapped case. The original changes remain active and their incomplete tasks stay unchecked; the [native checklist](../openspec/changes/confirm-native-macos-checks/tasks.md) records manual checks without transferring those obligations.

### November 24, 2026 reading verification

The continuation passes 435 interface tests (39 files), 152 Rust tests and 70 browser scenarios across WebKit and Chromium. TypeScript, Clippy, frontend and macOS debug builds pass. Five native launches now include Calendar/Book/report queries, weekly-note/summary and private-milestone creation, and exact authored-record recovery in a fresh process. See [commands and limits](development-status.md#verification-performed).

The CI interface command bounds Vitest to two workers and 15 seconds per test after three multi-step scenarios hit the default five-second deadline on the GitHub runner. The root npm script explicitly forwards those options to Vitest, verified in its invoked command. The identical 435 tests pass with those settings locally; no assertion or acceptance requirement was removed or relaxed. Product specifications are unchanged by this scheduling adjustment.

| Cases / tasks | Observable evidence | Limits |
|---|---|---|
| 4–6, 14, 22 / 3.2 | `reading-consistency.spec.ts` verifies cross-view text/energy edits, denominators, retained notes, stale summaries, reduced motion and horizontal/vertical gestures. Rust/UI weekly tests distinguish mood n=3 on two dates from pride n=1 on one date. `ReadingQueries.test.tsx` rejects a late old search result. | Physical trackpad behaviour and VoiceOver remain unchecked. |
| 27–28, 33 / 4.3 | `ReadingNavigation.test.tsx` and `reading-navigation.spec.ts` cover ranges, keyboard zoom/pan, gaps, independent Morning/Evening sources, milestone layers, Book return context, weekly selection, independent custom dates and explicit recovery after a selection is removed. | Later goal/import/experiment layers are unavailable and not implied to work. |
| 10, 24–26, 28, 32–33 / 4.4 | `ReadingPrivacy.test.tsx`, `reading-privacy.spec.ts` and the Rust reading suite cover Gentle-view filter suspension/restoration, excluded entries and individual wins, true/false win filters, eligible denominators and contextual Book selections. Original owner reading, notes and backup prompts remain accessible. | No model request or imported records exist. Their later permissions remain in separate changes. |
| Authored reading persistence | `native-smoke/reading.js` and `reading-recover.js` use real Tauri commands and SQLite in a disposable development journal, alongside Rust encrypted backup/restore tests for notes and milestones. | Native dialogs/Keychain, an OS-disabled-network run and physical exFAT backup/restore remain unexecuted. |
| 27, 33 / review corrections | `ReadingQueries.test.tsx` edits notes during deferred summary success/failure, navigates away and back, and verifies current and subsequent notes persist. A one-time source-list error has a visible retry and never claims an empty week. | Synthetic deferred responses exercise concurrency; no model adapter is involved. |

All ten reading implementation slices have evidence. New task 5.1 retains the manual native reading acceptance explicitly (10/11 tasks complete); it does not transfer obligations from milestone 1 or the supplementary native checklist. Main specs now include the five verified reading capabilities. Both milestones remain active, with no archive. Worksheet counts and experiment outcomes are retained as unchecked Weekly Review integration in the subsequent CBT change.

### November 24, 2026 post-merge verification

Cases 3 and 22 cover a pause while editing a 400-paragraph Unicode entry. The post-merge run read revision 2 immediately after typing ` Fin.`. At that point the journal had saved the space. The revised component test waits for each expected document and compares all 400 paragraphs, the heading, list and quotation after reopening. [Initial CI failure](https://github.com/speillet/through-the-days/actions/runs/45349640722/job/138292568756)

The macOS app reproduced the same sequence in a disposable SQLite journal. Revision 2 contained the space, revision 3 included `Fin.`, and a fresh process recovered the entire formatted entry. The five native writing and reading checks also passed with outbound IP connections denied to the test process. The system-wide offline and physical-input checks remain open.

For case 8, the WebKit rerun reached the 30-second test deadline while scanning six surfaces together in each appearance. Playwright now reports Today, Trash, Settings, and the permanent deletion, passphrase and erasure dialogs individually in both appearances and both engines. Each of these 24 cases runs the same axe WCAG A/AA checks for serious and critical findings within its own 30-second test. [WebKit timeout on main](https://github.com/speillet/through-the-days/actions/runs/45349640722/job/138649740712)

### November 25, 2026 browser follow-up

All 24 individual audits passed on the PR. Another editor scenario recovered the full Morning text after switching slots, in revision 3. Its assertion expected revision 2. A deliberate pause reproduced this in WebKit. The scenario now checks that the same entry keeps all its text and its revision advances. [Browser run and assertion](https://github.com/speillet/through-the-days/actions/runs/45455001538/job/138661934764)

Cases 8 and 12 now give each reading view, minimum-window view, manual dark appearance and recovery screen its own accessibility audit. Separate restoration tests still create the backup through the interface, exercise the warning about a failed safety backup and check the recovered entry. Playwright serves the compiled frontend. A cold WebKit load of Today made three local requests for the bundle, compared with 124 from the development server.

## CBT development preview (29 November 2026)

Manual worksheets, action plans and later reviews are covered by `crates/journal-core/tests/cbt.rs`, `apps/desktop/src/features/cbt/CbtView.test.tsx`, `apps/desktop/src/api/cbt-preview.test.ts`, `apps/desktop/e2e/cbt.spec.ts` and the two CBT native smoke launches. Native state tests verify safety backups for journals containing only CBT records or trash. `ai/cbt_tests.rs` covers the optional provider boundary and the ignored live synthetic evaluation; cases/verdicts are versioned in `ai-evaluations`. Automated scans and smoke checks leave physical-input, VoiceOver and real Keychain acceptance open. Weekly worksheet totals and CBT timeline projections are not delivered; their acceptance cases remain pending. See [CBT evidence and limits](cbt-development.md).

## CBT review continuation (30 November 2026)

Tasks 2.2/2.3 use public journal-core CBT projection/review tests, `ReadingCbt.test.tsx`, the extended `cbt.spec.ts` journeys and `native-smoke/cbt-reviews.js`. Evidence covers separate worksheet/action/win counts, neutral outcomes, parent-source eligibility outside the week, correction/deletion freshness, saved-source links, Gentle view and delayed/out-of-order query replies without losing notes or focus. The combined run passes 602 interface tests, 148 browser cases and 285 Rust unit/integration cases; the doc targets pass separately. Eight native launches pass with actual SQLite, including CBT summaries, timeline exclusion and notes preservation. Task 5.1's physical-input, VoiceOver, Keychain and OS-offline checks remain unexecuted pending the person's result; [the manual checklist](cbt-native-acceptance.md) records that limit.

## Journal-led CBT evidence (1 December 2026)

These scenarios implement D-023–D-025 and [add-journal-led-cbt-practice](../openspec/changes/add-journal-led-cbt-practice/tasks.md). The new core tests, component cases, `practice.spec.ts` journeys and independent native analysis matrix establish its software evidence; physical-key, VoiceOver and hardware-offline acceptance remain open. See [the evidence and limits](cbt-journal-practice.md). The broader original cases 8, 10, 12, 19–23, 26–29, 32–33 and 35–36 still apply.

| Slice | Observable acceptance | Evidence seam |
|---|---|---|
| Selection and consent | Select one Morning entry or fields on several dates; exclude other fields; cancel or change a source after preview; no send or silent widening. | Public journal manifest tests, native payload inspection, interface/browser flow; tasks 1.1–1.2. |
| Evidence and uncertainty | Two slots on one date cannot establish cross-date recurrence; unrelated or supported concerns produce no forced pattern; qualifying quotes are considered and unknown cycle elements remain unknown. | Native structural/semantic fixtures and new versioned synthetic live cases; tasks 3.1, 5.1. |
| Approve an exercise | Correct/reject a hypothesis, inspect source-linked reasons, choose one delivered exercise and preview retained material; declining creates nothing and retries create no duplicates. | Real SQLite atomic-operation tests and native/interface/browser journey; tasks 2.1, 3.2. |
| Later practice | A later attempt has a separate date, prediction and observation; Not yet and unreviewed remain neutral; pause/reopen and offline continuation work without a key. | Public persistence tests, browser journeys and isolated native smoke; tasks 2.1–2.3, 5.2. |
| Revoked or changed source | Edits, exclusions, trash and deletion hide affected AI material/current/history/cached excerpts; delayed replies cannot revive them and authored notes retain their text/focus. | Core lineage and late-result native/UI tests; task 4.1. |
| Recovery and counting | Paths-only/trash-only journals receive safety backup; invalid links fail restore safely; linked exercises count once and never fabricate actions/wins. | Schema-1–4 recovery fixtures, native restore and existing projection tests; tasks 2.2, 4.2. |
| Native delivery | New selection/consent/path journey works with physical keys, VoiceOver, actual Keychain and networking disabled for later practice. | Pending: person-recorded physical-key/VoiceOver/Keychain-prompt/OS-offline results; task 5.3. |

## Feeling-control presentation (1 December 2026)

[improve-feeling-dials](../openspec/changes/improve-feeling-dials/tasks.md) adds numbered mood/energy dials and family-wheel navigation to the existing check-in authority. Public check-in tests verify that browsing a family writes no answer, focuses the existing selection (or first word), and keeps scores/another-emotion text independent. Existing zero/Clear, saved-slot/restart, keyboard, Gentle and missing-value tests retain their assertions.

Verification: 610 interface cases and 156 compiled WebKit/Chromium cases pass, including the existing accessibility, minimum-window, keyboard and Gentle checks. Direct browser inspection covers red-to-green energy 10, zero → arrow-key 1 → Clear, light/dark, 720×560 with 150% text, family focus and forced-colour/reduced-motion emulation. The narrow enlarged-text view has no horizontal page/main overflow. Decorative colours switch to system controls in forced-colour mode. This is automated/browser evidence, not physical VoiceOver acceptance; the original milestone's manual checklist remains open. See development status for the signed native build/smoke result.

## Compact scores and geometric emotion cloud (D-027)

This section records the 1 December baseline before D-028 reduces the cloud and puts writing first. Its target measurements and build results describe that larger layout.

[refine-feeling-controls](../openspec/changes/refine-feeling-controls/tasks.md) refines the preceding D-026 presentation. Mood/energy become compact native numbered strips; all 36 original words move directly into four labelled quadrants as stable, distinct geometric bubbles. Every shape has a family-coloured fill at rest, stronger hover/focus illumination and a persistent non-colour selection marker. Public Check-in coverage preserves missing/zero/Clear, independent scores, custom emotion text, Gentle view and explicit selection even when the chosen word differs from the score quadrant. Hover and focus expose descriptions without saving an answer; a regression test verifies that leaving another hovered bubble restores the focused word's description.

Software evidence: the 610-case interface run, 27 focused Check-in/Gentle cases, all 158 compiled WebKit/Chromium journeys and the final 14-case writing rerun after the fill/focus changes pass. The new browser journey clicks all 36 bubble centres in both engines, rather than only programmatically selecting the radios. Direct 720×560, 150%-text and dark pointer checks also reach every word without horizontal overflow; measured targets are at least 132×78px in the narrow enlarged view, with no label overflow. Actual light/dark/active fill/text contrast is at least 8.41:1 / 5.07:1 / 5.65:1. Final forced-colour/reduced-motion captures verify a readable selected word after correcting its text backplate. Browser keyboard checks using native radios pass zero → ArrowRight 1 → Clear and energy 10. Final signed debug/release builds include the forced-colour/centre corrections and pass strict codesign verification; all ten isolated native smoke launches pass with disposable journals. Main check-in specs now describe the verified behavior. These checks do not discharge the original physical-key, VoiceOver or hardware-offline acceptance tasks.

## Writing-first reflection order and smaller cloud (D-028)

The follow-up in [refine-feeling-controls tasks 5–6](../openspec/changes/refine-feeling-controls/tasks.md) puts writing before optional reflection in visual, document and keyboard order across writing depths and Gentle view. It reduces the cloud maximum to an engineering target of 35rem while retaining all 36 word choices, coloured geometric shapes, hover/focus descriptions, explicit selection and independent saved answers. Natural quadrants reflow instead of shrinking the original word text to fit.

The 610 interface and 158 compiled WebKit/Chromium cases pass; the final focused writing/small-window rerun passes 24/24 after the geometry correction. The public Today keyboard regression is red before moving the writing element and green afterward. Browser cases assert both document order and vertical writing-before-check-in position at normal/narrow widths, Quick/Daily/Deep depths, Gentle view and 150% text.

Fresh measurements verify a 560px cloud, compared with about 702px in the baseline capture, and unchanged 13px normal word text. Centre-point selection of all 36 choices passes without selected label wrapping; the smallest wide target is 78×42px, and pairwise input rectangles have no overlaps at a 0.5px tolerance. At 720×560, dark appearance and 150% text, every choice remains reachable, writing ends above check-in, no horizontal overflow occurs and the smallest target measures 132×78px. Forced-colour/reduced-motion inspection keeps selected Discouraged on one readable line. Latest debug/release builds, strict codesign verification and all ten native smoke launches pass with disposable journals. Main specs and their Purpose now describe the verified writing-first behavior. D-027's larger-cloud measurements remain historical. Original physical-key, VoiceOver and hardware-offline acceptance remains open; no change is archived.

## Verified expanded-emotion software (D-029)

[expand-emotion-vocabulary](../openspec/changes/archive/2026-12-03-expand-emotion-vocabulary/tasks.md) delivers the additive 72-word catalogue. [Detailed software evidence and compatibility limits](emotion-vocabulary.md) distinguish this work from original physical native acceptance.

| Delivered slice | Observable acceptance | Verification boundary |
|---|---|---|
| Additive vocabulary | All 36 v1 IDs/labels/descriptions/families survive; all 72 unique IDs have valid original English definitions and geometry. Unknown IDs still fail without changing saved answers. | Shared vocabulary fixtures and public JournalApi validation. |
| Compact discovery | Overview preserves familiar choices, family focus reaches all eighteen words, and local picker search finds the complete catalogue. Exploring/searching saves no answer; selected summary, Clear, scores and custom text persist when the word is filtered out. | Public Check-in acknowledgement and compiled pointer/keyboard journeys, including narrow/enlarged layouts and long new labels. |
| Recovery and old readers | Old entries/backups still open in the new build; active/trashed new-ID entries restore exactly. An unsupported older reader refuses the upgraded live journal before writes; rollback preserves the newer journal and uses a compatible older build with the pre-upgrade backup. | Real temporary SQLite, encrypted recovery fixtures and isolated native smoke. |

These checks have their own 72-word evidence, separate from D-028's earlier 36-word measurements, and do not close original native acceptance. Picker search does not expand My Journal's free-text search contract.

Integrated verification passes 642 interface, 190 compiled WebKit/Chromium and 324 Rust cases (three live-only evaluations ignored), plus TypeScript, strict Clippy, frontend/debug macOS build, strict codesign verification and ten native smoke launches. The reproducible actual-old-reader probe verifies refusal and explicit old-build rollback; its native extension saves Overwhelmed, restores encrypted content through journal-core and verifies native restart without Keychain/personal data.

All 72 family targets are independently clicked in each browser at desktop/light and 720×560,150%/dark; labels fit and neither targets nor page overflow horizontally. Minima are 108.8×60px/13px text and 163.19×90px/19.5px text. All 57 global `e` matches remain reachable. Forced colours/reduced motion/accessibility checks and actual screenshots pass. The Grounded focus regression is red in both engines before revealing the scrolled word and green afterward, retaining exact saved revision. SQLite read-only inspection may create empty WAL/SHM coordination metadata; database bytes/WAL content are unchanged, and the checkpointed-copy check preserves every file literally.

## Delivered ACT software coverage (D-030–D-031)

[ACT delivery](act-practices.md) records the verified journal-led and offline scope. D-031 approves the exact four immutable version-1 contents; D-043 subsequently approves the additional P2 library contents; its separate implementation evidence is below. The new tests exercise ACT-specific boundaries rather than relying on earlier CBT totals.

| Delivered slice | Observable acceptance | Evidence boundary |
|---|---|---|
| Bounded manual practice | Four reviewed templates preserve optional steps, authored language, pause/resume and original question versions without a model or required improvement. Legacy seven-answer records keep their meaning. | Public `tests/guided.rs`, immutable template fixture, `GuidedRecord.test.tsx`, compiled `e2e/act.spec.ts` and isolated native ACT scripts. |
| Journal-led ACT | Visible ACT/Both selection uses exact selected inputs and fresh consent, inspectable/corrigible evidence and at most two AI proposals per hypothesis across methods. A separate manual choice within the requested approach sends no extra request. Values and records are never assigned automatically. | `JournalActAnalysis.test.tsx`, native `journal_act_tests.rs`, public acceptance contracts and twelve passing synthetic `journal-act-cases-1` live evaluations. Only the recorded model/prompt/schema combination is enabled. |
| Follow-up and projections | Separate dated guided attempts and independently confirmed plans preserve explicit outcomes. Weekly/timeline excerpts identify the template; source revocation hides generated evidence while retaining authored values and focused notes. | Shared permission-aware evidence API, `ReadingAct.test.tsx`, guided/practice public tests and compiled offline/source-revocation journeys. |
| Recovery and retention | Guided-only/trash-only/path-only data triggers safety protection. Records, histories and typed links recover exactly; malformed versions/associations preserve the live journal. Opaque operation identities prevent replay after deletion and recovery. | Protected migration, `act_compatibility.rs`, native startup/restore tests, preview parity tests and the actual older-reader probes with schema-5/schema-6 binaries. |

The integrated interface run passes 689 cases and the Rust workspace passes 346 cases, with four live-only evaluations deliberately ignored. The compiled suite and signed native smoke evidence are recorded in [ACT delivery](act-practices.md), alongside real viewport inspection in both engines for light/dark, narrow/enlarged, forced-colour, keyboard and Gentle presentation. Synthetic local transports exercise production consent, gates, parsing, acceptance and encrypted recovery without a real key or paid request. No clinical effectiveness claim follows. Original physical-key, VoiceOver, Keychain-prompt and hardware-offline acceptance remains open. Values-to-Action has one canonical ACT definition referenced by the later P2 library.

## December 2 issue-repair evidence

[The issue audit](issue-resolution-2026-12-02.md) records relevance and regression boundaries for all 23 issues #112–#134. All were confirmed; no obsolete/duplicate closure is used. Public UI/native tests reproduce the faulty states before fixes, with synthetic transport/SQLite/clock/visibility/interruption fixtures.

The integrated run passes **634 interface cases**, **158 compiled WebKit/Chromium cases** and **317 Rust cases** (three live-only evaluations deliberately ignored), plus TypeScript, strict workspace Clippy, debug macOS build and ten isolated native smoke launches. Nine recovery unit cases pass after the final verification error classification. Strict OpenSpec validation passes **32 items** and archived checks find no archived changes.

The changes preserve authored input and source privacy together: journal sources keep focus while CBT/generated material awaits checks; failed weekly reads retain the independent notes field. Backup ownership is registered before publication; only managed final files participate in retention. Earlier unmanaged files are not silently deleted. Schedules retain acknowledged instants across newer time-zone rules and recovery; explicit new choices still reject ambiguous/nonexistent times. The per-folder lock survives erasure/restore and fails closed before a denied process can mutate journal/settings/AI files.

This software evidence does not complete physical-key, VoiceOver, real Keychain, exFAT/power-cut, OS-offline or release-window-activation checks. No model was newly enabled by these repairs; the later 72-emotion delivery is recorded above and ACT remains planned.

## Reminder CI follow-up on December 2, 2026

The post-merge main run timed out looking for the reminder during full-App startup, after the same regression had passed on the PR. The test now explicitly settles React startup commits before asserting visibility and consumption. No reminder implementation, query timeout or application requirement changes. The same off-screen/Gentle/visible/Skip assertions pass in thirteen practice cases, ten independent targeted executions and all 634 interface cases using CI's worker/timeout flags. Original physical acceptance remains open.

## Expanded-emotion PR CI follow-up on December 3, 2026

The first PR #138 interface job hit 15 seconds in the existing small-win CRUD/insights case (641 other cases passed). Its long fixture texts now use actual clipboard paste and Enter, preserving additions, blank-edit feedback, independent insights, removal and exact saved answers. Per-character typing/autosave cases remain unchanged. Ten independent CI-option runs, 34 related checks and all 642 interface cases pass locally. This is a test-only speed repair without a timeout/retry or product/spec change.

The next CI run passes all unit, core and native checks and 181 of 182 browser cases; one 57-click global-search journey hits its 30-second whole-test budget. Coverage is partitioned into four bounded journeys (14/14/13/16 real clicks) that each retain the full 57-result global list, plus the separate full-ID/geometry/keyboard/reload case. The final complete suite contains 190 cases. No query cap, skipped match, product change, timeout or retry increase is introduced.

## Journal reliability issue closure (December 4, 2026)

[Journal reliability evidence](journal-reliability.md) maps issues #145–#151 to public UI, native-state/command and real SQLite regressions. Coverage adds focus/caret/citation stability with prompt source revocation, exact authored fallback choices, quiet background creation guards, remembered credentials after owner retry, full privacy/recovery inventories, complete schema refusal and bounded correction lifecycles including post-erasure metadata races.

Integrated checks pass 707 interface cases, 218 compiled WebKit/Chromium cases, 150 journal-core cases and 207 native cases (four live-only evaluations ignored), plus TypeScript, 21 push-guard cases, formatting and strict workspace Clippy. The signed debug app and all 14 isolated native smoke launches verify the current native build. No paid provider request or real journal/Keychain item is used. These fixes synchronize only verified behavior and archive their own completed change; the original milestones and physical native acceptance remain open.

## Renderer decoupling (December 4, 2026)

The internal refactor in [renderer module structure](renderer-structure.md) keeps existing product contracts and public UI/API assertions. Eleven added checks cover dependency direction and the framework-free session using real synthetic memory/provider adapters, including explicit consent, retained authored choices after revocation, discarded late provider replies and a committed save acknowledged after disposal. The complete 718-case interface suite, 218 browser cases and fourteen isolated native launches pass. TypeScript, debug build, strict signature and specification checks pass. No main-spec synchronization is needed for this internal change; physical/native milestone acceptance stays open.

## Terminal journal coverage (D-032–D-037)

[add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) adds `diary`, a full-screen terminal interface for the same journal. The shared host boundary (tasks 1.1–1.2), `diary` with its refusals and reader (tasks 2.1–2.3), the light Markdown dialect with its shared fixture (tasks 3.1–3.2), writing with depths, Gentle view and completion (tasks 4.1–4.3), the check-in (task 5.1), reading (task 6.1) and the backup (task 7.1) are implemented with automated tests. The manual acceptance (task 8.1) follows [the terminal acceptance protocol](terminal-acceptance.md), whose automated part runs the real binary on a pseudo-terminal (`apps/terminal/tests/acceptance.rs`); syncing the main specs and archiving (task 8.2) wait for it. Checks use development builds and synthetic journals only.

| Slice | Observable acceptance | Evidence |
|---|---|---|
| Ownership and refusals | Each program refuses while the other holds the data folder, and the refusal names both; the held folder stays byte-identical. A missing or mid-restore journal is refused without creating any file. An older, newer or damaged journal is refused with its database byte-identical; reading a write-ahead-log journal may add SQLite's empty log and index, as the desktop's read-only inspection does. | Integration tests with temporary data folders and a held lock; a pseudo-terminal test in which the real binary refuses a folder another process holds, then holds it against another process until it quits; and a desktop-shell test in which the desktop refuses, naming both programs, while the folder is held through the shared lock. Manual check with both apps (task 8.1). |
| Writing and Markdown | Drafts appear on first input in the preference time zone. Autosave acknowledges revisions and keeps unsaved text after failures. Light Markdown round-trips to the same document. Writing that cannot round-trip exactly stays read-only and is never rewritten, while the check-in stays editable. | Round-trip property tests, a shared fixture that the desktop editor opens exactly and journal-core saves, and integration tests on temporary journals that reopen each entry through the public journal API: a write saved once in the preference time zone, nothing created without typing, failed saves and a journal-core conflict that keep the text, the nesting limit, and read-only writing byte-identical after depth and completion saves. Pseudo-terminal tests close the terminal while writing, with and without a hang-up signal, and check that the text is saved and the folder released; others shrink the window below 80×24 and enlarge it with the text being typed kept, type accents, a joined emoji and committed Japanese text, paste 1,500 lines, and draw without any colour under `NO_COLOR`. Dead keys and input methods as typed, and both terminal apps, remain manual (task 8.1). |
| Check-in and reading | Unanswered scores are never saved as 0. Emotion search over the shared catalogue saves nothing by itself. Stage order, Gentle view and completion match the desktop (Gentle view, depths and completion are checked against `tests/fixtures/rules.json` by Cargo and Vitest). Search covers the D-017 fields, the calendar keeps its month, and weekly notes are saved as revisions. | Check-in (delivered): unit tests of its state and keys, app and terminal view tests at 80×24 and 120×40, stage order, score wording, activities and feeling areas checked against the desktop's TypeScript rules through `tests/fixtures/rules.json`, and integration tests that reopen every answer through the public journal API in the desktop's format, with a cleared score saved as no answer and read-only writing byte-identical after a check-in save. Reading (delivered): unit tests of the calendar and of the views' state, app and view tests at 80×24 and 120×40, and integration tests on temporary journals through the public journal API: a word found only in a difficulty answer through journal-core's search, the calendar keeping its month after a day opened from it, neutral empty days and an empty week, and weekly notes saved as revisions, reopened as the desktop's Weekly Review reads them, kept after a failed save, and loaded or kept after a conflict. |
| Backup and privacy | A due backup at quit is verified, registered and recorded once in the shared plan. A typed passphrase lasts for the session only. No journal text reaches scrollback, standard output, arguments, files, the clipboard or crash messages. | Backup (delivered): unit tests of the passphrase fields, the Keychain read and the backup stages; app and view tests at 80×24; integration tests on temporary journals with the in-memory Keychain that check a backup at quit with `verify_backup`, the plan recorded once and the desktop's due rule, a typed passphrase found in no file, a missing folder and an unreadable plan leaving the plan bytes unchanged, an unavailable folder leaving the plan and earlier backups intact, and the development Keychain item; and a pseudo-terminal test of the real binary that types the passphrase twice at quit and finds no passphrase in its output. Manual Terminal.app/iTerm2, input-method, Keychain-dialog and SSH acceptance remain (task 8.1). |

These checks do not close any earlier milestone's native acceptance. VoiceOver support in a terminal is expected to be limited, and the desktop app remains the accessible path.

## Refactor archival (December 10, 2026)

The completed [domain boundaries](../openspec/changes/archive/2026-12-10-establish-domain-boundaries/tasks.md) and [workflow hotspots](../openspec/changes/archive/2026-12-10-reduce-domain-context/tasks.md) retain their 19/19 and 24/24 verified tasks in the archive. PR #156 and merged main `f606b10` have passing TypeScript, OpenSpec, journal-core, desktop, terminal, unit and browser checks. This administrative closure changes no implementation, test, dependency, product requirement or main spec; the preceding integrated verification remains applicable. Original physical/native and terminal acceptance stays open.


## Semantic-topic continuation

`add-semantic-topic-exploration` has bounded source selection and conditional
provider/result/review contracts, independently gated from CBT/ACT. Public core
semantic cases verify permissions, original Unicode/UTF-16 evidence, distinct
review/count semantics, stale-source invalidation, creation/deletion retries,
protected schema-10 upgrade and encrypted canonical recovery. Native fixtures
verify shared cancellation, source-free request records and ledger-only safety
backup. Component cases verify exact-preview consent, explicit retention, late
reply suppression and Gentle view. `semantic-topics.spec.ts` verifies current,
excluded and Gentle saved views in Chromium/WebKit with synthetic records.
The fifteenth isolated native smoke launch, `native-smoke/semantic.js`, exercises
the actual IPC/SQLite flow with the guarded synthetic transport: exact consent,
one send, explicit retention/review, source revocation and deletion without
resurrection. It uses no real Keychain item or paid request.
Native and component regressions additionally verify that a failed or concurrent
send consumes its preview authorization. The old preview cannot reach the
provider again; retrying requires a fresh exact preview and explicit consent.

The eight authorised synthetic live cases pass on December 12, 2026 (4,360 input
and 641 output tokens), approving only the versioned semantic configuration in
`ai-evaluations/openai-semantic-topics.json`. Task 1.2 is complete; ordinary CI
keeps its live driver ignored and tests the committed gate without paid calls.
Physical-key/VoiceOver/provider native acceptance remains open in task 3.1.
Scripted answers establish software behavior; the real-model synthetic result
does not establish clinical effectiveness. Conditional imported sources remain phase 5.


## Local Looking Back (D-040)

The first source-backed slice delivers journal-only literal retrieval and chosen
memory cards. Core memory tests verify original multilingual spans, revisions,
coverage/order, bounded requests, permissions and trash, creation retry identity,
title/visibility, source invalidation, encrypted recovery and frozen-schema-11
protected upgrade. Corrupt card metadata cannot block saving original writing.
Native state tests cover card-only and identity-only safety recovery.

App tests cover source navigation and search controls on return, explicit pins,
Gentle view, title/visibility, failed read/write retry and stale refresh refusal.
Five compiled journeys per engine cover these source-linked workflows and
light/dark accessibility at a smaller window size. Native memory smoke checks
actual commands and SQLite across separate launches. See [Looking Back](looking-back.md)
for the exact method, bounds, recovery contract and remaining manual acceptance.

The local slice reconciles personal-memory retrieval and pin requirements.
The later gated question continuation below owns individual interpretation
feedback. No model request, clinical content, diagnosis or metric engine is added
by local Looking Back itself.


## Ask My Journal continuation

Tasks 2.1, 2.3 and 2.4 add bounded journal-only questions, exact evidence,
source-free explicit retention and individual interpretation feedback. Seven
public core cases verify multilingual evidence, weekly-review non-counting,
output refusal, fresh source scopes, retention/review/restart, encrypted recovery,
protected schema-12 upgrade and malformed-backup refusal. Native provider tests
verify independent gating, single-use consent, failed/duplicate/cancelled sends,
repetition and metadata-only request records; native state covers ledger-only
safety protection. Adapter, App, compiled Chromium/WebKit and isolated native
journeys exercise the public boundaries described in [Ask My Journal](ask-my-journal.md).

The journal-questions main spec describes this conditional, evaluation-gated
behavior. The independent eight-case real-model batch is pending credential
availability; task 2.2 and model activation remain unchecked. Passing deterministic
fixtures does not establish model stance or clinical effectiveness. Personal
Patterns and original manual native acceptance remain open. No journal metric,
authored note, goal, exercise or win is changed by a question or its feedback.

Local Personal Patterns also covers case 32 through hidden-metric and Gentle-view App/browser journeys, and cases 10/19 through the read-only port and inert-instruction native journey. It makes no model request. Original manual macOS acceptance remains open. See [methods and evidence](personal-patterns.md).

D-042 reviewed-topic retrieval extends case 30 with currently accepted nonliteral evidence and cases 31/32/35 with separate method/review provenance, Gentle view and read-only source handling. Evidence: topic_recall.rs, topic-recall.test.ts, TopicRecall.test.tsx, ApiProvider semantic notification tests, topic-recall.spec.ts and the isolated native recall script. See [methods and limits](reviewed-topic-retrieval.md). Embeddings and original manual Mac checks remain open.

## Extended offline CBT library (D-043)

[Library usage and verification](cbt-exercise-library.md) owns the independent P2 delivery, not phase-3 closure. Content review approves two immutable CBT definitions and the existing experiment presentation; canonical ACT values remains unchanged under D-031.

| Requirement | Observable verification |
| --- | --- |
| Optional offline library and canonical reuse | `ExtendedLibrary.test.tsx`, `cbt-library.spec.ts`: all questions optional; preview creates nothing; multilingual pause/restart; one existing experiment plan; exact ACT values definition; unknown version uneditable; original thought record usable. |
| Versioned answers and dated follow-up | Public `guided` and `act_compatibility` SQLite suites plus `guided-preview.test.ts`: six immutable reviewed templates, separate typed CBT attempts, stable retry identities, old answers/history preserved, no implicit plan or journal mutation. |
| Source labels and permissions | Public guided evidence/provenance suites; `ReadingAct.test.tsx` verifies both new CBT labels and original-answer/collection return; existing transitive source-exclusion, deletion and generated-history scrubbing cases remain controlling. |
| Protected schema 14 | Frozen schema-13 fixture; verified encrypted pre-upgrade backup, exact row preservation and current-build restore. `verify-emotion-reader.py --profile cbt-library` builds the actual schema-13 reader and verifies refusal without data writes plus both compatible recovery routes. |
| Bounded optional assistance | Native shared hypothesis validator, typed synthetic output/refusal and existing analysis suites: new manual kinds are not added to evaluated model output; at most two suggestions, person-chosen exercise. |
| Actual desktop persistence | `cbt-library.js` and `cbt-library-recover.js`: native forms, typed dated attempts, explicit plan retry, Trash, encrypted safety recovery and restart in an isolated development folder. Final run evidence is recorded in the library document. |

This scope claims no clinical validation and does not complete the original physical native acceptance.

## Weekly-note corrections (December 18, 2026; D-044)

Phase 3a task 3.2 extends cases 19–20 and 35–37 to the plain Weekly Review notes field. Eight App cases verify notes-only preview/cancel, partial acceptance, batch undo/redo and current metadata, both optimistic conflict choices, old-week cancellation/late replies, current caret/outdated results, refusal and local support without a provider. The new native request regression fails on the previous fixed Today metadata label and then passes with exact multiline scope, unchanged prompt and metadata-only `weeklyNotes` records. All 94 synthetic native AI cases pass; real correction quality and model activation remain independently gated.

Six compiled Chromium/WebKit cases verify saved multilingual whitespace, unchanged journal sources, undo/redo, separate weeks, no-provider support and accessibility. Strict workspace Clippy/formatting/TypeScript pass; the full Rust workspace passes 661 cases with six live-only evaluations ignored. The rebuilt/signed debug bundle passes all 23 isolated native scenarios, including added notes undo/redo, requested support, correction gate and restart history checks. No assertion, deadline or retry is relaxed; the managed full push guard passes 21 hook cases, all 839 interface cases and 308 compiled browser cases after explicit keyboard/fixture fixes. [Scope and limits](weekly-note-corrections.md) records the gated software boundary. Original physical native acceptance and other provider/correction tasks stay open.

## Thought-record answer corrections (December 18, 2026; D-019/D-020)

Task 3.3 applies only to the selected **Your answer** in D-013's seven-stage thought record. Fifteen App cases cover exact consent/cancel at every stage, unchanged other fields/source/provenance/completion, accepted-batch undo/redo, failed stage saves and late replies, both explicit conflict choices (including equal visible replacement text), active typing, refusal and one local support disclosure without a provider. The first field-integration case and the equal-text undo regression fail before their respective fixes.

The native synthetic request test verifies one raw answer only, rejects implicit extra context and records only `cbtAnswer` metadata. All 95 native AI cases pass; the full locked Rust workspace passes 662 cases with six independent live-only evaluations ignored. Eight new compiled WebKit/Chromium cases verify exact multilingual text and offline reopen, history/stage isolation, independently edited intensity and next-step preservation, plus provider-free support/accessibility. Existing Weekly Review cases pass after shared adapter extraction. TypeScript, strict Clippy and the 95-case focused interface run pass. The managed clean-commit push guard passes 21 hook cases, all 854 interface cases and 316 compiled browser cases without retries. All 23 isolated native scenarios pass on the rebuilt/signed debug bundle, including fresh answer undo/redo history and the correction gate across restart. Separate standards/spec reviews find no actionable issues; assertions, deadlines and retries are unchanged.

This supports acceptance cases 19, 20, 23, 35–37 without changing scores, status, exercise content, prompts, model gates or schema 14. It does not complete the shared-policy/live correction evaluation/further-provider tasks or the original physical native acceptance. See [usage and evidence](worksheet-answer-corrections.md).

## OpenAI correction provider (December 26, 2026)

Cases 19, 20 and 35–37 cover independent OpenAI model eligibility and all three mechanical correction fields. The native tests exercise the eleven-case evaluation runner with synthetic responses and a deliberately empty production gate, unavailable choices, restart, refusal, cancellation and metadata. App and browser tests select a provider in the exact preview and verify that accepting a correction changes only the chosen field. The independent live OpenAI evaluation remains open.

### Native foundation (December 19, 2026)

The draft task-4.1 continuation enforces the existing independent-surface gate through public Ai calls: CBT evaluation alone cannot send correction content. A separately injected synthetic correction approval exercises the OpenAI Responses envelope, exact multilingual source/UTF-16 offsets, shared mechanical validation and metadata-only completion. A failure matrix rejects refusal, incomplete/tool output and extra interpretation, and reports rate limits/key rejection without retries or another provider. The full locked Rust workspace passes 665 tests with six independent live-only evaluations ignored; formatting, strict Clippy, TypeScript and 43 existing focused interface/contract cases pass. Separate standards/spec reviews find no actionable issues. No renderer path or correction model is enabled. Task 4.1 and original acceptance remain unchecked; the full interface, model selection and independent model evaluation are still required. See [working status](development-status.md).

## OpenRouter correction provider (December 29, 2026)

Task 4.2 covers cases 19, 20, 23 and 35–37 for mechanical corrections. The first failing native scenario sent the Claude catalogue path for a third provider. It now checks the authenticated OpenRouter catalogue without journal content, filters by permanent identifier, structured output support and independent evaluation, and rejects a lost selection before sending. Synthetic tests cover refusals, incorrect routes, incomplete replies, tool calls, unwanted advice, removal, cancellation, erasure and metadata. The eleven-case runner cannot admit a model with a missing verdict or changed routing options.

The Settings and correction tests initially failed because the OpenRouter field and commands were missing. The completed tests cover all three connections in one preview, exact text, explicit review and accepted counts. WebKit and Chromium verify selection after restart, disclosure of the receiving provider, cancellation, edits and key removal. The native preservation tests hold requests during restoration and erasure. The erasure notice covers all three providers, including partial Keychain failure.

All provider replies in these checks are synthetic. Live model quality, actual remote routing and the provider’s retention practices remain unverified. No model is enabled by these results.
