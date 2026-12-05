# Journal contracts package

This workspace owns renderer-independent domain DTOs, command errors and port interfaces.

- Do not import React, Tauri, browser globals, renderer state or feature modules.
- Keep public names and wire shapes compatible with the existing native and memory adapters.
- Add each wire type or port to `src/index.ts`.
- Validate with `npx tsc -p packages/journal-contracts/tsconfig.json`.
- Changes to command shapes require the renderer/native parity tests.
