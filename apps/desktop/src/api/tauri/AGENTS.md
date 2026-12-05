# Tauri command adapters

This directory maps renderer ports to native command names. It contains no journal, practice or backup business logic.

- Preserve exact command names, camelCase arguments, normalized command errors and adapter method parity.
- Keep each adapter limited to one renderer port.
- Never add React composition, domain validation or direct filesystem/network behavior here.
- `shared.ts` owns invocation normalization only; `desktop.ts` owns flush event subscription.
- Focused checks: `npm test -- --run src/api/tauri.test.ts src/guards/architecture.test.ts`.
- Native command implementations live in `apps/desktop/src-tauri/src`; load them only for an IPC contract change.
