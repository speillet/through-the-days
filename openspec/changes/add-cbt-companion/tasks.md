# Tasks for the CBT companion

Status: phase-3 draft; no tasks are complete. Manual worksheets and experiments precede optional model adapters. The P2 library has its own expand-cbt-exercise-library change and is not an archive prerequisite here.

## 1. Manual worksheets

- [ ] 1.1 Deliver and persist the manual seven-step thought record with pause/resume and separate user answers; verify offline resume and unchanged journal prose, with slice tests and documentation.
- [ ] 1.2 Deliver activation/problem-solving plans and explicitly reported outcomes without AI; verify planned actions are not counted as completed and document the manual flow.

## 2. Manual experiments on existing action plans

- [ ] 2.1 Extend cbt_action_plans with prediction, outcome, and lesson fields rather than adding a parallel store; verify manual create/review, neutral statuses, declined suggestions, and no changes to goals.
- [ ] 2.2 Add auditable corrections and one optional review reminder; verify original timestamps, Skip, Gentle view, and derived-view invalidation after deletion. Include slice tests and documentation before enabling AI.
- [ ] 2.3 Extend Weekly Review with separate started/completed worksheet counts and explicit experiment outcomes; verify Not yet stays unknown, source permissions and deletion invalidate summaries, authored notes survive, and wins are not duplicated. Include slice tests and documentation.

## 3. CBT suggestions through the shared AI boundary

- [ ] 3.1 Specify bounded CBT suggestion contracts, consent previews, and verified country-aware support behavior; exercise prompt-like instructions in synthetic sources and verify unchanged permissions and no arbitrary actions.
- [ ] 3.2 Apply the shared stance instructions and cases from add-ai-providers-and-corrections to CBT suggestions before enabling them; verify evidence-backed correction, no blind agreement, uncertainty, justified agreement, self-correction, respectful tone, and preserved consent/source permissions.
- [ ] 3.3 Add opt-in CBT suggestions through the connected provider only after the manual experiment flow works; verify the shared stance cases, at most two suggestions, and no journal mutation. Include tests and documentation.

## 4. Integration with the providers

- [ ] 4.1 Reuse add-ai-providers-and-corrections' keys, model choice and per-request preview/consent; verify each CBT request requires fresh consent and document exact shared fields.
- [ ] 4.2 Verify cancellation, malformed output, loop prevention, English prompts/fallbacks, metadata-only default retention, and absence of silent mutations using synthetic request/response fixtures.
- [ ] 4.3 Run the shared stance cases for each offered model and affected assistant surface; record model/prompt versions and results, and repeat the cases before enabling a changed version.

## Workflow follow-up

- Archive once this phase-3 scope and its verification evidence are delivered, independently of the P2 library.
- Keep later templates in their separate change and preserve the delivered manual flows.
