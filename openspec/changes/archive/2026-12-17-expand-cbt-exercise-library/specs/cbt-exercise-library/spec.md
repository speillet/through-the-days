# cbt-exercise-library

## Purpose

Offer additional bounded offline reflection templates after the original manual workflows, without blocking independent delivery of the core CBT companion.

Sources: appendix INT-09 (§11); README_THROUGH_THE_DAYS.md §§13, 18.8. Existing cbt-worksheets owns original sessions and experiments.

Canonical ACT content is delivered separately in [ACT practices](../../../../../../docs/act-practices.md): D-031 approves immutable `act.values-action.v1`. D-043 approves the exact additional version-1 contents in templates.md, resolving O-012. Content approval alone does not establish delivery.

## ADDED Requirements

### Requirement: Progressive offline exercise library

The system SHALL keep the existing manual exercises and progressively add Behavioural Experiment, Coping Estimate, Positive Evidence Journal, and Values-to-Action Reflection as bounded, inspectable offline templates.

#### Scenario: Later templates not shipped

- **WHEN** the extended library is not yet delivered
- **THEN** the original three manual exercises remain usable and later templates are not presented as working.

#### Scenario: AI-free library

- **WHEN** the person selects a delivered template with AI disabled
- **THEN** its steps can be completed manually without forced positivity, prescriptive unsafe tasks, or a claim of clinical benefit.

#### Scenario: Suggested exercise choice

- **WHEN** optional assistance suggests exercises
- **THEN** it offers at most two options with a short rationale and leaves the choice to the person.

#### Scenario: One Values-to-Action definition

- **WHEN** this catalogue offers Values-to-Action
- **THEN** it opens the same delivered immutable `act.values-action.v1` definition and uses the existing action-plan authority, without a second template, duplicate plan/outcome record or separate review of the approved content.

### Requirement: Bounded versioned CBT reflections

The system SHALL save Coping estimate and Positive evidence journal as independent, immutable-template guided records while preserving the original seven-answer thought record and existing ACT definitions.

#### Scenario: Optional authored reflection

- **WHEN** a person previews and then starts either reviewed CBT reflection
- **THEN** preview alone creates nothing, every answer can remain empty, and pause/completion preserves the selected date, version and authored answers without creating a journal entry, win, action plan or improvement score.

#### Scenario: Flexible dated follow-up

- **WHEN** a person chooses either reflection for a new or later practice-path attempt
- **THEN** each attempt owns a separate dated guided record, retains the path's source/provenance rules, and a retried identical operation returns the same record without replacing its answers.

#### Scenario: Existing behavioural experiment authority

- **WHEN** a person starts Behavioural experiment from the catalogue
- **THEN** the existing activation plan owns the prediction, chosen step and later observation/outcome, without creating another experiment aggregate or duplicating a retried plan creation.

#### Scenario: New manual choices do not expand model suggestions

- **WHEN** optional journal analysis returns an exercise suggestion
- **THEN** the existing evaluated seven-choice vocabulary and at-most-two limit apply; the new manual reflection kinds are refused as model output while the person can deliberately choose them for an appropriate CBT path.

#### Scenario: Earlier meanings and protected upgrade

- **WHEN** a supported older journal is upgraded to save the new template and exercise IDs
- **THEN** schema 14 requires a verified encrypted pre-upgrade backup, preserves all existing payloads and operation identities, and readers limited to schema 13 refuse the newer live journal before data writes.

#### Scenario: Recovery and unknown versions

- **WHEN** a valid backup containing these reflections is restored or an unknown template/version is encountered
- **THEN** valid authored answers, histories, Trash and typed attempts recover through their existing authorities; an unknown meaning is refused without replacing acknowledged data or silently rewriting an earlier version.

#### Scenario: Source permissions and original context

- **WHEN** a saved reflection appears in a reading view or its journal source becomes excluded, trashed or permanently deleted
- **THEN** authorised excerpts use the actual CBT template label and return to that saved reflection; derived evidence obeys transitive source permissions while independently authored answers remain separate from generated interpretations.
