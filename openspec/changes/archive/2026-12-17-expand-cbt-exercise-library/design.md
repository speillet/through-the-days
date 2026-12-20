# Design for the extended offline exercise library

## Context

The original manual worksheets and experiments are phase 3. This is an independent P2 catalogue extension, scheduled alongside phase 4.1. It must not become a hidden prerequisite for archiving the earlier change.

## Goals / Non-Goals

Add bounded, inspectable English templates without changing journal completion, requiring an LLM, or creating another experiment/action-plan authority. Preserve the original exercises and their saved answers.

## Decisions

Reuse the established acknowledged-exercise and approved action-plan authorities. The current thought record keeps seven answers in its cbt_sessions aggregate; any new template needing different fields uses a reviewed versioned guided-record boundary. Keep earlier answers linked to the version they used rather than silently rewriting them after content edits. Behavioural Experiment invokes the existing manual plan flow.

The current implemented thought record is a fixed seven-answer aggregate, so this earlier reuse sketch is not evidence that arbitrary templates already plug into it. [ACT delivery](../../../../docs/act-practices.md) adds bounded versioned guided records alongside those legacy sessions, with a standalone reflection as a first-class typed source. Values-to-Action references the immutable `act.values-action.v1` definition in `crates/journal-core/assets/act-templates.json` and the existing action-plan authority. D-031 already confirms that exact content; expose the same definition here without a second version, approval gate or plan store. This independent catalogue now delivers the other reviewed CBT templates through that same bounded authority.

Review the remaining P2 wording/steps under O-012 before shipping each new template; canonical ACT values/action content remains approved under D-031. No diagnostic or clinical-effectiveness claim is implied. Optional AI suggestions reuse llm-assistance's shared boundary and at-most-two choice rule; delivered manual templates work without any model.

D-043 now confirms the exact [version-1 contents](templates.md). Register `cbt.coping-estimate.v1` and `cbt.positive-evidence.v1` beside the unchanged ACT definitions. Distinguish an exercise's therapy approach from its use of a guided record: CBT guided records are not ACT. New manual choices do not expand the evaluated AI suggestion vocabulary.

Schema 14 is the minimum-reader barrier for these new meanings and expands the bounded `cbt_practice_operations.exercise` CHECK. Freeze schema 13 from main e0d7a46; require a verified encrypted pre-upgrade backup and preserve all existing payloads/operation identities through the table rebuild. Recovery upgrades older supported images through the same steps. Exercise IDs, dates and source identities remain immutable; histories and Trash reuse the existing authority. No new CRUD IPC or parallel storage is needed.

## Risks / Trade-offs

A broad library can overwhelm choice: offer deliberate selection and at most two optional suggestions. Avoid forced reframing and prescriptive unsafe tasks. Undelivered templates must remain clearly unavailable while original manual workflows stay usable.

## Migration Plan

Add new reviewed versioned definitions through the delivered bounded guided-record authority when their fields differ from the original thought record. Preserve earlier answers/version references and test a template update on synthetic saved records; do not mutate the existing `act.values-action.v1` definition. Recheck minimum-reader compatibility before saving a new format/version. Share deletion and source-visibility rules with existing exercise records.

## Verification

Exercise every delivered template offline; verify no model call, journal mutation, duplicated plan, forced completion, or loss of an earlier session after template updates. Document content review and bounded steps with the slice's tests.
