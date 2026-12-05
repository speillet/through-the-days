# Browser memory authority

`createMemoryApi` in `api/memory.ts` is the public facade. This directory simulates native journal behavior with synthetic Web Storage only.

- Keep storage/session composition separate from entry validation and domain operation adapters.
- Pure validation and rule modules must not import React, Tauri, browser globals or Web Storage.
- Do not add provider networking, personal fixtures or a second production persistence authority.
- Preserve exact command errors, optimistic revisions, source scrubbing, retention and retry identities.
- Focused check: `npm test -- --run src/api/memory.test.ts src/api/practice-retries.test.ts`.
