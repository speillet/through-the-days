# Expand the offline CBT exercise library

## Why

The appendix proposes additional optional exercises after the original manual CBT workflows are usable. Keeping this P2 work in a separate change lets phase 3 be verified and archived independently.

## What Changes

- Deliver a P2 catalogue of bounded, inspectable offline templates for Behavioural Experiment, Coping Estimate, Positive Evidence Journal, and Values-to-Action Reflection.
- Reuse existing sessions, approved action plans/experiments, and shared AI controls rather than introducing another plan store.
- Reference the one delivered immutable `act.values-action.v1` definition in [ACT practices](../../../../docs/act-practices.md) for Values-to-Action; this catalogue does not own a duplicate template, content-review gate or ACT plan store.
- Keep the original three manual exercises usable while the extension is unavailable; optional suggestions never choose for the person.

## Capabilities

### New Capabilities

- cbt-exercise-library: Progressive delivery and manual use of the additional offline exercise templates.

### Modified Capabilities

None. Existing cbt-worksheets owns the original manual flows and experiments; llm-assistance owns optional provider behavior.

## Impact

Milestone: P2 follow-up alongside phase 4.1; outside phase 3's completion scope and the first journal MVP.

Dependencies: the original manual cbt-worksheets and action-plan/experiment behavior, plus the delivered bounded guided-record authority for templates with different fields. Values-to-Action reuses the approved ACT definition in `crates/journal-core/assets/act-templates.json`. No model installation or remote credential is required for manual template use.

Sources: appendix INT-09 (§11); README_THROUGH_THE_DAYS.md §§13, 18.8. The reviewed software is delivered and verified in this independent change; it is not clinically validated treatment.

Out of scope: diagnoses, clinical effectiveness claims, mandatory reframing, arbitrary model actions, new counter logic, and duplication of the existing experiment store.

Decision gate resolved by D-043 on 17 December 2026: keep the exact version-1 contents in templates.md, including the remaining P2 wording, bounded steps and experiment presentation (O-012). D-031 already confirms the canonical ACT values/action content; catalogue integration does not duplicate or reopen that approval. ACT delivery alone does not deliver this P2 catalogue.
