# Renderer module structure

The renderer keeps transport composition, analysis lifecycle and presentation separate. The native journal remains authoritative; this structure adds no provider, persistence or clinical behavior. The journal can now also be opened by the terminal program, but only through the shared `journal-host` ownership and path boundary.

The repository-wide bounded contexts and dependency direction are recorded in [domain boundaries](domain-boundaries.md). This document remains the detailed ownership map for journal-analysis.

```mermaid
flowchart TD
  Screen[JournalAnalysis: rendering and DOM focus] --> Hook[React adapter: subscription, browser events and creation guard]
  Hook --> Session[JournalAnalysisSession: analysis lifecycle and authored choices]
  Context[ApiProvider: React composition and journal-change notifications] --> Contracts[JournalApi contracts]
  Hook --> Port[Eight-operation analysis interface]
  Session --> Port
  Tauri[Tauri adapter] --> Contracts
  Memory[Synthetic memory adapter] --> Contracts
  Tauri --> Errors[Command-error normalization]
  Memory --> Errors
  Session --> Errors
```

## Ownership

- `packages/journal-contracts` owns the structural journal ports and command types shared by the native and memory adapters. The compatibility files under `api/` keep existing imports stable.
- `api/errors.ts` re-exports command-error normalization from the contract workspace without renderer or transport dependencies.
- `api/client.ts` owns React composition and journal-change notifications. Its compatibility exports let existing UI callers keep their imports. Transport and lifecycle implementations import contracts/errors directly rather than reaching through this composition module.
- `api/tauri/` composes native command adapters by Journal, Reading, Practice, Preservation, AI and desktop lifecycle operation families. `api/memory/` mirrors the same ports with synthetic storage, validation and session modules; neither adapter imports React composition.
- `features/cbt/analysis/session.ts` owns selection revisions, consent preview/result lifetime, approach-specific repetition, source-check/request generations and independently authored target/exercise/date choices. Its injected interface includes only the eight journal-analysis operations; native and memory adapters both satisfy it. Request/creation intents require an active session and a current choice; discarded choices cannot create records even if a caller invokes Save. Public intents publish coherent snapshots; reading a snapshot returns the same object until state changes.
- `features/cbt/analysis/useJournalAnalysis.ts` adapts session subscription/lifecycle to React, maps window focus and journal-change events, and releases the creation guard before routing after successful creation or explicit discard. The initial journal date belongs to the mounted session: Today advancing at midnight does not recreate it. A changed entry context reloads sources inside that session while preserving authored choices.
- `features/cbt/JournalAnalysis.tsx` renders those snapshots and sends user intents. DOM references and focus stay here; it does not coordinate request generations, provider sends or multi-field state resets.

## Verification

The public API and CBT/ACT interface regressions keep their existing observable assertions, including exact consent, delayed source changes/replies, target caret/citations, manual fallback choices, offline attempts and guarded departure. Six Node-environment session cases exercise the same memory journal and deterministic provider without browser globals. Two additional public UI regressions preserve the pre-refactor lifetime across a new journal day or changed source context. Static transitive import guards prevent transport adapters from depending on React composition and keep contracts/errors/session independent of concrete transports, context and navigation.

This is a bounded improvement to renderer dependencies. The composed `JournalApi` remains available as a compatibility facade while feature and state consumers use leaf ports. Native command/state modules and the other renderer workflows now follow the same domain grouping. No new state framework, runtime dependency, schema, model, prompt or migration is introduced. Original physical Mac acceptance remains open.
