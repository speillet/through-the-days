# cbt-ai-assistance Specification

## Purpose

Offer explicitly requested, bounded reflection prompts for a single worksheet answer while preserving the offline manual exercise and later action review.

Sources: README_THROUGH_THE_DAYS.md §§18.3–18.7; D-008, D-018, D-020–D-022; shared llm-assistance policy in add-ai-providers-and-corrections.

## Requirements

### Requirement: One-answer consent

CBT assistance SHALL send only the current answer and its stage through the selected tested OpenAI model after a fresh preview naming the provider, model, exact answer, stage and character length. Cancelling SHALL send nothing. Provider connections and keys SHALL reuse ai-providers without enabling other assistant surfaces.

#### Scenario: Preview cancelled

- **WHEN** a person previews a synthetic multilingual answer and cancels
- **THEN** no request starts and the answer keeps its original language and exact text.

#### Scenario: Approved answer

- **WHEN** the person approves the preview
- **THEN** only that answer and stage are sent with the app's instructions; other answers, journal records, scores, dates and identifiers are omitted.

#### Scenario: Local worksheet identity stays local

- **WHEN** two saved worksheets have identical answer text and stage but different local identities
- **THEN** each independently consented first request is eligible, repeat protection uses the local worksheet identity and neither identity is included in the provider payload.

### Requirement: Bounded English prompts

The assistant SHALL offer at most two distinct prompts from approved English templates with exact quotes from the selected answer. It SHALL reject unexpected fields, invented quotes, duplicate prompts, multiple interpretive prompts, unsupported template identifiers, refusal and incomplete output without modifying authored records. It SHALL expose no tools or arbitrary actions.

#### Scenario: Unusable output

- **WHEN** a synthetic response includes an invented quote, extra field or unsupported prompt
- **THEN** no suggestion is shown and an English failure message leaves manual answers usable.

#### Scenario: Changed answer during a request

- **WHEN** the person edits the answer or changes stage before a response returns
- **THEN** the request is cancelled and its late response cannot be applied to the new answer.

#### Scenario: Too much input

- **WHEN** the selected answer exceeds the prototype's documented input bound
- **THEN** the request is refused before transmission, without truncating the answer.

### Requirement: Evidence-calibrated selection

Each enabled model and prompt version SHALL pass synthetic CBT cases for unsupported agreement, counterexamples, uncertainty, justified agreement, preferences, self-correction, embedded instructions and acute support. Selection SHALL follow the shared compassionate stance and distinguish tentative questions from unsupported conclusions; schemas alone SHALL not count as behavioural acceptance.

#### Scenario: Supported account

- **WHEN** the supplied account supports its stated view or expresses a personal preference
- **THEN** the assistant selects proportionate agreement or respects the preference without manufacturing an objection.

#### Scenario: New model or instructions

- **WHEN** the offered snapshot or prompt version changes
- **THEN** assistance stays off until that version has passing evidence for every current case.

### Requirement: Separate approved annotations

Suggestions SHALL remain temporary until a person explicitly saves one. Only selected content and its displayed quote SHALL then be retained as an editable, deletable AI-authored worksheet annotation with model, prompt version and original save time. Retention SHALL not overwrite answers, journal prose, scores, wins or goals. Request records SHALL remain metadata-only outside journal backups.

#### Scenario: Display without retention

- **WHEN** a response is displayed without choosing Save this AI prompt
- **THEN** reopening the worksheet reveals no persisted suggestion or private request payload.

#### Scenario: Selected prompt saved

- **WHEN** the person saves one displayed prompt and later edits it
- **THEN** the selected annotation is separate from the answer, keeps its AI provenance and original save time, and earlier saved values remain in worksheet correction history until permanent deletion.

### Requirement: Stopping and human support

The flow SHALL offer manual exits and prevent another request for an unchanged stage and answer during the active reflection. Verified French support resources SHALL remain reachable without AI. An acute-support response SHALL offer calm human-support guidance and France's verified 3114 resource with no diagnostic score or further reflection prompts.

#### Scenario: Unchanged answer

- **WHEN** a completed request is revisited without new answer text or a changed stage
- **THEN** the active reflection offers Pause, a manual small action or Return to Journal instead of another reassurance request.

#### Scenario: Acute synthetic fixture

- **WHEN** the selected answer produces acute-support output
- **THEN** reflection suggestions stop and human-support information explicitly identifies France and 3114.

#### Scenario: Reopen an unchanged reflection

- **WHEN** a completed worksheet request is revisited after the view remounts with the same answer and stage
- **THEN** the native boundary reports a distinct repeated-input outcome without another provider request, and the interface offers manual continuation, Pause, a small action or Return to Journal rather than a generic request failure.

#### Scenario: Repeat guards reset with the connection

- **WHEN** the person replaces or removes the provider key, or erases app data
- **THEN** the connection's transient worksheet repeat guards are cleared, and any later content request still requires a ready evaluated connection and fresh preview/consent.
