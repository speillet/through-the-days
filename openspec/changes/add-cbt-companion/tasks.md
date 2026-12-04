# Tasks for the CBT companion

Status: manual implementation authorised on 25 November and continued CBT/OpenAI development authorised on 29 November 2026. D-013–D-015 settle manual behaviour; D-022 selects France for CBT human support. Eleven verified slices are implemented, including Weekly Review and the optional CBT timeline layer. Manual native acceptance is the remaining task. The change stays active. See docs/cbt-development.md.

## 1. Manual worksheets

- [x] 1.1 Deliver and persist the manual seven-step thought record with pause/resume and separate user answers; verify offline resume and unchanged journal prose, with slice tests and documentation.
- [x] 1.2 Deliver activation/problem-solving plans and explicitly reported outcomes without AI; verify planned actions are not counted as completed and document the manual flow.

## 2. Manual experiments on existing action plans

- [x] 2.1 Extend cbt_action_plans with prediction, outcome, and lesson fields rather than adding a parallel store; verify manual create/review, neutral statuses, declined suggestions, and no changes to goals.
- [x] 2.2 Add auditable corrections and one optional review reminder; verify original timestamps, Skip, Gentle view, and derived-view invalidation after deletion. Include slice tests and documentation before enabling AI.
- [x] 2.3 Extend Weekly Review with separate started/completed worksheet counts and explicit experiment outcomes; verify Not yet stays unknown, source permissions and deletion invalidate summaries, authored notes survive, and wins are not duplicated. Include slice tests and documentation.

## 3. CBT suggestions through the shared AI boundary

- [x] 3.1 Specify bounded CBT suggestion contracts, consent previews, and verified country-aware support behavior; exercise prompt-like instructions in synthetic sources and verify unchanged permissions and no arbitrary actions.
- [x] 3.2 Apply the shared stance instructions and cases from add-ai-providers-and-corrections to CBT suggestions before enabling them; verify evidence-backed correction, no blind agreement, uncertainty, justified agreement, self-correction, respectful tone, and preserved consent/source permissions.
- [x] 3.3 Add opt-in CBT suggestions through the connected provider only after the manual experiment flow works; verify the shared stance cases, at most two suggestions, and no journal mutation. Include tests and documentation.

## 4. Integration with the providers

- [x] 4.1 Reuse add-ai-providers-and-corrections' keys, model choice and per-request preview/consent; verify each CBT request requires fresh consent and document exact shared fields.
- [x] 4.2 Verify cancellation, malformed output, loop prevention, English prompts/fallbacks, metadata-only default retention, and absence of silent mutations using synthetic request/response fixtures.
- [x] 4.3 Run the shared stance cases for each offered model and affected assistant surface; record model/prompt versions and results, and repeat the cases before enabling a changed version.

## Workflow follow-up

- Archive once this phase-3 scope and its verification evidence are delivered, independently of the P2 library.
- Keep later templates in their separate change and preserve the delivered manual flows.

## 5. Remaining acceptance

- [ ] 5.1 Complete manual macOS CBT accessibility and physical-input checks, real Keychain prompt acceptance and offline-hardware checks; reconcile the final evidence before milestone closure.

## Verification evidence (29 November 2026)

- Manual authority: nine public core CBT tests over real temporary SQLite, including unchanged journal prose, pause/reopen, outcome timestamps, correction history, stale revisions, reminders with Paris time, protected schema-3 migration, encrypted restore, trash expiry and approved AI annotation provenance.
- Interface: seven CBT flow tests plus preview-authority coverage, exact Tauri command argument coverage and the existing regression suite. Failure-before-navigation, Gentle view, one-time Skip, fresh exact consent, selective retention and cancelled late replies are covered.
- Browser/native: all 144 WebKit/Chromium journeys pass, including four CBT journeys with no serious/critical automated accessibility violations. Seven debug native launches pass, including creation and relaunch recovery of CBT records and explicit Not yet review.
- Provider fixtures: native OpenAI connection/model gating, metadata-only files, contract rejection and cancellation pass; existing timeout/cancellation boundary tests remain passing. Full Rust workspace passes, with the later annotation and CBT-only safety-backup regressions run separately after they were added.
- Live evidence: gpt-5.4-mini-2026-03-17, cbt-prompts-2, eight of eight synthetic cases pass; the failed cbt-prompts-1 run is preserved. Two bounded rounds total, 16 calls, 640 output tokens; no personal records sent and no key persisted by the evaluation.
- Specification sync: verified cbt-worksheets and cbt-ai-assistance requirements are in main specs, plus the narrow OpenAI connection requirement in ai-providers. The worksheet deletion scenario for future derived projections and the weekly-reviews delta remain proposed. Neither this change nor the providers change is archived.
- Historical status on 29 November: task 2.2 was partial and task 2.3 was unimplemented. The 30 November continuation below supersedes that status. Native smoke checks do not discharge task 5.1.

## Review integration evidence (30 November 2026)

- Tasks 2.2/2.3 complete: shared eligible CBT evidence, chosen-date counts and current outcomes, linked-parent checks outside the week, source versions/freshness, delayed-reply invalidation and original notes/revisions preserved. Native source navigation returns to the matching plan collection and preserves timeline context.
- 602 interface/state/guard tests pass; five reading-CBT cases cover source links, deletion/exclusion, notes focus during delayed refresh and late replies. 148 WebKit/Chromium cases pass, including the expanded CBT/Gentle/accessibility journeys.
- 285 Rust unit/integration cases pass, plus separate doc targets. Native evidence/review tests use temporary SQLite; explicit Done and Not yet outcomes do not duplicate journal actions or canonical wins. Strict Clippy and the signed debug bundle pass.
- Eight native launches pass on macOS 26.5.2 (25F84), including actual CBT projection, summary freshness, source exclusion and notes recovery. All data is fictional; no additional live AI calls were made.
- Verified deltas are synchronised into cbt-worksheets, cbt-ai-assistance, weekly-reviews and personal-timeline main specs. Task 5.1 remains unchecked pending the person's physical-key, VoiceOver, Keychain and OS-offline result. The prepared isolated window and docs/cbt-native-acceptance.md make that check reviewable.

## 6. December 2 CBT reliability repairs

- [x] 6.1 Return a dedicated no-new-information result scoped to worksheet identity, clear session guards on key changes/erasure and retry a failed key check only on a fresh explicitly consented request. Native synthetic AI cases pass 76/76 with three live-only cases ignored; no provider content includes local worksheet IDs.
- [x] 6.2 Consume an optional reminder only after actual visibility or explicit interaction, leaving Gentle/off-screen offers unconsumed; create practice plans in current preference zones and preserve recorded schedule instants through unrelated edits, histories and recovery. Public practice/reliability cases and eleven core practice cases pass; original physical native acceptance remains open.

### Test synchronisation follow-up (2 December 2026)

The post-merge main CI exposed a one-second full-App startup assumption in task 6.2's reminder regression. Its three mounts now await React startup commits before synchronous assertions; no application behavior or completion checkbox changes. All thirteen practice-reliability cases, ten independent reminder runs and all 634 interface cases with CI's worker/timeout flags pass. Main specs stay unchanged because only the test's synchronisation was repaired.

### ACT specification reconciliation (4 December 2026)

The later ACT delivery extends the shared Weekly Review and timeline contracts. Their MODIFIED blocks now preserve the verified ACT scenarios already synchronised to main, so a future companion archive cannot remove them. This does not deliver later library content or change the unchecked physical acceptance task 5.1.
