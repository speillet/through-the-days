# Guided ACT practice-path delta

## MODIFIED Requirements

### Requirement: Separate dated attempts

Every practice attempt SHALL link to exactly one legacy worksheet, action plan or versioned guided exercise, retaining its chosen date, answer authority and original timestamps. Starting another attempt SHALL create a distinct record rather than replace an earlier trial. Reopening SHALL resume the same record; repeated commands SHALL not create duplicates or infer an outcome.

#### Scenario: Later second attempt

- **WHEN** a person starts a second small-action attempt on a later chosen date
- **THEN** it starts with no inferred outcome and the first attempt's prediction, observation, lesson and recording time remain unchanged.

#### Scenario: Same-day practice

- **WHEN** a person explicitly chooses another attempt on the same journal date
- **THEN** both attempts remain distinct and neither is presented as an additional day of practice.

#### Scenario: Resume instead of repeat

- **WHEN** the person selects an unfinished thought record from the path
- **THEN** it resumes at the acknowledged step with its saved answers rather than copying the worksheet.

#### Scenario: Dated ACT continuation

- **WHEN** a person starts a later ACT attempt from an accepted journal-led target or a manual path
- **THEN** a distinct guided exercise with its own template/version and chosen date is created, earlier answers/values remain intact and no new AI request or fixed daily programme is required.

#### Scenario: Change approach or template

- **WHEN** the person chooses a different ACT template or CBT exercise for the next attempt
- **THEN** only the new attempt uses that choice, earlier records keep their original type/version and no value or outcome is copied as an inferred answer.

#### Scenario: One authority per attempt

- **WHEN** creating or restoring an attempt would associate more than one worksheet, plan or guided exercise with that attempt
- **THEN** the operation is rejected without creating a partial path or duplicate answer authority.

#### Scenario: Changed retry payload

- **WHEN** an existing creation operation ID is reused with a different target, date, exercise or retained analysis
- **THEN** the request reports a conflict without creating or replacing records, while an unchanged retry keeps its original attempt identity even after later authored edits.

#### Scenario: Creation retry after path deletion

- **WHEN** a previously used creation operation ID is retried after its path is permanently deleted or expires from trash, including after encrypted recovery
- **THEN** the operation reports that the original record is unavailable and content-free identity bookkeeping prevents recreating the path or an exercise, without retaining its deleted authored target or generated analysis.

### Requirement: Neutral longitudinal review

A path SHALL show chronological links to its typed attempts, reported observations and authored review notes. Missing or Not yet outcomes SHALL remain unknown; completion SHALL not imply clinical improvement or value achievement. Path associations SHALL add no journal action, canonical win, goal event or duplicate exercise/plan count to reading views.

#### Scenario: Mixed follow-through

- **WHEN** a path contains one Done plan, one Not yet plan and an unreviewed plan
- **THEN** its history shows those exact distinct states without assigning a success rate, marking the unknown trial failed or adding three journal actions.

#### Scenario: Reflection with unchanged feelings

- **WHEN** a completed worksheet reports the same feelings afterwards
- **THEN** the path keeps that observation without declaring the exercise unsuccessful or the person improved.

#### Scenario: Review notes while evidence refreshes

- **WHEN** source freshness changes while the person edits path review notes
- **THEN** stale generated material disappears without losing note text, focus or acknowledged note history.

#### Scenario: Reflection and committed action are distinct

- **WHEN** an ACT reflection is completed and its explicitly linked action remains unreviewed
- **THEN** the path identifies the completed reflection and unknown action outcome separately, without marking the value achieved or counting the reflection as an action.

#### Scenario: Flexible ACT review

- **WHEN** a person pauses ACT practice, changes an optional review time or starts two attempts on the same date
- **THEN** their dated records and notes remain separate without a streak, treatment-dose requirement, extra recorded-day claim or duplicate reminder.

### Requirement: Protected practice recovery

Practice paths, approved retained analysis and valid attempt associations SHALL participate in protected migration, encrypted backup, safety backup, validated restore and app-data erasure. Restoring SHALL require no provider key or live model; previous supported journals SHALL gain no fabricated practice records.

#### Scenario: Practice-only recovery

- **WHEN** a journal containing only a saved practice path or path trash is replaced through restore
- **THEN** it participates in safety-backup protection, and a validated backup restores the path's notes, authorship, history, dates and still-valid associations in an isolated journal.

#### Scenario: Earlier journal upgraded

- **WHEN** an existing supported schema without practice paths is upgraded after its protected backup
- **THEN** entries, worksheets, plans, histories and reading records remain intact and no paths or outcomes are invented.

#### Scenario: Invalid backup association

- **WHEN** a synthetic backup contains a path link with an invalid record type, mismatched identity or missing required parent
- **THEN** validation rejects it without replacing the current journal or discarding its acknowledged records.

#### Scenario: ACT path with guided attempts

- **WHEN** a validated backup containing ACT paths, guided attempts, independent plans and their trash/history is restored offline
- **THEN** each typed association resolves to its original supported record, authorship and timestamps remain distinct, and no provider key or live model is needed.

#### Scenario: Guided attempt permanently deleted

- **WHEN** a linked guided exercise is permanently deleted
- **THEN** the path does not recreate its answers, its association is removed, and independent path notes, other attempts and action plans retain their own lifecycle.
