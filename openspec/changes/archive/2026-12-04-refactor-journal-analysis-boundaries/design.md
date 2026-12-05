# Design

## Context

See proposal.md for the two observed couplings. Current main analysis contracts, including the verified focus/revocation and edited-choice fixes, are authoritative. journal-core remains the persistence authority and native code owns provider credentials, evaluation gates, source validation and acceptance transactions.

## Goals / Non-Goals

**Goals:** let transport adapters compile without a React-context dependency and let analysis lifecycle run without React, DOM events or navigation. Keep rendering and existing public regressions stable. Make dependency direction executable through tests.

**Non-Goals:** no general state library, transport rewrite, Rust changes, new product flow, schema migration or new main-spec behavior. Other large modules are outside this bounded refactor.

## Decisions

1. Move the full structural JournalApi contract to `api/contracts.ts` and error normalization to `api/errors.ts`. Native/memory adapters import these directly. Keep `api/client.ts` as the React composition entry with compatibility re-exports, so UI callers do not need unrelated edits. A wholesale interface rename or type move into every domain would broaden scope without improving this seam.
2. Add `features/cbt/analysis/session.ts`. Its injected interface is a Pick of the eight existing analysis operations, satisfied by native and memory adapters. It owns immutable observable snapshots, request/source generations, selected revisions, temporary result/provenance, independent authored choices, repeat tracking and creation operation identities. It exposes user intents rather than React setters; snapshot publication changes related state together. Request/creation intents validate their own active/current-choice preconditions, so correctness does not rely on button visibility. Keep the native acceptance transaction unchanged.
3. A React hook subscribes to the session, starts/disposes it, maps browser focus/journal-change events to refresh reasons, and coordinates successful save/discard with the existing creation guard. Session identity follows the API and mounted initial date, not the live Today clock; changed entry context reloads that session without discarding authored choices. The view owns rendering and DOM focus only. A single hook containing both request coordination and browser effects would move the coupling without removing it; a new application-wide event bus/state framework would expand the interface unnecessarily.
4. Preserve focus by retaining the current rendered target structure and citation conditions. Preserve immediate revocation and reject older refresh/send/save replies after disposal. Keep save/explicit-discard identities and approach-specific repetition behavior. Source revalidation remains read-only and no provider send becomes implicit.
5. Keep existing API/UI regressions at their public interfaces. Add a small Node-environment session suite using synthetic memory/provider adapters, plus import guards for framework-free contracts/errors/session and transport adapters. These verify the new separations rather than testing private helpers or replacing observable assertions with mocks of internal state.

## Risks / Trade-offs

- Moving lifecycle code can change async ordering → carry over cancellation/generation rules and exercise the existing delayed-source/reply and focus regressions unchanged.
- Successful creation must release navigation protection before routing → keep that ordering in the React adapter and cover existing creation/quit cases.
- External-store snapshots must stay referentially stable until publication → cache each snapshot and publish related state atomically; use React's existing useSyncExternalStore pattern.
- Compatibility exports can conceal regressions in dependency direction → adapters/session import leaf modules directly and an import guard rejects context/framework dependencies.

## Migration Plan

No data transformation or public command change. Land contract separation and analysis-session extraction in distinct commits, then integrated verification/documentation. Rollback reverts those commits without changing stored journals. This internal change needs no spec synchronization; archive only after its tasks and acceptance regressions pass. Original milestone/physical acceptance stays open. No blocking product decision is unresolved.
