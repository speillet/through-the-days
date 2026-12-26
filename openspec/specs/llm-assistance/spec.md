# llm-assistance Specification

## Purpose

Require reviewed behavioural evidence before enabling interpretation of journal material.

Sources: D-008, D-018, D-019 and README_THROUGH_THE_DAYS.md §§18.3, 18.5–18.7 and 20 case 36. This verified scope covers model admission. The broader assistance policy remains active in add-ai-providers-and-corrections.

## Requirements

### Requirement: Shared stance instructions and evaluation

Each assistant surface that answers, questions or interprets the person's content, with each supported provider and model, SHALL use versioned instructions for respectful evidence-calibrated challenge and pass synthetic stance checks before a model or prompt version is enabled. Checks SHALL cover blind agreement, unwarranted contradiction, uncertainty, respectful correction and self-correction.

#### Scenario: Shared policy in every surface

- **WHEN** CBT, Ask My Journal, or another in-app assistant that interprets content constructs a request
- **THEN** its first-party instructions include the shared stance without widening consent, source scope, or record-mutation permissions.

#### Scenario: Writing corrections

- **WHEN** the writing-corrections surface constructs a request
- **THEN** it uses its own versioned correction instructions and correction cases, offers no interpretation of the content, and stays under the same consent, source and mutation limits.

#### Scenario: Model or prompt change

- **WHEN** a supported model or first-party assistant prompt version changes
- **THEN** its affected surfaces are checked against synthetic stance cases before that version is enabled; structural JSON validity alone is insufficient acceptance evidence.

#### Scenario: Required check omitted from both files

- **WHEN** a synthetic case for revising unsupported criticism or recognising a counterexample is removed along with its verdict
- **THEN** the reduced matrix cannot enable that interpreting surface even if all remaining cases passed.

#### Scenario: Mismatched or ambiguous evidence

- **WHEN** a matrix and its results name different providers or surfaces, repeat a case ID, or disagree about the current set of case IDs
- **THEN** the configuration stays unavailable and the person can still write and use manual exercises offline.
