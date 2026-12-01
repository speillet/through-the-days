# cbt-worksheets Specification

## Purpose

Offer optional structured thought records and small-action reflection that remain fully usable without AI or connectivity.

Sources: README_THROUGH_THE_DAYS.md §§18.1–18.4, 18.6–18.7, 20 case 18.

## Requirements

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

Experiment reminders SHALL be off by default and offer at most one explicitly enabled internal reminder per plan at the first check-in after its chosen due time, as confirmed in D-015. Skip SHALL consume the reminder without recording an outcome or repeating the prompt. This milestone SHALL schedule no macOS notification and SHALL respect Gentle view and the person's ability to pause.

#### Scenario: No reminder consent

- **WHEN** the person creates a plan without enabling a review reminder
- **THEN** no automatic review notification is scheduled.

#### Scenario: Skip an enabled reminder

- **WHEN** the person skips an enabled reminder at a check-in after its due time
- **THEN** the app continues, no outcome is invented, and the same reminder is not offered again.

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
