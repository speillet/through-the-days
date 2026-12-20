# Design

## Context

See `proposal.md` for motivation. The prior domain-boundary change established package, crate, command and port boundaries, but the remaining hotspots still own several workflows inside one file. This design narrows those workflows without changing the authorities already selected:

- `journal-core` remains the real persistence and recovery authority.
- The browser memory adapter remains a behavioral simulation, not a second production store.
- React remains the presentation/composition layer.
- `Ai` remains the single provider connection, Keychain, cancellation and request-generation authority for a provider.
- Native and memory implementations continue to satisfy the same `JournalApi` compatibility facade.

## Goals / Non-Goals

**Goals:**

- Give each refactored file one stable workflow or composition responsibility.
- Make a scoped agent able to load one hotspot's local modules and focused tests.
- Preserve black-box behavior, wire contracts, copy, asynchronous cancellation and transaction/revision semantics.
- Add executable ownership and context-size guards where a regression would recreate the monolith.

**Non-Goals:**

- No product feature, schema, backup-format, model, prompt, consent, command or data migration change.
- No generic state-management framework, dependency-injection container, event bus or plugin runtime.
- No extraction of SQLite-dependent Journal internals.
- No second AI request coordinator or independent provider state.
- No broad rewrite of already-focused feature components outside the named hotspots.

## Decisions

### 1. Split by workflow, not by arbitrary line range

Each extraction must own one observable lifecycle. The proposed units are:

#### Browser memory

- `storage.ts`: Web Storage/default memory storage selection, envelope load/commit and damaged-part preservation.
- `entry-validation.ts`: structural and semantic entry/preferences validation.
- `session.ts`: ready state, startup status, time zone/date helpers and shared mutable session state.
- Existing `memory/journal.ts`, `reading.ts`, `preservation.ts`, `ai.ts` and `desktop.ts` remain operation owners.
- `memory.ts` becomes the compatibility/composition facade and fixture wiring.

Alternative: move more methods out immediately into one file per API operation. Rejected because it would create many tiny files while leaving shared session semantics opaque.

#### Practice preview

- `practice-preview/sources.ts`: source selection, manifest construction, source validation and generated-output citation checks.
- `practice-preview/snapshot.ts`: normalisation, validation, purge, source scrubbing and retry-ledger migration.
- `practice-preview/attempts.ts`: path/attempt creation, linking and operation identity.
- `practice-preview/index.ts`: composed `CbtPracticeApi` compatibility facade.

Alternative: depend on `journal-core` from the browser preview. Rejected because the preview is a browser/Node fixture authority and must remain offline and independent of a Rust runtime.

#### Startup screen

- Keep `StartupGate.tsx` as state-to-screen routing only.
- Move opening/retry states, recovery, and protected-upgrade workflows into child modules below `features/startup/`.
- Keep passphrase validation and dialogs in existing backup modules.
- Move workflow transitions into hooks only where they coordinate asynchronous commands; static rendering stays in components.

Alternative: create a single `useStartupRecovery` hook containing every state. Rejected because it would recreate the 450-line module in one function and increase cross-screen context.

#### The Path So Far

- `path/range.ts`: preset/custom range, zoom, pan and date-limit calculations.
- `path/data.ts`: query composition and per-date indexing.
- `path/layers.tsx`: layer/source cards and result rendering.
- `path/MilestoneDialog.tsx`: existing milestone edit/delete interaction.
- `PathView.tsx`: orchestration, navigation and layout only.

Alternative: leave `PathView.tsx` as a view and introduce only helper functions. Rejected because query lifecycle, date navigation and rendering are independently testable workflows and still need separate context.

#### Native AI

- Keep the public `Ai` composition and fields in a small `state.rs`.
- Split `impl Ai` workflows into application modules:
  - `application/connection.rs`: settings/key/model lifecycle.
  - `application/corrections.rs`: one-field correction lifecycle.
  - `application/cbt.rs`: one-answer CBT request lifecycle.
  - `application/journal_analysis.rs`: prepare/send/accept coordination.
  - `application/coordination.rs`: shared current-request, cancellation and metadata-record helpers.
