# semantic-topics

## Purpose

Explore optional model interpretations while preserving their uncertainty and source provenance, separate from deterministic matches and reported events.

Sources: README_THROUGH_THE_DAYS.md §§15–16, D-039; shared llm-assistance policy.

## ADDED Requirements

### Requirement: Separate reviewable semantic method

The system SHALL label semantic topics as model interpretations, expose their source passages and uncertainty for review, and keep their counts separate from exact matches, lexical families and self-reported events.

#### Scenario: Literal denial and uncertain topic

- **WHEN** a passage says the person ruminated less and a model interprets a related topic
- **THEN** the result is reviewable and is not presented as a confirmed rumination episode or added to literal counts.

### Requirement: Source consent and deletion

Remote topic analysis SHALL require an exact source preview and explicit consent under the existing assistance policy and SHALL honour source exclusions, deletion and sensitive-category visibility. Each preview SHALL authorize at most one send attempt, including failed and concurrent sends.

#### Scenario: Source permission revoked

- **WHEN** the person excludes or permanently deletes a source
- **THEN** its retained generated passages disappear from topic views and rescans cannot restore them from an earlier result.

#### Scenario: Failed or concurrent send

- **WHEN** a send fails or another send uses the same preview while its request is pending
- **THEN** that preview cannot start another provider request, and retrying requires a new exact preview and explicit consent.

### Requirement: Versioned model rescans

A model or prompt change SHALL create distinct run metadata with coverage, method versions and review state, keeping earlier metadata separate without retaining deleted source text.

#### Scenario: Changed model

- **WHEN** an authorised corpus is analysed with a different tested model or prompt
- **THEN** the result identifies the new version and does not silently replace the meaning of the prior run.

### Requirement: Explicit bounded topic selection

The system SHALL start semantic exploration from a saved person-chosen topic and explicitly selected eligible journal fields. It SHALL refuse changed, hidden, excluded, duplicate or oversized selections before sending, without silently truncating sources or starting background requests.

#### Scenario: Oversized selection

- **WHEN** more than twelve fields, seven selected dates or 8,000 UTF-8 bytes are selected
- **THEN** no request starts and the person can choose a smaller selection.

#### Scenario: Changed selection

- **WHEN** a selected field or topic changes after preview
- **THEN** the old preview cannot authorize dispatch or persistence of the changed content.

### Requirement: Verified original passages

The system SHALL accept only unique IDs from a deterministic original-language passage catalogue, with source revisions and documented UTF-16 offsets. It SHALL render finite English relation/confidence labels and never treat a negation, hypothetical or qualified mention as a confirmed event.

#### Scenario: Fabricated evidence

- **WHEN** a provider invents a passage ID, repeats one or adds unexpected fields
- **THEN** no unchecked interpretation is displayed or saved.

### Requirement: Intentional retention and shared authority

The system SHALL keep topic replies ephemeral until explicitly saved, reuse the existing AI session/request authority and gate models for the semantic surface independently. Saved runs SHALL recover source/review metadata without copying source text or changing journal, goal or tag records.

#### Scenario: Unretained result

- **WHEN** the person leaves an unsaved result or cancels an active request
- **THEN** no private payload is persisted and late replies cannot restore the abandoned view.

#### Scenario: Other surface evaluated

- **WHEN** a model passed CBT evaluation but has no passing semantic evaluation
- **THEN** semantic sending remains unavailable.

### Requirement: Gentle semantic presentation

Gentle view SHALL hide optional semantic statistics while preserving source reading, review choices and run method metadata, without changing saved interpretations or review state.

#### Scenario: Quiet source review

- **WHEN** the person reads a saved current semantic run with Gentle view enabled
- **THEN** its original passages and review choices remain available while numerical topic summaries are hidden.

### Requirement: Recoverable source-free retained runs

Retained topic runs SHALL use the journal's protected upgrade and canonical encrypted recovery, preserve content-free retry/deletion identities, and refuse a delayed save that would recreate a deleted run. Topic corruption SHALL NOT block journal writing.

#### Scenario: Deleted run retry

- **WHEN** a previously saved and subsequently deleted run is submitted again with the same creation identity
- **THEN** it remains deleted, including after encrypted recovery.

#### Scenario: Corrupt derived metadata

- **WHEN** retained topic metadata is unreadable
- **THEN** independent journal writing still works and recovery refuses invalid metadata before replacing the current journal.
