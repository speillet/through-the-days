# Journal-led ACT and offline practice

## Why

The person wants ACT alongside CBT, beginning with selected journal inputs and continuing through exercises over time, while keeping manual offline use available (D-030). Thought records alone cannot deliver defusion, present-moment attention, willingness or personally chosen values without misrepresenting those processes as mandatory cognitive reframing.

## What Changes

- Add four original, bounded, versioned ACT templates: Unhook from a thought, Notice this moment, Make room for a feeling, and What matters, one small step. Exact English steps and support copy are reviewed in [templates.md](templates.md), confirmed by D-031 on December 3, 2026.
- Include ACT in the first delivered journal-led flow, with an explicit requested CBT/ACT approach and optional Both choice. Keep CBT the legacy default; extend selected-source analysis, exact consent, inspectable tentative evidence, corrections and rejection without automatic assessment or uploads.
- Limit exercise proposals to two total across requested approaches for a selected hypothesis. The person chooses the exercise and authors any value; AI cannot assign values or create records.
- Support standalone offline exercises and flexible dated practice attempts, optional review, protected saves/history/trash/recovery and optional creation of an existing action plan for a committed action.
- Label ACT records accurately in Weekly Review and the optional exercise timeline, preserving independent counts, permissions and authorship.

## Capabilities

### New Capabilities

- `act-practices`: bounded original ACT templates, authored values, separate guided answers and their offline lifecycle.

### Modified Capabilities

- `cbt-journal-analysis`: explicit requested approach, consent-bound ACT proposals and a new evaluated analysis gate.
- `cbt-practice-paths`: distinct versioned guided-exercise attempts alongside legacy worksheets/plans and protected associations/recovery.
- `cbt-worksheets`: explicit ACT-origin actions using the existing plan authority and outcomes.
- `weekly-reviews`: accurately labelled ACT exercise evidence without duplicate actions, wins or path counts.
- `personal-timeline`: optional ACT source navigation with existing dates, filters and permission rules.

## Impact

Roadmap: independent follow-up to phase 3's delivered development software, alongside the bounded P2 exercise-library work; it does not close either CBT change's native acceptance. The earlier library's Values-to-Action entry references this canonical ACT template instead of introducing a duplicate.

Dependencies: existing journal selection/consent, CBT persistence, practice paths, action plans, reading evidence and shared `llm-assistance` policy. The schema-7 guided-record migration is allocated after the delivered emotion schema-6 barrier (PR #138, baseline 7367505); its implementation is tracked here. A manual-only release is not completion of this change's confirmed journal-led scope.

Affected systems: React exercise and analysis surfaces; Rust/native commands and validators; versioned guided records and typed attempt associations; protected migration, encrypted/safety backup and restore; evidence projections and synthetic evaluations. Legacy seven-answer thought records remain intact. No new provider, model installation or global values manager is proposed.

Confirmed: D-030's journal-led ACT plus offline manual scope; D-023–025's selected-input and flexible follow-up constraints remain controlling. The implemented boundaries are four immutable template identities, a bounded keyed-answer aggregate, typed associations, explicit approach controls and protected schema-7 migration. Exact ACT template content is confirmed by D-031; the later P2 library review remains open. [Delivery evidence](../../../../docs/act-practices.md) records the verified software behavior and remaining physical native acceptance; no clinical validation or treatment claim follows from delivery.

Non-goals: diagnosing conditions, inferring personal values, mandatory thought disputation, requiring symptom improvement, exposure assignments, timers, a prescribed daily course, scores for value alignment, goals/counters, a second plan store, automatic AI actions, or widening one-answer CBT help/writing corrections.
