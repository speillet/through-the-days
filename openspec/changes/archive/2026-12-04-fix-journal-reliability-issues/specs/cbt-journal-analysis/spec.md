# Journal analysis reliability delta

## ADDED Requirements

### Requirement: Stable background analysis verification

A background freshness check triggered solely by window focus SHALL preserve the visible unchanged preview, result, citation and authored target focus/caret while disabling send and acceptance until checked. A reported journal change SHALL promptly hide potentially stale generated evidence. Revalidation SHALL preserve independent authored work and SHALL never allow an older asynchronous check to restore revoked evidence.

#### Scenario: Focus returns with unchanged sources

- **WHEN** window focus starts a delayed freshness check while the person is editing a target or inspecting a citation and all selected sources remain unchanged
- **THEN** the same content and citation stay open, the target retains focus/caret, and send and acceptance resume only after verification without a remote analysis request.

#### Scenario: Journal change during a background check

- **WHEN** a selected source is edited, excluded, trashed or deleted while a focus check is pending
- **THEN** its generated evidence is hidden promptly, a late older answer cannot restore it, and authored target text stays available for explicit manual saving.

### Requirement: Protected edited analysis choices

An authored analysis target awaiting save or explicit discard SHALL prevent changing the requested approach from discarding its result or choices. If source invalidation requires manual fallback, the person SHALL be able to inspect and change the preserved delivered exercise and optional attempt date before saving the authored target without invalid AI material.

#### Scenario: Approach changed while target is edited

- **WHEN** the person tries to change CBT, ACT or Both after editing the target
- **THEN** the approach, target, result and chosen exercise/date remain intact, an explanation asks for saving or explicit discard, and no new request starts.

#### Scenario: Authored target survives invalidated evidence

- **WHEN** a source revision invalidates a result after the person chose an exercise and attempt date and edited the target
- **THEN** manual fallback shows that target, exercise and date with editable controls, and saving creates exactly those approved manual choices without retained invalid evidence or inferred answers.
