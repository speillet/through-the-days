# Decouple Practice domain models

## Why

After the reviewed offline library (PR #200), Practice still mixes aggregate invariants with SQLite orchestration. `paths.rs` also asks the action-plan aggregate to interpret a path's own review schedule. This couples two independent authored records through an implementation detail.

The user requests continued implementation or a DDD refactor. The remaining source-backed milestone needs its independent live model evaluation, and conversation import/private portability require unresolved O-008/O-011 decisions. This is a bounded engineering continuation of the earlier domain extraction, not a new product milestone.

## What Changes

- Place action-plan and practice-path definitions, validation and acknowledged-update policies in Practice-local domain-model modules.
- Give both aggregates the same independent scheduling policy, preserving recorded instants when local time and zone are unchanged.
- Keep source resolution, optimistic concurrency, SQLite transactions, operation identities, histories, links and recovery in their existing application/persistence authorities.
- Preserve existing public types, constructors, serialization, command errors and `Journal` methods through the established exports.
- Enforce domain-model dependency direction and verify the refactor through existing public Journal and integrated interface/native journeys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. `skip_specs: true`: this refactor changes no product behavior. The delivered CBT worksheet/path, ACT, offline library and protected-recovery requirements remain authoritative.

## Impact

Dependencies: delivered Practice records, protected schema 14, the existing shared `Journal` authority and the domain-context extraction. Confirmed D-023–D-025, D-031 and D-043 retain their meaning. No product decision needs reopening.

Non-goals: a new crate/repository framework, an independent database, generic worksheet engine, new scheduling semantics, altered content, model activation, import/export or closure of physical native acceptance. No schema, payload, prompt, provider, IPC or TypeScript contract changes are proposed.

The exact internal layout is an engineering choice, to be checked with source-dependency guards and observable public behavior. Tests use fictional temporary journals; no personal records or paid model requests are required.