- Existing provider parsers, evaluation matrices, HTTP transport, request boundary and request records remain adapters below this application layer.

Alternative: split into multiple `Ai` objects per surface. Rejected because the confirmed provider/session contract requires one key, generation, cancellation sequence and model policy per provider.

### 2. Preserve compatibility facades first

Current public entry points remain:

- `createMemoryApi`
- `createPracticePreview`
- `StartupGate`
- `PathView`
- `Ai` and all Tauri command names

Tests continue through these public boundaries. Internal modules are not re-exported broadly unless a test or adapter needs them. Old files become thin facades during the migration and may only be removed after all callers and source-reading guards use the new leaves.

### 3. Use shared rules rather than duplicating native behavior in helpers

Memory extraction must move the existing rule code, not copy it. The preview remains intentionally synthetic, but validation modules own one implementation of entry, preference, practice-source and retry-ledger rules. Domain TypeScript modules may import contract types only; they must not gain React, Tauri or Web Storage dependencies.

### 4. Preserve async and lock boundaries

- Startup child workflows must retain the existing status/retry/restore ownership and pending-input order.
- Reading range queries must preserve generation checks and late-reply revocation.
- Practice preview operations must preserve operation identities, history and source scrubbing.
- Native AI extraction must keep `Requests`, provider generation, Keychain/HTTP waits and request records in the same coordinator.
- No extracted AI or preview module takes a new lock or opens a journal/Keychain/HTTP connection.

### 5. Enforce context and ownership

Architecture tests will:

- reject React/Tauri/Web Storage imports in pure preview helpers;
- reject native AI workflow modules importing command/state-lock internals;
- verify that production features do not import large façade internals;
- measure transitive source context for named hotspots;
- apply budgets to composition files while allowing domain-model modules to remain above the UI budget when their invariants require it.

Initial composition targets are:

| Facade/composition file | Target responsibility | Budget |
|---|---|---:|
| `api/memory.ts` | storage/session/adapter composition | <= 250 lines |
| `api/practice-preview/index.ts` | Practice adapter composition | <= 200 lines |
| `features/startup/StartupGate.tsx` | status routing and layout | <= 150 lines |
| `features/reading/PathView.tsx` | reading/workflow/layout orchestration | <= 250 lines |
| native `ai/mod.rs` | provider construction/exports | <= 250 lines |

Budgets are architecture signals. A justified exception must move coherent logic, not disable the guard.

## Risks / Trade-offs

- Memory helpers drift from native behavior → keep the existing public memory regressions and add source-specific synthetic cases at each extracted boundary.
- Startup extraction changes recovery focus or error order → retain exact public startup tests and accessibility/browser journeys.
- Path extraction breaks stale-reply revocation → preserve query-generation tests and delayed-source coverage.
- AI workflow movement changes cancellation or metadata order → retain native request, erasure and late-answer regressions; move code before changing it.
- Small modules increase navigation overhead → group files by workflow and provide local `AGENTS.md`/README-level ownership, not a flat helper directory.
- Line budgets can encourage cosmetic splitting → guards also enforce ownership/import direction and public regression coverage.

## Migration Plan

1. Establish a measured context baseline for the five hotspots and add ownership/import guards.
2. Extract browser memory storage, validation and session modules while retaining `createMemoryApi`.
3. Extract Practice preview sources/snapshots/attempts and retain `createPracticePreview`.
4. Extract startup recovery and timeline range/data/render modules while retaining existing screens.
5. Extract native AI application workflows behind the unchanged `Ai` object and Tauri commands.
6. Move focused tests with their modules, preserve cross-domain public regressions and run integrated verification.
7. Record actual before/after context and update development status.

Rollback is source-level: revert module moves without changing stored journals, wire formats or schemas. There is no data transformation, backup-format migration or command rollback.

## Open Questions

None. Exact internal module names may be adjusted during implementation only when the responsible workflow and its task/test boundary remain unchanged.
