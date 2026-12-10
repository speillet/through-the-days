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

Remote topic analysis SHALL require an exact source preview and explicit consent under the existing assistance policy and SHALL honour source exclusions, deletion and sensitive-category visibility.

#### Scenario: Source permission revoked

- **WHEN** the person excludes or permanently deletes a source
- **THEN** its retained generated passages disappear from topic views and rescans cannot restore them from an earlier result.

### Requirement: Versioned model rescans

A model or prompt change SHALL create distinct run metadata with coverage, method versions and review state, keeping earlier metadata separate without retaining deleted source text.

#### Scenario: Changed model

- **WHEN** an authorised corpus is analysed with a different tested model or prompt
- **THEN** the result identifies the new version and does not silently replace the meaning of the prior run.
