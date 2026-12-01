# Practice-linked worksheets and plans

## ADDED Requirements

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
