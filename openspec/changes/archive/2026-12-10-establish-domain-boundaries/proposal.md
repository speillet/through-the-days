# Establish explicit domain boundaries

## Why

Through the Days already separates the journal authority, native shell and React renderer, but the internal modules have grown beyond their original ownership:

- `journal-core` has one large public `Journal` surface whose methods are distributed over flat modules.
- The renderer exposes one composed `JournalApi` and keeps a large memory adapter.
- Tauri commands, native state and AI coordination combine several bounded contexts.
- Each new agent task currently needs broad repository context to distinguish domain, application and transport responsibilities.

## What Changes

- Define executable dependency boundaries for Journal, Reading, Practice, Preservation, AI Assistance and Desktop Platform.
- Reorganize existing code behind compatible facades before extracting any workspace.
- Split renderer ports and native/memory adapters by bounded context while preserving every command and observable behavior.
- Extract only demonstrably autonomous TypeScript packages or Rust crates.
- Add subsystem-local instructions, dependency maps and focused verification commands for agent delegation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is an internal architecture refactor with `skip_specs: true`; current journal, reading, CBT/ACT, AI, backup and persistence contracts remain authoritative and unchanged.

## Impact

This maintenance change follows delivered journal, reading, CBT and ACT software. It does not choose or change product behavior and has no unresolved product decision. Confirmed decisions, stored aggregates, schema versions, backup format, approved copy, consent and provider policies remain unchanged.

The migration is behavior-preserving and reversible. It is intentionally hybrid: logical ownership is established first, then only stable boundaries with measured benefits become separate workspaces. `Journal` remains the transaction and SQLite authority; domains are not split into services and do not gain independent databases.

No personal journal, Keychain or paid provider is needed. All verification uses synthetic fixtures and isolated temporary journals. Physical native acceptance for original milestones remains open.
