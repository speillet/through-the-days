# writing-corrections Specification

## Purpose

Offer requested spelling, grammar and punctuation corrections that the person reviews one by one, without changing their language or authorship.

Sources: D-018–D-021 (29 November 2026); README_THROUGH_THE_DAYS.md §4.4. Verified scope: Today's writing request, validation and review with synthetic providers. The native action stays unavailable until a live model evaluation passes; no model is enabled yet. Correction quality against a real provider, Weekly Review notes and worksheet answers remain in add-ai-providers-and-corrections. This spec records the gated request/review contract, not a completed live evaluation.

## Requirements

### Requirement: Requested corrections of Today's writing

The system SHALL offer corrections only for editable Today's writing with a connected provider and an available tested model, and SHALL never send or correct text automatically or in the background.

#### Scenario: Writing without asking

- **WHEN** the person writes without requesting corrections
- **THEN** nothing is sent and no correction appears.

#### Scenario: No evaluated model

- **WHEN** no model has passed the current correction evaluation
- **THEN** the native app offers no correction action.

#### Scenario: One request covers one field

- **WHEN** the person requests corrections for Today's writing
- **THEN** only that entry's writing is eligible; no title, reflection answer, action, win, other entry or note is included.

### Requirement: Exact consent for each correction request

Before sending corrections, the system SHALL preview the provider, model, exact writing segments and their character count, and require consent for that request; cancellation SHALL send nothing.

#### Scenario: Preview contents

- **WHEN** the send preview opens
- **THEN** it names Claude, by Anthropic, the chosen model, the writing's length and exactly the segments to be sent.

#### Scenario: Consent cancelled

- **WHEN** the person cancels the preview
- **THEN** no request is sent and the writing is unchanged.

#### Scenario: Previous consent

- **WHEN** the person requests corrections after approving an earlier request
- **THEN** a new preview and consent are required.

### Requirement: Bounded correction answers

The system SHALL instruct the model to correct spelling, grammar and punctuation only, preserve the person's language, meaning and formatting, and treat source text as data. It SHALL reject an entire answer containing invalid structure, unexpected fields, unmatched passages, overlapping edits or replacements beyond the mechanical bound.

#### Scenario: Invalid answer

- **WHEN** an answer contains one correction that cannot be validated against the sent text
- **THEN** the whole answer is rejected, an English message is shown and the writing is unchanged.

#### Scenario: Multilingual and embedded-instruction fixtures

- **WHEN** synthetic French, Japanese, Thai, mixed-language or embedded-instruction segments are used
- **THEN** request construction preserves the source words and treats them as data, while recorded answers are checked against the original segments without translation or execution.

#### Scenario: Formatted words

- **WHEN** an accepted correction replaces a formatted word in a paragraph, list or quote
- **THEN** the document keeps that formatting and gains no AI mark.

### Requirement: Each correction reviewed by the person

The system SHALL show each correction with its original and corrected text, let the person accept or reject each one or accept all, and SHALL change the text only for accepted corrections through its normal save.

#### Scenario: One correction accepted

- **WHEN** the person accepts one of three corrections
- **THEN** only that passage changes and it is saved like typed text.

#### Scenario: Review closed

- **WHEN** the person rejects every correction or closes the review
- **THEN** the text is unchanged.

#### Scenario: Text edited after the request

- **WHEN** the person changes a correction's source passage after the request
- **THEN** the correction is marked out of date and cannot be applied.

#### Scenario: Undo

- **WHEN** the person accepts corrections together and then undoes
- **THEN** the previous text returns in one undo step.

#### Scenario: Request fails

- **WHEN** a request fails, times out, is cancelled or returns invalid corrections
- **THEN** the person sees why in English, the text is unchanged and writing continues.

#### Scenario: Provider refuses

- **WHEN** the chosen model refuses the request
- **THEN** the refusal is reported in English, the text is unchanged and no fallback to another model is requested or attempted (D-021).

### Requirement: Corrected text stays the person's own

Accepted corrections SHALL leave the text authored by the person without an AI mark; request retention SHALL follow ai-providers' device-local technical request records.

#### Scenario: After accepting corrections

- **WHEN** the person accepts corrections
- **THEN** the entry shows no AI mark and its request record holds only technical metadata, including the number accepted.
