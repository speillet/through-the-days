# Tasks

## 1. Establish hotspot ownership and budgets

- [x] 1.1 Record the current line/import/context baselines for `memory.ts`, `practice-preview.ts`, `StartupGate.tsx`, `PathView.tsx` and native `ai/mod.rs`; verify the measurements are documented in `docs/domain-boundaries.md`.
- [x] 1.2 Add architecture guards for the proposed workflow boundaries and composition budgets; verify `npm test -- --run src/guards/architecture.test.ts` passes against the pre-extraction facade locations.
- [x] 1.3 Add local ownership guidance for memory, practice preview, startup/path and native AI workflows; verify each guide names its public facade, forbidden dependencies and focused test command.

## 2. Reduce browser memory adapter context

- [x] 2.1 Extract storage envelope/load/commit and damaged-state preservation from `memory.ts`; verify the full `src/api/memory.test.ts` suite still passes.
- [x] 2.2 Extract entry/preferences structural and semantic validation into a framework-free module; verify malformed entries, preferences, scores, documents and emotions retain exact command errors.
- [x] 2.3 Extract shared session/startup/date state while retaining the existing domain adapters and `createMemoryApi` facade; verify startup, backup and date regressions pass without exposing Web Storage to pure validation helpers.
- [x] 2.4 Reduce `memory.ts` to composition/fixture wiring within its 250-line budget; verify architecture tests and all preview tests pass, then update the measured context table.

## 3. Reduce Practice preview context

- [x] 3.1 Extract source selection, manifest validation and checked-analysis citation rules; verify `practice-retries`, guided-preview and journal-analysis source cases pass unchanged.
- [x] 3.2 Extract snapshot normalisation, validation, trash purge, retry-ledger migration and source scrubbing; verify recovery and stale-source tests pass with operation identities intact.
- [x] 3.3 Extract path/attempt creation and linking behind the compatibility facade; verify unchanged manual, AI-accepted, retry, trash and deleted-path creation behavior.
- [x] 3.4 Move focused Practice preview tests beside their workflow modules and keep `api/practice-preview/index.ts` within its 200-line budget; verify all Practice preview and CBT/ACT preview suites pass and update its local ownership guide.

## 4. Reduce startup and timeline view context

- [x] 4.1 Split startup opening, retry/failure recovery and protected upgrade into child workflow modules while keeping `StartupGate.tsx` as status routing; verify the 17-case startup suite, focus behavior and exact copy remain unchanged.
- [x] 4.2 Keep recovery/restore/erase ports narrow across the new startup modules; verify startup and backup architecture tests reject cross-domain facade imports.
- [x] 4.3 Extract Path range/pan/zoom calculations and data/query indexing; verify `ReadingNavigation` and `ReadingQueries` retain date limits, filter scope and late-reply behavior.
- [x] 4.4 Extract Path layer rendering and milestone interactions behind focused child modules; verify Reading/ACT privacy and milestone regressions plus browser source navigation pass.
- [x] 4.5 Reduce `StartupGate.tsx` and `PathView.tsx` to their 150/250-line composition budgets; verify TypeScript, focused unit tests and the compiled reading/startup browser journeys pass.

## 5. Reduce native AI application context

- [x] 5.1 Introduce a small AI state/coordination module preserving provider settings, generation, Keychain, `Requests`, request IDs and completed-operation state; verify connection, cancellation and erasure tests pass unchanged.
- [x] 5.2 Move connection/key/model/check workflows into an application module; verify Claude/OpenAI separation, tested model gates and failure wording regressions pass.
- [x] 5.3 Move corrections, one-answer CBT and journal-analysis workflows into separate application modules using the shared coordinator; verify cancellation, exact consent, invalid output, late-answer and metadata-only record tests pass.
- [x] 5.4 Reduce native `ai/mod.rs` to provider construction, exports and public DTO composition within its 250-line budget; verify strict Clippy, all AI native tests and isolated synthetic smoke scenarios pass.

## 6. Complete verification and reconciliation

- [x] 6.1 Run the shared `npm run verify:ui` route and report TypeScript, 21 hook, unit and compiled browser results; verify no interface timeout/retry or assertion is weakened.
- [x] 6.2 Run the full locked Rust workspace suite, strict Clippy, debug macOS build and isolated `smoke:native`; verify no live provider request or personal journal is used.
- [x] 6.3 Validate active and archived OpenSpec items and complete PR specification reconciliation with `skip_specs: true`; verify the final diff changes no behavior, schema, backup-format version, model, prompt or copy.
- [x] 6.4 Update `docs/domain-boundaries.md` and `docs/development-status.md` with actual before/after source context, adapter/API compatibility and verification evidence.

## Workflow follow-up

- Review the completed change against the no-behavior-change rationale before archiving.
- Archive `reduce-domain-context` only after all tracked tasks and integrated verification pass.
