# Tasks

## 1. Framework-free transport contracts

- [x] 1.1 Separate journal contracts and command errors from React context, redirect native/memory adapter imports and preserve client compatibility exports. Verify TypeScript, existing API tests and a regression guard that fails on the original adapter-to-context dependency; document the dependency direction.

## 2. Journal-analysis ownership

- [x] 2.1 Implement the framework-free analysis session with its narrow injected interface, stable snapshots and user intents. Verify a Node-environment synthetic session journey, disposal/stale replies and source-revocation behavior through its public interface; document ownership and lifecycle.
- [x] 2.2 Connect the session through a React adapter and simplify the screen to rendering/focus. Preserve existing source/consent/repetition, authored target/date/exercise, citation and creation guards; run unchanged public CBT/reliability tests and enforce that the session imports no React, window/context or navigation code.

## 3. Integrated verification and reconciliation

- [x] 3.1 Run the shared UI pipeline, compile the debug app and run isolated native smoke. Record actual evidence, review the final diff against existing specs/acceptance and complete PR reconciliation with the explicit no-behavior-change rationale. Leave original physical acceptance and product milestones open.

## Workflow follow-up

- Archive this completed internal change without spec synchronization and validate strict/archived specifications.
- Commit coherent refactor slices, open a PR, verify its exact head checks, merge when possible and delete its merged branch.

Final review evidence: two added UI lifetime cases pass against the pre-refactor screen, fail against the initial extraction, then pass after anchoring session lifetime to its initial date and reloading entry context in place. Six Node cases include discarded-choice protection and source-context removal after an initial read failure. All original behavioral assertions remain intact.
