# cbt-worksheets Specification

## Purpose

Offer optional structured thought records and small-action reflection that remain fully usable without AI or connectivity.

Sources: README_THROUGH_THE_DAYS.md §§18.1–18.4, 18.6–18.7, 20 case 18.

## Requirements

Additional sources: D-030–D-031; ACT guided answers and immutable templates are owned by act-practices, journal interpretation by cbt-journal-analysis, flexible attempts by cbt-practice-paths and finite actions by cbt-worksheets.

### Requirement: Offline thought record

The system SHALL offer D-013’s seven-step manual thought record: situation, emotions with optional intensity, automatic thought, supporting facts, qualifying facts, a believable balanced alternative, and feelings afterwards with an optional next step. All answers SHALL be optional, and first-party questions SHALL use the wording recorded in the design.

#### Scenario: No model installed

- **WHEN** the person starts a thought record offline without an LLM
- **THEN** all seven manual stages are available.

#### Scenario: No emotional improvement

- **WHEN** the person's final emotion intensity is unchanged
- **THEN** the exercise does not mark this as failure.

#### Scenario: Gentle thought record

- **WHEN** the person uses a thought record in Gentle view
- **THEN** the text questions remain available while optional numeric intensity controls and their numeric qualifiers are hidden without deleting saved values.

### Requirement: Resumable separate answers

Worksheets SHALL save after each step, support Skip, Pause, and Back to Journal, and keep session answers separate from journal prose.

#### Scenario: Interrupted exercise

- **WHEN** the person pauses or quits after a saved partial answer
- **THEN** the same worksheet resumes with the saved answer and the journal text is unchanged.

#### Scenario: Save failure before leaving a step

- **WHEN** saving a changed answer fails before Skip, Pause, or Return to Journal
- **THEN** the answer remains available for retry and the interface does not claim it was saved or silently discard it.

### Requirement: Worksheet and plan lifecycle

Worksheets and action plans SHALL use a 30-day restorable trash period and retain timestamped correction history until permanent deletion, as confirmed in D-014. Trashed records SHALL be excluded from active evidence. Deleting an exercise SHALL leave its source journal entry unchanged; independently retained encrypted backups SHALL keep their separate lifecycle.

#### Scenario: Restore a worksheet

- **WHEN** a person trashes a partially answered worksheet and restores it within 30 days
- **THEN** its identity, answers and correction history remain available while its source journal entry is unchanged.

#### Scenario: Expired exercise

- **WHEN** a worksheet or plan has been in trash for 30 days
- **THEN** it is no longer restorable and the next purge permanently removes it and its correction history from the live journal.

#### Scenario: Correct an answer

- **WHEN** a person changes a saved answer or reported outcome
- **THEN** the current record advances its revision while history retains the earlier user-authored value and its original recording time.

#### Scenario: Recover authored exercise records

- **WHEN** a validated encrypted backup is restored into an isolated journal
- **THEN** saved worksheets, plans, trash state and correction history are restored with their identities and original timestamps.

### Requirement: Feasible actions and outcomes

The system SHALL support behavioural activation and problem solving with manageable actions, optional review dates, obstacles/adaptations, and explicitly reported outcome states.

#### Scenario: Planned action

- **WHEN** the person schedules a small step without later confirmation
- **THEN** it remains planned rather than completed.

#### Scenario: Follow-up skipped

- **WHEN** the person declines the optional next-check-in follow-up
- **THEN** the app continues without a penalty or repeated mandatory question.

#### Scenario: Practice-created plan uses the journal zone

- **WHEN** a small-action or problem-solving plan is created as a first or later practice attempt
- **THEN** its unscheduled planned/review zones start with the journal's current time-zone preference, matching standalone plans; unreadable preferences use the app's displayed defaults without changing the stored preference payload.

#### Scenario: First schedule on an older unscheduled plan

- **WHEN** the person first enters a planned or review clock time on an older plan with that time still empty
- **THEN** the displayed preference zone is used for that new schedule rather than silently retaining an earlier default UTC zone; an already chosen schedule retains its stored zone.

#### Scenario: Outcome time in the person's zone

- **WHEN** an action outcome is read from its practice path or plan editor
- **THEN** its original recording instant is displayed in the current preference zone, independently of the zone used for the plan's schedule.

### Requirement: Preserved local schedules

Action plans SHALL retain their chosen local times, supported zones and acknowledged resolved instants through unrelated edits, history, trash and encrypted recovery, even when time-zone rules change. Reminders SHALL use the stored instant. Only an explicit local-time or zone change SHALL resolve a new instant; new ambiguous/nonexistent choices SHALL be rejected without losing the previous saved record.

#### Scenario: Rules change after scheduling

- **WHEN** a valid saved schedule resolves differently, ambiguously or not at all under an updated rules database
- **THEN** the existing instant and authored local-time/zone survive backup validation, restore, trash recovery and unrelated note/outcome edits instead of making the journal unrecoverable.

#### Scenario: Explicitly revise a schedule

- **WHEN** the person changes a local time or its zone
- **THEN** the new instant is resolved under the current rules and acknowledged only if valid; unchanged schedules keep their stored instant, and reminder eligibility uses that acknowledged instant.

### Requirement: Optional supportive framing

The system SHALL present exercises as optional reflection tools, keep English first-party questions, and avoid diagnostic labels or claims of established clinical effectiveness.

#### Scenario: Return to journal

- **WHEN** the person declines or exits an exercise
- **THEN** normal journal editing remains available without completing the exercise.

### Requirement: Prediction-to-learning experiments

