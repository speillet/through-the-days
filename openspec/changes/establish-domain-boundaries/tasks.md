# Tasks

## 1. Establish baseline and executable architecture rules

- [x] 1.1 Inventory renderer ports, Rust public methods and current transitive dependency edges; document the six bounded contexts and allowed dependency direction.
- [x] 1.2 Add guards that keep pure frontend domain modules independent of React, Tauri, feature UI and state, and keep the Rust domain kernels independent of SQLite.
- [x] 1.3 Run focused architecture/TypeScript checks and Rust tests, then record the baseline and no-behavior-change rationale.

## 2. Establish logical journal-core boundaries

- [x] 2.1 Repackage entry/emotion/preferences modules under Journal, reading/review modules under Reading, and CBT/ACT modules under Practice without changing root exports.
- [x] 2.2 Introduce narrow internal repository/service seams for cross-domain reads while retaining one SQLite connection and one transaction authority.
- [x] 2.3 Move domain tests with their modules and rerun all journal-core regressions and architecture guards.

## 3. Introduce renderer domain ports

- [x] 3.1 Compose the compatible `JournalApi` from Journal, Reading, Practice, Preservation, AI and Desktop Lifecycle ports.
- [x] 3.2 Split the Tauri implementation by domain behind the composed facade and keep renderer/native adapter parity tests complete.
- [x] 3.3 Split the memory implementation by domain behind the composed facade and keep synthetic preview parity complete.
- [x] 3.4 Migrate feature/state consumers to the narrowest available port and keep React composition out of transport contracts.

## 4. Split native adapters

- [x] 4.1 Split Tauri commands by Journal, Reading, Practice, Preservation, AI and Lifecycle while preserving command names/arguments and registration.
- [x] 4.2 Extract native services without duplicating lock ordering, data ownership or backup coordination.
- [x] 4.3 Move focused command tests by domain and rerun native integration and isolated smoke scenarios.

## 5. Extract independently useful workspaces

- [x] 5.1 Extract shared TypeScript contracts/ports after all adapters depend on the leaf contract modules.
- [x] 5.2 Extract pure Practice models only when no persistence or Tauri dependency remains.
- [x] 5.3 Evaluate and extract Preservation format and AI protocol crates independently, recording a measured context/build benefit for each.

## 6. Complete agent delegation and reconciliation

- [x] 6.1 Add local `AGENTS.md`, dependency constraints and focused commands for each stable Journal, Reading, Practice, Preservation and renderer-adapter domain.
- [x] 6.2 Verify that a scoped agent can run one-domain tests without loading unrelated modules, then document measured context size.
- [x] 6.3 Run integrated UI/Rust/native verification and complete PR specification reconciliation with `skip_specs: true`; archive only the delivered refactor scope.
