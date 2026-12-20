# personal-patterns

## Purpose

Explore descriptive associations using the journal's shared metric definitions, source visibility, method versions, and honest observation coverage.

Deterministic comparisons are delivered. Local retrieval of previously accepted topic associations is owned by personal-memory; it consumes semantic-topics versioned runs rather than installing an embedding adapter. Semantic score comparisons remain a separate extension. Evidence: docs/personal-patterns.md and docs/reviewed-topic-retrieval.md.

Sources: appendix INT-04/07/08 (§§6, 9–10, 13.4), D-010/D-017/D-038/D-039/D-041/D-042; shared product-guardrails and llm-assistance apply.

## Requirements

### Requirement: Shared definitions and denominators

Personal Patterns SHALL reuse existing score/action/keyword/goal definitions and distinguish lexical mentions from separately confirmed self-reported events, with dates, sample sizes, and source coverage.

#### Scenario: Different writing volumes

- **WHEN** the person compares keyword mentions across months with unequal word counts
- **THEN** both raw and per-1,000-word rates and recorded coverage are shown; mentions are not episodes.

#### Scenario: Missing follow-up

- **WHEN** an action plan has no explicit outcome
- **THEN** the comparison treats it as unknown rather than unsuccessful.

### Requirement: Qualified associations

Association views SHALL identify compared variables, observation count, time window, missingness, and confounding limits, avoiding causal, diagnostic, relapse-prediction, or wellbeing-forecast claims.

#### Scenario: Sparse observations

- **WHEN** a selected comparison lacks enough observations under its documented method
- **THEN** the app reports insufficient evidence rather than a broad trend.

#### Scenario: Activity and energy coexist

- **WHEN** recorded activity days are associated with particular reported energy values
- **THEN** the display says associated in these entries and does not claim the activity caused the values.

### Requirement: Current methods and display privacy

Local comparisons SHALL identify current method and dictionary versions, respect metric hiding, Gentle view and source exclusions, and clear obsolete responses after selection or source changes. They SHALL leave existing saved keyword runs unchanged and retain no new comparison history.

#### Scenario: Current dictionary differs from saved history

- **WHEN** the person compares a keyword with a revised approved family
- **THEN** the temporary result identifies the current revision and terms, and earlier saved keyword runs retain their original versions.

#### Scenario: Metric hidden

- **WHEN** the person hides a sensitive metric or enables Gentle view
- **THEN** the pattern view does not resurface its optional interpretation or score panel.

#### Scenario: Late result after source revocation

- **WHEN** a source is excluded while an earlier comparison read is in flight
- **THEN** that response cannot repopulate the view and a fresh comparison rechecks current permitted sources.

### Requirement: Bounded local comparisons

Local Personal Patterns SHALL compare two explicit non-overlapping periods or recorded activity groups using canonical calculations, separate Morning/Evening observations, per-measurement missingness and at least fourteen distinct comparable dates in each group before a descriptive difference. Below the threshold it SHALL show available data and Not enough data, without causal or statistical-significance claims.

#### Scenario: Threshold is per measurement and slot

- **WHEN** fourteen Morning dates have energy scores but only thirteen have mood scores, and Evening has fewer observations
- **THEN** only an energy comparison with fourteen eligible dates in both Morning groups is available; missing mood or Evening values cannot borrow other observations.

#### Scenario: Many actions in one entry

- **WHEN** an entry reports the selected activity several times
- **THEN** its scores enter the reported-activity group once; an entry without that report is labelled No activity reported rather than inactive.

#### Scenario: Blank writing

- **WHEN** entries have no eligible counted words
- **THEN** their lexical rates remain missing and those dates cannot satisfy the lexical comparison minimum.

#### Scenario: Read-only analysis

- **WHEN** the person compares a saved keyword or inspects a result
- **THEN** no keyword run, journal revision, goal event, exercise outcome, review note or tag is created or changed, including when source text contains instructions.

### Requirement: Explicit goal snapshots and plan outcomes

Period comparisons SHALL require an explicit temporary goal selection, honour hidden goals, and identify canonical goal snapshots by as-of date, actual window, stored unit and time zone. They SHALL preserve permission-aware current plan outcomes on chosen plan dates without treating missing follow-up or No longer relevant as failure.

#### Scenario: Goal is hidden or unselected

- **WHEN** a goal is hidden from the Goals library or has not been selected for this comparison
- **THEN** it contributes no snapshot or counter; comparison does not widen its saved surface permissions.

#### Scenario: Goal rolling window differs

- **WHEN** a selected goal uses a seven-day window and a comparison period spans a month
- **THEN** the goal snapshot identifies its actual seven-day window and is not labelled a month total.

#### Scenario: Outcome date differs

- **WHEN** a plan dated in a period has a later reported outcome or no follow-up
- **THEN** its current outcome is counted on that plan's chosen date rather than on the follow-up date, and missing follow-up stays explicitly unknown; derived reviews add no extra plan.

### Requirement: Versioned semantic rescanning

Optional semantic pattern retrieval SHALL distinguish uncertain topics from lexical mentions and confirmed events, identify method/model/dictionary versions, and retain distinct derivative run metadata when methods change without silently reinterpreting earlier results.

#### Scenario: Semantic dictionary changes

- **WHEN** a new dictionary or model triggers semantic rescanning
- **THEN** the new result has a distinct versioned run and does not silently relabel an older result as if calculated by the new method.
