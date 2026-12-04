# Background flush reliability delta

## ADDED Requirements

### Requirement: Quiet background flushing of creation drafts

Background save attempts on window blur or hiding SHALL flush saveable writing without treating an unconfirmed worksheet, plan, path, analysis target or ACT action as an attempted departure. Such creation drafts SHALL remain pending and SHALL create no record or leave-warning solely because the window loses focus. Explicit navigation, close, quit, restore and erasure SHALL retain their pending-input protections.

#### Scenario: Creation form loses window focus

- **WHEN** an unconfirmed creation draft is pending and its window loses focus or becomes hidden
- **THEN** its input remains intact and pending without a leave-only error or automatic record creation, while other saveable writing is flushed.

#### Scenario: Explicit action with pending creation

- **WHEN** the person explicitly tries to leave, close, quit, restore or erase while that draft is pending
- **THEN** the existing guard still explains and blocks the action until the person completes or explicitly discards the draft.
