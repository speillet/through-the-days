# writing-corrections Specification

## Purpose

Offer requested spelling, grammar and punctuation corrections that the person reviews one by one, without changing their language or authorship.

Sources: D-018–D-021, D-044 and README_THROUGH_THE_DAYS.md §4.4. Today's writing, Weekly Review notes and seven-stage thought-record answers have synthetic Claude, OpenAI and OpenRouter request, validation and review coverage. Live quality remains unverified. No live correction model is enabled.

## Requirements

### Requirement: Requested corrections of supported fields

The system SHALL offer corrections for editable Today's writing, Weekly Review notes and D-013 thought-record answer text only with a connected provider and an available tested model, and SHALL never send or correct text automatically or in the background.

#### Scenario: Writing without asking

- **WHEN** the person writes without requesting corrections
- **THEN** nothing is sent and no correction appears.

#### Scenario: No evaluated model

- **WHEN** no model has passed the current correction evaluation
- **THEN** the native app offers no correction action.

#### Scenario: One request covers one field

- **WHEN** the person requests corrections for Today's writing
- **THEN** only that entry's writing is eligible; no title, reflection answer, action, win, other entry or note is included.

#### Scenario: Weekly notes are the only field sent

- **WHEN** the person previews a correction request from Weekly Review
- **THEN** the preview names the notes field and contains only the currently authored notes, never the deterministic summary, counts, source entries or exercise answers.

#### Scenario: One thought-record answer is the only field sent

- **WHEN** the person previews corrections for Your answer at one of D-013's seven thought-record stages
- **THEN** the preview contains only that answer's text, without other answers, intensities, optional next steps, retained prompts, source quotations or journal writing.

### Requirement: Exact consent for each correction request

Before sending corrections, the system SHALL preview the provider, model, exact writing segments and their character count, and require consent for that request; cancellation SHALL send nothing.

#### Scenario: Preview contents

- **WHEN** the send preview opens
- **THEN** it names the selected provider and model and shows the exact segments and character count.

#### Scenario: Several eligible providers

- **WHEN** several connected providers have available tested correction models
- **THEN** the preview lets the person choose the provider, identifies its selected model and billing account and shows the exact field text and character count before any send.

#### Scenario: OpenRouter preview

- **WHEN** the person chooses OpenRouter for a correction
- **THEN** the preview names OpenRouter, the receiving model provider and the exact model. It shows the billed account and only the approved field. Cancelling leaves the field untouched and sends nothing.

#### Scenario: Provider stays bound to consent

- **WHEN** the person confirms a correction with a selected connection
- **THEN** only that connection sends the approved segments. Cancellation and the final accepted count stay with that connection. A refusal leaves the text unchanged without fallback.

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

#### Scenario: Partial grapheme span

- **WHEN** a proposed correction starts or ends inside a combining-accent or emoji grapheme cluster
- **THEN** native validation refuses that span before display or acceptance, while an exact whole-cluster correction can still be reviewed without normalising or duplicating the person's original text.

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

#### Scenario: Touching corrections accepted together

- **WHEN** one correction adds characters exactly where the next correction begins and the person chooses Accept all
- **THEN** both intended replacements are applied once without corrupting their shared boundary, and ordinary autosave and undo retain the authored document.

#### Scenario: Results arrive while typing

- **WHEN** requested corrections arrive while the editor has the active caret
- **THEN** the review becomes available without taking focus, so subsequent typing continues in the same editor; explicit review actions keep an accessible next-action or Close focus target.

#### Scenario: Undo and redo while review remains open

- **WHEN** the person accepts a correction and then undoes or redoes that editor change
- **THEN** accepted/pending/out-of-date states and the count recorded on close follow the actual document; undone corrections and unchanged neighbours become actionable again, and Accept all is absent when no current pending correction is applicable.

#### Scenario: Weekly notes conflict while corrections are open

- **WHEN** saving weekly notes reports that another revision has changed their text
- **THEN** the local notes stay intact, correction preview/request/review work is closed or cancelled, no further correction is applied, and the existing Keep my text or Load saved text choice resolves the conflict before a fresh correction request.

#### Scenario: Leave the corrected week

- **WHEN** the person changes weeks or leaves Weekly Review with a correction preview, request or review open
- **THEN** that correction work cannot affect another week, any late response is ignored, and accepted text follows the existing acknowledged-save and leave protection.

#### Scenario: Corrected worksheet answers remain separate

- **WHEN** the person accepts a correction to one thought-record answer
- **THEN** only that answer's text follows the existing worksheet save and history; the source entry, other answers, intensities, optional next steps, retained-prompt provenance and completion state are not inferred or changed.

#### Scenario: Leave the corrected worksheet stage

- **WHEN** the person requests a stage change or leaves the thought record with a correction preview, request or review open
- **THEN** that correction work is closed or cancelled, a late answer cannot affect another stage or worksheet, and failed saves keep local answers available under the existing navigation protection.

#### Scenario: Resolve a worksheet conflict

- **WHEN** an external revision conflicts with a corrected answer and the person chooses Keep my text or Load saved text
- **THEN** the existing explicit choice resolves the worksheet conflict, new correction work requires fresh consent, and local undo cannot restore text discarded by that replacement, even when the loaded answer happens to match the previous visible text.

### Requirement: Corrected text stays the person's own

Accepted corrections SHALL leave the text authored by the person without an AI mark; request retention SHALL follow ai-providers' device-local technical request records.

#### Scenario: After accepting corrections

- **WHEN** the person accepts corrections
- **THEN** the entry shows no AI mark and its request record holds only technical metadata, including the number accepted.

### Requirement: Cancellation of abandoned correction work

A pending writing-correction operation SHALL be cancelled when its view is abandoned and before journal restoration or app-data erasure, alongside any pending OpenAI operation. Unsent stages SHALL stop and late answers SHALL not reopen review, apply corrections or recreate erased request data. Leaving a completed review SHALL still record the actual accepted count once without changing authored writing.

#### Scenario: Entry or slot left during a pending correction

- **WHEN** a consented correction is pending and its view is unmounted or the person switches to another entry/slot
- **THEN** cancellation is requested and a late reply cannot appear or change either entry.

#### Scenario: Restore or erase during a pending correction

- **WHEN** restoration or erasure replaces journal data while a Claude, OpenAI or OpenRouter request is pending
- **THEN** all pending provider requests are cancelled before replacement begins and late work cannot apply a result or recreate erased metadata.

#### Scenario: Completed review left

- **WHEN** the person leaves an already completed correction review after accepting some current corrections
- **THEN** its final technical record is finished once with the actual accepted count and no new correction request or writing change occurs.

### Requirement: Local human-support access for corrections

The system SHALL keep the existing France human-support resources available as an explicitly opened local disclosure alongside correction fields, without requiring a provider, classifying the text or starting a request (D-044).

#### Scenario: Support without a provider

- **WHEN** no correction model is connected and the person opens human-support resources next to their writing or weekly notes
- **THEN** the existing resources appear locally, remain closed until requested and send no journal text.

#### Scenario: Acute distress in a correction field

- **WHEN** a correction field describes acute distress
- **THEN** the request still offers only mechanical corrections, without content classification or unsolicited guidance, and the person can open the existing France human-support resources locally without sending text (D-044).
