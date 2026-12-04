# Flexible CBT practice paths

## Purpose

Let a person turn a confirmed journal-led reflection target into a flexible sequence of dated worksheets and small-action attempts, preserving what was actually reported over time.

Sources: README_THROUGH_THE_DAYS.md §§18.1–18.8; D-013–D-015 and D-023–D-025. cbt-journal-analysis owns analysis, consent and source-derived material. cbt-worksheets remains authoritative for worksheet answers, plans, outcome timestamps and reminders.

## Requirements

Additional sources: D-030–D-031; ACT guided answers and immutable templates are owned by act-practices, journal interpretation by cbt-journal-analysis, flexible attempts by cbt-practice-paths and finite actions by cbt-worksheets.

### Requirement: Explicit practice creation

The system SHALL create a practice path only when the person explicitly saves an editable reflection target and selected exercise. It SHALL preserve the distinction between the selected AI hypothesis and the person's confirmed wording, keep model/prompt provenance, and show a dated source link or an honest unavailable-source state. Pending authored targets SHALL remain available until explicit save or discard.

#### Scenario: Confirmed target

- **WHEN** the person edits a journal-derived hypothesis and accepts a thought-record exercise
- **THEN** a practice path and its first separately saved attempt become available, with the original selected AI contribution distinct from the person's target and without changing journal prose.

#### Scenario: Save interrupted or retried

- **WHEN** initial acceptance fails, is cancelled before saving or is retried after a lost acknowledgment
- **THEN** the app either reports an acknowledged path and first attempt or preserves the unsaved review for retry; no partial or duplicate path/attempt appears.

#### Scenario: Unconfirmed manual target

- **WHEN** a person has typed a new manual reflection target and asks to navigate away, switch an exercise collection or quit before creating the path
- **THEN** the target remains visible, global pending-input protection refuses the transition with an explanation, and no path or exercise is created until explicit confirmation; Cancel new path releases the pending input.

#### Scenario: Unconfirmed edited analysis target

- **WHEN** a person edits the proposed reflection target and attempts to leave or quit before saving
- **THEN** the edited text remains available under the same pending-input protection until acknowledged creation or explicit discard, without automatically retaining AI material or creating a practice path.

#### Scenario: Manual save after source invalidation

- **WHEN** invalidated analysis leaves an independently authored target and the person explicitly chooses Save as a manual practice path
- **THEN** the path retains that authored target and chosen existing exercise without storing the unavailable hypothesis, quotes or AI provenance.

### Requirement: Offline flexible continuation

Saved practice paths SHALL remain readable and editable offline without an AI key. A person SHALL be able to resume, pause, finish or reopen a path, choose a later attempt or change its exercise, and optionally select a next-review time. No fixed duration, streak, treatment dose, mandatory daily task or automatic completion SHALL be imposed.

#### Scenario: Reopen after several days

- **WHEN** a person reopens a saved path offline several days after its first worksheet
- **THEN** the target and earlier attempts remain visible and another optional dated attempt can be started without a model request.

#### Scenario: Pause without a deadline

- **WHEN** the person pauses a path and chooses no next-review time
- **THEN** no overdue/failure state or reminder is invented and normal journal writing remains available.

#### Scenario: Optional review reminder

- **WHEN** the person explicitly enables review for one linked action plan
- **THEN** the existing single internal reminder applies; a path adds no duplicate or recurring reminder and Skip records no outcome.

#### Scenario: Preserve an optional review schedule

- **WHEN** saved practice review timing is recovered or unrelated path notes change after time-zone rules are updated
- **THEN** the chosen local time, supported zone and acknowledged instant obey cbt-worksheets' Preserved local schedules contract; only an explicit timing change resolves a new instant.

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

### Requirement: Independent path lifecycle

Practice paths SHALL have acknowledged revisions, timestamped correction history and D-014's 30-day restorable trash. Deleting a path SHALL leave its journal sources and independently authored linked exercises intact. Trashed paths SHALL leave active path lists; permanent deletion SHALL remove the path's retained content/history and associations from the live store.

#### Scenario: Trash and restore a path

- **WHEN** the person trashes a path and restores it within 30 days
- **THEN** its identity, notes and still-existing attempt links return, while the journal entry and exercises retain their own lifecycle.

#### Scenario: Linked attempt removed

- **WHEN** a linked worksheet or plan is trashed or permanently deleted
- **THEN** its text disappears from active path evidence, the path does not recreate it and the remaining attempts and independent path notes remain available.

#### Scenario: Stale path edit

- **WHEN** an edit is submitted with an older saved path revision
- **THEN** it reports a conflict and preserves the person's pending changes for review rather than silently overwriting the newer record.

#### Scenario: Clearing AI material while a save fails

- **WHEN** the person confirms clearing saved AI material but current path edits cannot be acknowledged
- **THEN** the dialog asks the person to save those edits first, keeps the edits and generated material intact, and does not issue the destructive clear operation.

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