The system SHALL let a person explicitly create an optional behavioural experiment from an action plan or manually, recording a prediction, feasible step, effort, optional review time, observed outcome, and lesson without requiring emotional improvement.

#### Scenario: No AI required

- **WHEN** the person creates an experiment with no model installed
- **THEN** prediction, step, optional schedule, observation, and lesson can all be recorded manually.

#### Scenario: Declined suggestion

- **WHEN** the person declines a suggested action
- **THEN** no approved experiment or decision is stored.

#### Scenario: Neutral follow-up

- **WHEN** the person reviews an experiment as Done, Partly, Not yet, or No longer relevant, or chooses Skip
- **THEN** only an explicitly chosen outcome is recorded; Skip invents neither completion nor failure.

#### Scenario: Retrospective correction

- **WHEN** the person edits a prediction or outcome later
- **THEN** the edit is auditable without replacing the original recorded timestamps.

#### Scenario: Deleted experiment

- **WHEN** the person deletes an experiment
- **THEN** it is removed from active timeline layers and derived results, and stale cached excerpts are invalidated.

### Requirement: Bounded action review

Experiment reminders SHALL be off by default and offer at most one explicitly enabled internal reminder per plan at the first visible check-in after its chosen due time, as confirmed in D-015. Skip SHALL consume the reminder without recording an outcome or repeating the prompt. This milestone SHALL schedule no macOS notification and SHALL respect Gentle view and the person's ability to pause.

#### Scenario: No reminder consent

- **WHEN** the person creates a plan without enabling a review reminder
- **THEN** no automatic review notification is scheduled.

#### Scenario: Skip an enabled reminder

- **WHEN** the person skips an enabled reminder at a check-in after its due time
- **THEN** the app continues, no outcome is invented, and the same reminder is not offered again.

#### Scenario: Reminder below the writing

- **WHEN** a due reminder is mounted below the writing but has not entered the visible foreground check-in
- **THEN** mounting, writing or changing slot/date does not consume it; the single offer is consumed only after becoming visible or an explicit reminder interaction, and no outcome is inferred.

#### Scenario: Gentle check-in

- **WHEN** Gentle view hides tracking prompts
- **THEN** the optional review reminder remains hidden and unconsumed for a later eligible visible check-in.

### Requirement: Optional practice association

An existing thought record or action plan SHALL optionally belong to one practice path while remaining its sole authority for answers, predictions, outcomes and history. Starting a new practice attempt SHALL create a distinct existing record type; changing the path target SHALL not rewrite earlier exercises or infer outcomes. Standalone manual creation SHALL remain available.

#### Scenario: Exercise without a path

- **WHEN** a person starts a manual thought record without analysing journal text
- **THEN** the complete existing offline worksheet flow remains available without a practice association or AI requirement.

#### Scenario: Open from either surface

- **WHEN** a linked exercise is edited from CBT Exercises and later opened from its practice path
- **THEN** both surfaces show the same acknowledged record, answers, original timestamps and correction history.

#### Scenario: Path target corrected

- **WHEN** a person changes a path's target after recording an attempt
- **THEN** the earlier worksheet/plan keeps its own answers and version history and no outcome is changed.

#### Scenario: Derived counts and source permissions

- **WHEN** a linked worksheet or plan appears in Weekly Review or the optional CBT timeline layer
- **THEN** its existing chosen-date counting and source-permission rules apply once, without an extra observation for its path association or resurfacing stale source-derived analysis.

### Requirement: Explicit ACT-origin action

The system SHALL let the person explicitly create an existing action plan from an ACT reflection while keeping the reflection and plan as separate authorities. Writing a value/action or completing reflection SHALL create no plan automatically. The existing optional schedule, single opt-in reminder and explicit outcomes SHALL apply without a duplicate ACT plan store.

#### Scenario: Action considered without a plan

- **WHEN** a person answers a values/action question and completes or pauses the reflection without confirming a plan
- **THEN** only the guided answers are saved; no plan, goal, win, reminder or action outcome is created.

#### Scenario: Explicit manageable action

- **WHEN** the person reviews and confirms a small action from an ACT reflection
- **THEN** one existing action-plan record owns its step, optional schedule/review, later observation, outcome and correction history, with an explicit typed origin link rather than a second plan or outcome store in the guided answers.

#### Scenario: Later review or decline

- **WHEN** the person later chooses Done, Partly, Not yet, No longer relevant or skips the linked action's review
- **THEN** only the explicit plan outcome is recorded, Skip invents no outcome, and the ACT value is never marked completed or failed.

#### Scenario: Origin removed

- **WHEN** the ACT reflection is trashed or permanently deleted
- **THEN** active derived evidence follows the linked-source permission rules while the independently authored plan remains available and is not deleted or recreated automatically.

#### Scenario: Action preview is already open

- **WHEN** a person has edited the finite step in an open ACT action preview and activates its opener again
- **THEN** the pending step and creation identity remain unchanged, no plan is created and explicit confirmation or cancellation remains required.

#### Scenario: Action response is lost after reflection edits

- **WHEN** an action creation commits but its response is lost, the person later edits reflection answers and retries the unchanged proposed action
- **THEN** the original confirmed action request returns the same plan without a duplicate or changed step, while the later reflection answers save independently.

#### Scenario: Confirmation waits for reflection saving

- **WHEN** a person confirms an action while its reflection still has an unacknowledged answer save
- **THEN** the confirmed action text stays visible and protected from editing during the pending save, creation waits for acknowledgement and a failed save preserves the proposal for retry.
