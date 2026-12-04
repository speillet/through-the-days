# Design

## Context

See proposal.md for the reproduced issues and the six capability deltas for observable contracts. Journal ownership and schema classification belong to Rust; React owns temporary analysis targets, exact previews and correction review. Provider transports and credentials remain native. Existing autosave distinguishes pending input from acknowledged persistence. These ownership boundaries and the existing model gates are confirmed constraints.

## Goals / Non-Goals

**Goals:** repair lifecycle transitions through existing boundaries, with delayed asynchronous responses and real temporary SQLite files in regression tests. Preserve authored state while denying stale evidence, and preserve native lock and credential ordering.

**Non-Goals:** no schema migration, new clinical template, provider/model/prompt change, automatic analysis, real journal access or paid provider evaluation. Existing native release acceptance remains separate.

## Decisions

1. **Analysis verification has a reason and generation.** A focus-only refresh suspends acceptance and sending but keeps unchanged content mounted. A journal-change refresh hides generated evidence immediately. Freshness results are serialized or generation-checked so older replies cannot reintroduce revoked material. Preserve an edited target independently of the generated result, together with its manual exercise and optional date; block approach changes until save/discard. Always hiding everything would preserve privacy but unnecessarily destroys focus and citation state; always leaving evidence visible would violate revocation.
2. **Background flush carries explicit intent.** Extend the flush boundary with a backward-compatible optional reason. Creation guards suppress leave-only explanations for background requests while retaining pending state. Real writing still flushes; explicit leave/close/quit/restore/erase use existing protections. Skipping all background flushes would weaken autosave; automatically saving creation forms would bypass confirmation.
3. **Retry rejoins credential adoption.** Reuse the normal pending-launch/finish-launch boundary after retry loads the owned plan. Do not start a duplicate Keychain read already in flight. Keep launch-to-secrets-to-backup-to-core lock order and perform credential waits outside the journal lock; retain stale-read generations for replacement/forget. Directly reading Keychain under the core lock would block writing and create lock inversion risk.
4. **Validate the full version inventory before opening.** Extend schema classification with required v5 practice and v7 guided/identity tables, reusing an inventory where appropriate. Opening and migration refuse unsupported structure before any journal write or backup publication. No repair or version bump is appropriate for a missing-table corruption case.
5. **Disclosures follow actual retention.** Settings/privacy explain each independently evaluated surface, exact selected inputs, temporary replies and explicitly retained prompts/analysis. Shared restore/erase inventory names all delivered records and histories/trash, both providers, and independent backups. Copy must match native protection and erasure behavior rather than expand it.
6. **Correction ownership ends with its view or data.** Track a pending renderer request independently of completed review metadata; cleanup cancels only pending work and suppresses late state updates, while completed reviews finish accepted counts once. Native restore/erase cancel both providers before replacement. Erasure increments a separate metadata epoch; publication checks and appends share the session lock with deletion, including accepted-count updates. This rejects pre-erasure publication without dropping ordinary cancellation or key-replacement records. Extract runtime-generic synchronous workflow boundaries only if needed to exercise actual commands with Tauri's test runtime; add no RPC solely for tests.

## Risks / Trade-offs

- A delayed focus check could race with source revocation → invalidate immediately on journal changes and reject older refresh generations; test delayed responses and preserved focus/citations.
- Pending creation drafts are intentionally not saved on blur → retain pending guards on every explicit destructive/leave path and verify no automatic record creation.
- Keychain may block or answer after a new secret → use existing pending launch machinery outside the core lock, with replacement/forget regressions.
- Structure checks can drift from recovery validation → use named version inventories and test every required missing table through public open/migrate boundaries with byte preservation.
- Cancellation cannot undo already transmitted content → stop unsent stages, abort pending transports and reject late results without asserting remote retraction.

## Migration Plan

No schema or data transformation. Ship normal app updates after unit, browser, Rust, native smoke and specification checks. Roll back by reverting the implementation commits; existing schema compatibility remains unchanged. Use synthetic temporary journals and in-memory credentials/providers throughout validation. Reconcile verified deltas into main specs and archive only this completed fix change; leave earlier manual acceptance tasks open.
