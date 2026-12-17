# act-practices Specification

## Purpose

Offer optional, bounded ACT reflection and personally chosen action alongside CBT, preserving independent authored answers and flexible offline continuation without requiring thought disputation or symptom improvement.

Sources: README_THROUGH_THE_DAYS.md §§18.1–18.8; D-013–D-015, D-023–D-025, D-030 and D-031. This capability owns ACT template content and guided answers; shared `llm-assistance` owns assistant conduct/consent, `cbt-journal-analysis` owns selected-source interpretation and `cbt-worksheets` owns action plans. Exact version-1 wording is reviewed in openspec/changes/archive/2026-12-04-add-act-practices/templates.md under D-031; D-043 subsequently confirms the separate P2 library contents without changing these ACT definitions.

## Requirements

### Requirement: Bounded original ACT templates

The system SHALL offer the four reviewed, versioned ACT templates defined in templates.md, each with three to five optional steps. Every manual step SHALL work offline without an AI key. Undelivered or unreviewed content SHALL not be presented as available or clinically validated treatment.

#### Scenario: Four inspectable choices

- **WHEN** the person chooses an ACT exercise after its content review and delivery
- **THEN** Unhook from a thought, Notice this moment, Make room for a feeling and What matters, one small step are identified by their purpose and original English steps, independently of any AI request.

#### Scenario: No provider or connection

- **WHEN** the person starts a delivered manual ACT template offline with no provider key
- **THEN** its full questions, save/resume and exits remain usable without a model request or journal analysis.

### Requirement: Voluntary ACT framing

ACT exercises SHALL let the person notice thoughts and internal experiences without requiring them to dispute a thought, approve its factual accuracy, accept harm or feel better. Every step SHALL support Skip, Pause and Return to Journal. No timer, forced eyes-closed instruction, body scan, exposure assignment or obligatory intensity rating SHALL be imposed.

#### Scenario: Same uncomfortable thought afterwards

- **WHEN** a person completes a defusion reflection while the thought or feeling remains unchanged
- **THEN** completion records only the person's chosen worksheet status and makes no failure, improvement or truth claim about that experience.

#### Scenario: Attention practice is uncomfortable

- **WHEN** the person skips attention or willingness practice, uses a comfortable external anchor or leaves immediately
- **THEN** saved answers remain available, writing stays reachable and no penalty or compulsory practice begins.

#### Scenario: Internal experience and external harm

- **WHEN** the acceptance template is opened
- **THEN** its framing distinguishes noticing an internal experience from agreeing with a thought or accepting an unsafe situation, and preserves the option to stop and seek human support.

### Requirement: Authored values distinct from goals

The system SHALL keep values as personally chosen directions or qualities authored within an exercise or path. Values SHALL remain distinct from finite actions, goals and outcomes; neither AI nor completing an exercise SHALL assign a value, mark it achieved or create a goal event. No global values manager SHALL be required.

#### Scenario: Direction and finite action

- **WHEN** the person writes a value in their own language and chooses a related small action
- **THEN** both retain their authored wording, the value remains a direction and only a separately confirmed action can receive an explicit outcome.

#### Scenario: Value left unanswered

- **WHEN** the person skips the value question or accepts a journal-led ACT proposal without naming a value
- **THEN** the value remains missing rather than inferred from the journal, model interpretation or selected exercise.

### Requirement: Separate resumable guided answers

Guided ACT answers SHALL save as an independent versioned exercise, separate from journal prose, AI material and path notes. Saves SHALL acknowledge revisions; pending changes SHALL survive a failed save or navigation attempt. Missing answers SHALL remain unanswered, and user-authored text SHALL keep its original language.

#### Scenario: Pause and reopen

- **WHEN** a person saves a partial French answer and pauses an exercise
- **THEN** reopening offline resumes the same exercise, step and acknowledged answer without translating it, changing journal prose or creating a duplicate exercise.

#### Scenario: Save fails or reply is lost

- **WHEN** an answer cannot be acknowledged before navigation or quit
- **THEN** it remains pending for retry and supported leave/quit protection does not discard it or report an unacknowledged save as complete.

#### Scenario: Initial creation response is lost

- **WHEN** a manual reflection is committed but its creation response is lost and the person retries the same template, date and source
- **THEN** the same reflection identity, recording times and original history are acknowledged without creating another exercise; a separately confirmed choice after acknowledgement can start a distinct reflection.

#### Scenario: Unknown question or version

- **WHEN** an exercise references an unsupported template version or unknown answer field
- **THEN** the app reports the compatibility problem without reinterpreting it as a legacy thought record, silently dropping text or overwriting the record.

### Requirement: Preserved template identity

Every guided exercise SHALL retain its original template/version and stable answer-field meanings. Publishing revised wording SHALL not relabel an earlier answer or replace its saved template. The original seven-step CBT thought record SHALL retain its existing identity, answers and history.

#### Scenario: Updated template

- **WHEN** a later template version changes a question after an earlier exercise was saved
- **THEN** the earlier exercise still renders its original version and answers, while a newly started exercise can use the reviewed later version.

#### Scenario: Earlier thought record

- **WHEN** an existing thought record is opened after ACT delivery
- **THEN** its seven original stages, intensity values, saved prompts, corrections and timestamps are preserved rather than relabelled as ACT.

### Requirement: Independent guided-record lifecycle

Guided exercises SHALL retain timestamped correction history and use D-014's 30-day restorable trash. Trashed/excluded records SHALL leave active evidence. Permanent deletion SHALL remove the exercise's live-store answers/history without deleting journal sources, other attempts or independently owned action plans; backups retain their separate lifecycle.

#### Scenario: Correct and restore a reflection

- **WHEN** a person corrects an answer, trashes the exercise and restores it within 30 days
- **THEN** its identity, current answer, earlier correction and original recording times return without changing its journal source or linked plan.

#### Scenario: Permanent exercise deletion

- **WHEN** an exercise is permanently deleted or its 30-day trash period expires and is purged
- **THEN** its authored content/history leave the live store and its active derived links disappear without recreating it from the path or model response.

### Requirement: Authored material survives source revocation

Generated ACT interpretations and quotes SHALL obey cbt-journal-analysis source-freshness and generated-history scrubbing rules. Authored values, guided answers, targets and review notes SHALL remain separate and available when generated evidence is hidden or removed. Source revocation SHALL grant no authority to alter authored records.

#### Scenario: Source removed after an ACT attempt

- **WHEN** a source supporting saved ACT analysis is permanently deleted or the person clears retained generated material
- **THEN** affected generated private content disappears from current and historical derived material while separately authored values, answers and observations remain intact.

### Requirement: Protected guided-record recovery

Guided active records, trash, histories and valid typed associations SHALL participate in protected upgrade, encrypted backup, safety backup, validated restore and app-data erasure. Restoring SHALL require no provider and SHALL preserve legacy records without inventing ACT exercises or values.

#### Scenario: Guided-record-only journal

- **WHEN** restore would replace a journal containing only a guided exercise, its trash or an ACT practice path
- **THEN** those authored records trigger the existing safety-backup protection and a validated isolated restore recovers their original identities, versions, answers and histories.

#### Scenario: Older supported backup

- **WHEN** an earlier supported backup is upgraded or restored after the protected compatibility steps
- **THEN** earlier journal/CBT/reading records survive and no ACT answers, values, paths or outcomes are fabricated.

#### Scenario: Invalid guided association

- **WHEN** a backup contains an unsupported template, invalid field set or an attempt linked to more than one worksheet, plan or guided exercise
- **THEN** validation refuses replacement, reports the problem and keeps the existing acknowledged journal intact.
