# Journal-led CBT practice implementation

Status: software implementation verified on 1 December 2026. D-023–D-025 settle journal-led input, analysis on request and flexible dated practice. The new surface has its own passing synthetic evaluation; physical-key/VoiceOver/Keychain-prompt/OS-offline acceptance remains open. Existing CBT task 5.1 remains separately open. See docs/cbt-journal-practice.md and docs/development-status.md.

## 1. Selected journal inputs and exact consent

- [x] 1.1 Add the bounded public journal-core source-selection/manifest interface for writing and the six reflection fields, using canonical plain text and saved revisions; verify real temporary SQLite cases for both slots, multilingual/formatting fidelity, missing fields, exclusions, source changes and the stated byte/date limits, and document the exact selected-data contract.
- [x] 1.2 Add typed native and browser-preview bindings plus Today/CBT source selection and exact provider/model/text/date/slot/field preview; verify failed autosave cannot send old text, range changes send nothing, source removals/model changes invalidate consent, and cancellation sends nothing, with interface/browser tests and usage documentation. Keep sending gated until task 5.1.

## 2. Durable offline practice and dated attempts

- [x] 2.1 Add schema-5 practice persistence, revisions/history/trash and typed links to existing sessions/plans, with atomic initial creation and idempotent create-attempt operations; verify distinct later/same-day attempts, lost acknowledgments, conflict retry, pause/finish/reopen, unchanged child records and independent deletion through public SQLite tests, and document record ownership.
- [x] 2.2 Extend protected migration, canonical encrypted recovery, allowed-schema validation, holds-authored-record checks, expiry and erasure for practice records; verify schema-1–4 upgrades, paths-only/path-trash-only safety backup, invalid association refusal and offline restore with synthetic native/core tests, and update backup-format documentation.
- [x] 2.3 Deliver the practice collection/detail, acknowledged target/notes edits, chronological source-linked attempts, resume/new-attempt and optional review controls with global save guards and preview parity; verify offline/keyless continuation, failed saves, date/time-zone validation, neutral outcomes, Gentle view and stable keyboard focus in component/browser tests, and document the flexible follow-up flow.

## 3. Evidence-checked journal analysis and acceptance

- [x] 3.1 Implement the separate native analysis operation and reviewed English template/schema contract behind a disabled surface gate, checking current official API/model documentation first; verify exact outbound manifests, strict fields/quotes/template compatibility, two-date recurrence, unknown cycle elements, no-result output, refusal/timeout/cancellation, native revision races and metadata-only logging using synthetic transport fixtures, and document versions/bounds.
- [x] 3.2 Deliver inspect/correct/reject hypothesis UI, zero-to-two relevant delivered exercises, source navigation and explicit selected-content retention/atomic acceptance; verify no path on rejection, no private result on display alone, distinct AI/person authorship, source changes between preview/send/accept and duplicate-save recovery through interface/browser/native fixtures, and document the complete entry-to-practice journey.

## 4. Privacy and existing review integration

- [x] 4.1 Propagate source edits/trash/exclusion/permanent deletion through temporary results, retained generated material/history and caches without overwriting authored targets/notes/answers; verify out-of-range parents, delayed/out-of-order replies, restore/erasure generations and reopening after deletion using core/native/UI tests, and document retention versus independent backup snapshots.
- [x] 4.2 Integrate linked attempts with existing Weekly Review/timeline/source navigation without adding path observations or duplicate actions/wins; verify existing date/permission/count rules, no AI text injected into local summaries, unchanged earlier outcomes and preserved reading context with public projection tests and browser journeys, and update acceptance coverage.

## 5. Surface enablement and integrated acceptance

- [x] 5.1 Run the journal-analysis behavioural matrix with synthetic fixtures, then a small bounded live synthetic round on the candidate small model; preserve all failed/passing model/prompt/schema verdicts and measured calls/tokens, verify shared stance plus cross-date/same-date recurrence, counterexamples, missing context, multilingual quotes, injection, unsafe-output rejection and acute support, and enable only the exact passing version. Document limits; never use real journal text or repository-stored keys.
- [x] 5.2 Verify the complete saved-entry → selected sources → consent → corrected hypothesis → accepted exercise → later separate attempt → offline reopen flow in both browser engines and the signed native debug app with isolated synthetic data; run appropriate TypeScript/Rust/format/Clippy checks and existing journal/backup/reading regressions, and record actual evidence in development status.
- [ ] 5.3 Perform and record physical-key/VoiceOver, real Keychain and hardware-offline acceptance for the new journey; reconcile final proposal/spec/design/tasks, decision references, README and acceptance coverage with the delivered diff, run strict and archived spec validation, and synchronise only verified behavior into main specs before any PR merge. Preserve all unrelated unfinished milestone tasks.

## 6. Verified reliability repairs on 2 December 2026

- [x] 6.1 Preserve analysis and edited targets during in-place citation inspection, retain unchanged/preselected input revisions on refresh, protect unconfirmed manual/edited targets through global leave/flush and internal-collection guards, and report unsaved edits before clearing AI material; verify public UI regressions, source revocation with authored continuity and dedicated repeated-input offers in the 13-case PracticeReliability suite, with 26 combined CBT cases and TypeScript passing.
- [x] 6.2 Preserve acknowledged schedule instants through changed time-zone rules, unrelated edits, histories/trash and encrypted recovery; initialise first/later practice plans from journal preference zones and schedule older empty UTC plans in the current displayed zone without rewriting unreadable stored preferences. Verify 11/11 real-SQLite cbt_practice cases plus Paris/New York public UI cases; review-reminder visibility/Gentle regressions keep unseen offers unconsumed without inferred outcomes.
- [x] 6.3 Extend native cancellation across key reads/check pagination/send hand-offs, use scoped/resettable dedicated repetition guards and provider-neutral errors, and recheck failed keys only on a later explicit request; verify 76 native AI cases (three live-only cases deliberately ignored), four error contracts and strict Clippy with synthetic data. Preserve existing model/prompt/schema evaluation evidence and all original unchecked physical acceptance.

## Workflow follow-up

- Review and archive only after every delivered behaviour and actual acceptance result is recorded. Do not equate complete planning artifacts with complete implementation.
- Keep P2 statistical patterns, extra exercise templates, provider/correction work and the earlier native checklist in their own changes.
