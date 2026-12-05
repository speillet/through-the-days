# Practice browser preview

`createPracticePreview` is the public compatibility facade. This directory mirrors CBT/ACT/practice behavior with synthetic records and no provider or filesystem.

- Separate source/manifests, snapshot lifecycle and attempt creation.
- Keep generated analysis separate from authored targets, notes, answers and outcomes.
- Do not import React, Tauri, Web Storage, native AI or journal-core runtime code.
- Preserve source revisions, operation IDs, retry ledgers, trash/history and typed attempt identity.
- Focused checks: `npm test -- --run src/api/practice-preview/adapter.test.ts src/api/guided-preview.test.ts src/api/cbt-preview.test.ts`.
