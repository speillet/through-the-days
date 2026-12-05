# Renderer module structure

The renderer keeps transport composition, analysis lifecycle and presentation separate. The native journal remains authoritative; this structure adds no provider, persistence or clinical behavior.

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

- `api/contracts.ts` describes the structural journal interface shared by the native and memory adapters. It imports types only and knows nothing about React context or concrete transports.
- `api/errors.ts` validates and normalizes command errors without renderer or transport dependencies.
- `api/client.ts` owns React composition and journal-change notifications. Its compatibility exports let existing UI callers keep their imports. Transport and lifecycle implementations import contracts/errors directly rather than reaching through this composition module.
- `features/cbt/analysis/session.ts` owns selection revisions, consent preview/result lifetime, approach-specific repetition, source-check/request generations and independently authored target/exercise/date choices. Its injected interface includes only the eight journal-analysis operations; native and memory adapters both satisfy it. Request/creation intents require an active session and a current choice; discarded choices cannot create records even if a caller invokes Save. Public intents publish coherent snapshots; reading a snapshot returns the same object until state changes.
- `features/cbt/analysis/useJournalAnalysis.ts` adapts session subscription/lifecycle to React, maps window focus and journal-change events, and releases the creation guard before routing after successful creation or explicit discard. The initial journal date belongs to the mounted session: Today advancing at midnight does not recreate it. A changed entry context reloads sources inside that session while preserving authored choices.
- `features/cbt/JournalAnalysis.tsx` renders those snapshots and sends user intents. DOM references and focus stay here; it does not coordinate request generations, provider sends or multi-field state resets.

## Verification

The public API and CBT/ACT interface regressions keep their existing observable assertions, including exact consent, delayed source changes/replies, target caret/citations, manual fallback choices, offline attempts and guarded departure. Six Node-environment session cases exercise the same memory journal and deterministic provider without browser globals. Two additional public UI regressions preserve the pre-refactor lifetime across a new journal day or changed source context. Static transitive import guards prevent transport adapters from depending on React composition and keep contracts/errors/session independent of concrete transports, context and navigation.

This is a bounded improvement to renderer dependencies. Native command/state modules, other renderer views and the full composition-level JournalApi remain available for later targeted work. No new state framework, runtime dependency, schema, model, prompt or migration is introduced. Original physical Mac acceptance remains open.
