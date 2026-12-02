# ACT-origin action plans

## ADDED Requirements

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
