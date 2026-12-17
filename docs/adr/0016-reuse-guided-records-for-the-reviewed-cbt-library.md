# ADR 0016: Reuse guided records for the reviewed CBT library

Date: 17 December 2026. Status: accepted engineering decision following D-043's content review.

## Context

The legacy thought record has exactly seven answers. ACT introduced bounded immutable templates and independent guided records (ADR 0006). The extended CBT library needs different questions without rewriting either authority. `CbtExercise::is_act()` previously inferred ACT from the existence of a template ID; that inference is no longer valid when CBT also uses guided records.

## Decision

Register only the reviewed `cbt.coping-estimate.v1` and `cbt.positive-evidence.v1` definitions beside the unchanged ACT registry. Determine therapy approach independently of storage kind. Keep template/date/source identities immutable, existing authored histories, Trash, permissions, explicit plan creation and typed dated attempts. No new CRUD IPC or generic form engine is introduced.

The catalogue's Behavioural experiment opens the existing activation plan. Values-to-action references the exact `act.values-action.v1` definition and existing optional plan link. Previewing makes no record, and completing a reflection creates no plan, outcome, win or journal-completion change.

Schema 14 protects these new semantic IDs from older editable readers, following ADR 0005. Rebuild only the bounded exercise CHECK on practice-operation rows; preserve their identities and every existing payload. The verified encrypted pre-upgrade backup remains schema 13. Restore upgrades supported older images through the same steps; backup envelope version 1 and vocabulary version 2 stay unchanged.

Manual selection adds these two choices to flexible paths. It does not expand the seven-choice vocabulary evaluated for AI journal suggestions: the native shared validator and synthetic preview refuse these new kinds in model output. At most two evaluated suggestions remain possible, with the final exercise chosen by the person.

## Consequences and verification

Version-1 assets are checked against frozen reviewed fixtures; later content changes require a new reviewed ID/version. A frozen genuine schema-13 layout with synthetic authored rows proves exact preservation, protected backup and current-build restoration. The real schema-13 reader built from main e0d7a46 refuses schema 14 without changing database bytes or WAL content, and can restore the preserved old backup separately. Public Journal, typed preview, App, compiled browser and isolated native checks are recorded in [the library evidence](../cbt-exercise-library.md).

These are voluntary reflection tools, not clinically validated treatment or a required daily programme. Original physical native acceptance remains separate.
