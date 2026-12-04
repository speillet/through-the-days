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

#### Scenario: Action preview is already open

- **WHEN** a person has edited the finite step in an open ACT action preview and activates its opener again
- **THEN** the pending step and creation identity remain unchanged, no plan is created and explicit confirmation or cancellation remains required.

#### Scenario: Action response is lost after reflection edits

- **WHEN** an action creation commits but its response is lost, the person later edits reflection answers and retries the unchanged proposed action
- **THEN** the original confirmed action request returns the same plan without a duplicate or changed step, while the later reflection answers save independently.

#### Scenario: Confirmation waits for reflection saving

- **WHEN** a person confirms an action while its reflection still has an unacknowledged answer save
- **THEN** the confirmed action text stays visible and protected from editing during the pending save, creation waits for acknowledgement and a failed save preserves the proposal for retry.
