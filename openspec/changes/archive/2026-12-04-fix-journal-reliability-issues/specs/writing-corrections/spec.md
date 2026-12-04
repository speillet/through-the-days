# Correction lifecycle reliability delta

## ADDED Requirements

### Requirement: Cancellation of abandoned correction work

A pending writing-correction operation SHALL be cancelled when its view is abandoned and before journal restoration or app-data erasure, alongside any pending OpenAI operation. Unsent stages SHALL stop and late answers SHALL not reopen review, apply corrections or recreate erased request data. Leaving a completed review SHALL still record the actual accepted count once without changing authored writing.

#### Scenario: Entry or slot left during a pending correction

- **WHEN** a consented correction is pending and its view is unmounted or the person switches to another entry/slot
- **THEN** cancellation is requested and a late reply cannot appear or change either entry.

#### Scenario: Restore or erase during a pending correction

- **WHEN** restoration or erasure replaces journal data while a Claude correction or OpenAI request is pending
- **THEN** both providers are cancelled before replacement begins and late work cannot apply a result or recreate erased metadata.

#### Scenario: Completed review left

- **WHEN** the person leaves an already completed correction review after accepting some current corrections
- **THEN** its final technical record is finished once with the actual accepted count and no new correction request or writing change occurs.
