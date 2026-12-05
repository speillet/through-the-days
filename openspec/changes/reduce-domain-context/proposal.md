# Reduce domain context hotspots

## Why

The previous architecture change established explicit domain boundaries and extracted independently reusable contracts, but several implementation files still combine multiple workflows inside one already-bounded context. `memory.ts`, `practice-preview.ts`, `StartupGate.tsx`, `PathView.tsx` and `ai/mod.rs` still require an agent to load unrelated cases before making a small, local change.

## What Changes

- Reduce the browser-preview memory authority to storage/session composition and move validation, startup, preservation and entry workflows behind domain-local modules.
- Split Practice preview logic into source analysis, snapshot lifecycle, attempt creation and API composition while retaining synthetic in-memory parity with `journal-core`.
- Split startup recovery and long-range reading screens into focused view-model/workflow modules without changing copy, accessibility, navigation or leave guards.
- Split the native AI module into connection/session, correction, CBT and journal-analysis application services while retaining one request/cancellation state per provider and the existing Keychain/transport boundaries.
- Add hotspot budgets and ownership tests so later changes cannot collapse the separated workflows back into one file.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is an internal refactor with `skip_specs: true`. Existing desktop-shell, local-persistence, practice-path, AI-provider and personal-timeline requirements remain unchanged.

## Impact

This is maintenance after the completed `establish-domain-boundaries` change. It depends on the existing narrow renderer ports, domain-grouped `journal-core`, split Tauri commands, local `AGENTS.md` files and extracted `contracts`, `practice-models`, `backup-format` and `ai-protocol` workspaces.

Affected areas are the browser memory adapter, renderer Practice/startup/timeline workflows, native AI application state and their focused tests/architecture guards. No new runtime dependency, package, schema migration, command, model, prompt, copy, consent rule or product decision is proposed.

Confirmed requirements in the README, product decisions D-002–D-021 and D-023–D-031 remain authoritative. No unresolved product decision blocks this work. All validation will use synthetic records; no personal journal, Keychain or paid provider request is needed.

The implementation is an engineering proposal: extracted modules preserve existing compatibility facades and public behavior. No module is split merely to lower a file's displayed line count; a split must correspond to a stable workflow, test surface or agent handoff boundary.
