# Renderer ports

These files are the framework-free renderer boundary for Journal, Reading, Practice, Preservation, AI Assistance and Desktop lifecycle.

- Ports contain types/contracts only: no React, Tauri invocation, browser globals or implementation state.
- Add a method to the narrowest port, not directly to the composed `JournalApi`, unless compatibility requires it.
- `JournalApi` is a temporary composition facade for adapters and existing callers.
- Keep command names and argument semantics owned by the concrete Tauri adapter.
- Focused checks: `npm test -- --run src/guards/architecture.test.ts src/api/tauri.test.ts`.
- Load domain feature files only when the task concerns their usage of a port.
