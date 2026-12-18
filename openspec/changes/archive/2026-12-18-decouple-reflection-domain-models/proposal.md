# Decouple reflection domain models

## Why

After PR #201 isolated plan/path models, thought records and guided reflections still define their state and update rules alongside SQLite. The reviewed guided catalogue also lives in the persistence module, and guided records obtain their status through the legacy CBT implementation.

This continues the user-authorised DDD maintenance. The remaining live-model evaluation and import/portability decisions stay with their existing changes; this refactor introduces no product milestone or new therapy content.

## What Changes

- Give fixed seven-answer thought records and versioned guided reflections separate storage-free domain models and update policies.
- Place their unchanged shared status vocabulary and reviewed immutable catalogue in independent Practice model modules.
- Keep the public types/functions/constructors through compatibility exports, preserving serde declarations and all reviewed assets.
- Retain source lookup, optimistic admission, opaque guided identity/deletion ledgers, transactions, histories, action-plan creation and recovery in Journal's existing application/persistence authority.
- Enforce the dependency separation and verify exact retry, completion, retained-prompt and source-error behavior through public Journal tests.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. `skip_specs: true`: existing CBT, ACT, offline library and recovery behavior remains authoritative.

## Impact

Dependencies: delivered schema-14 Practice records, D-031/D-043's immutable contents and the model separation delivered by PR #201. No unresolved product decision blocks this source-only work.

Non-goals: a generic exercise engine, changed question/answer structures, a second store, migration, new IPC/TypeScript contract, changed model/prompt/evaluation gate or closure of physical native acceptance. The original worksheet remains seven fixed answers; guided records retain their immutable template IDs and keyed optional answers.

The module layout is an engineering choice to be verified, not new product behavior. Validation uses fictional temporary journals and no paid request or personal records.
