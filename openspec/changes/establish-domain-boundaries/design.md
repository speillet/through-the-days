# Design

## Context

The repository has three useful existing layers: `crates/journal-core`, the Tauri shell, and the React renderer. Existing feature folders and the recent journal-analysis session extraction already provide narrow seams. The refactor should extend that pattern rather than introduce a framework or a new state store.

## Goals / Non-Goals

**Goals:** make domain ownership and dependency direction executable; retain compatible public facades; let one agent work from one bounded context; reduce adapter and test monoliths; extract physical workspaces only after autonomy is demonstrated.

**Non-goals:** product behavior changes, schema/data migration, backup-format changes, microservices, separate databases, broad TypeScript path aliases, wholesale rename of user-facing domain terms, or extraction of SQLite-dependent `Journal` internals before their transaction boundary is stable.

## Confirmed Constraints

- Journal entries remain one validated aggregate persisted atomically.
- journal-core remains the authority for journal, reading, practice and preservation.
- The native shell owns Keychain, files, IPC, provider transport and application lifecycle.
- Exact AI consent, source selection, model gates and self-correcting support policy stay unchanged.
- Development and verification use disposable synthetic data.
- All existing public Tauri commands and renderer operations remain compatible.

## Proposed Boundaries

1. **Journal** owns entry identity, date/slot, emotion vocabulary, check-in, writing and entry trash.
2. **Reading & Reviews** owns search, reports, weekly reviews and milestones while reading Journal models through explicit ports.
3. **Practice** owns CBT worksheets, ACT exercises, action plans, evidence, journal source selections and flexible paths.
4. **Preservation** owns backup plans, encrypted publication, registry validation, recovery and migration coordination.
5. **AI Assistance** owns provider protocols, consent-bounded requests, normalized outputs and evaluations.
6. **Desktop Platform** owns Tauri composition, windows, Keychain, paths, diagnostics and flush-before-exit.

Journal, Reading and Practice are domain boundaries. Preservation and AI Assistance expose technical ports. Desktop Platform is the composition layer and must not become a second domain authority.

## Decisions

1. Establish logical Rust boundaries first under `journal-core` while retaining `Journal`. Persistence and transaction policy remain shared. Public exports continue to re-export the same names.
2. Compose the renderer's existing `JournalApi` from narrow ports: journal, reading, practice, preservation, AI and desktop lifecycle. Keep the composed type as a compatibility facade.
3. Split memory and Tauri adapters only after their port contracts are stable. A shared synthetic state object may coordinate fixtures, but each domain adapter owns its methods and errors.
4. Split native commands and services by operation family. Lock ordering, data ownership and backup snapshot coordination remain centralized in native state.
5. Physical extraction requires a small stable API, no imports into another domain's internals, focused tests, and a measured context/build benefit. Likely order: TypeScript contracts, pure practice models, preservation format, AI protocol.
6. Architecture tests inspect local source dependencies and reject framework/transport imports in pure domains. Public behavior tests remain unchanged and own regression confidence.
7. Each stable domain gets a local `AGENTS.md` describing authority, public surface, forbidden dependencies, targeted tests and excluded files.

## Migration Plan

1. Add dependency guards and an architecture inventory while code remains in place.
2. Repackage journal-core modules and preserve all root exports.
3. Introduce renderer ports and move adapter methods without changing implementations.
4. Split Tauri command modules and native services while retaining command registration.
5. Extract one workspace at a time and verify consumers before the next extraction.
6. Add agent context packs and measure focused context size.

Each slice is independently mergeable. Rollback is source-level only and cannot require journal, schema or backup-format migration.

## Risks / Trade-offs

- A façade can hide new cyclic dependencies → architecture tests enforce transitive dependency direction.
- Moving SQLite modules can accidentally alter transaction scope → retain the `Journal` connection and public integration tests.
- Port proliferation can create ceremony → use ports only at actual domain/adapter seams; UI hooks may use narrow `Pick` types.
- Physical packages can increase build/package complexity → extract only after a measurable autonomy check.
- Large test movement can obscure regressions → move tests after production modules and keep public black-box cases stable.

## Verification

Run targeted TypeScript guards and domain suites, `cargo test -p journal-core --locked`, then the workspace Rust/UI checks for integrated slices. Validate OpenSpec structure. Any final PR explicitly records `skip_specs: true`, unchanged contracts and actual commands/results.
