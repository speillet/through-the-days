# Reading domain

This directory owns search, reading projections, weekly reviews, authored weekly notes and milestones.

- Treat Journal entries as read-only source records.
- Keep missing observations explicit and never turn them into zero values.
- Do not import Practice, provider or Tauri implementation modules.
- Read the reading/review OpenSpec specs and `docs/acceptance-coverage.md` before behavior changes.
- Focused check: `cargo test -p journal-core --test reading --locked`.
- Public methods remain exposed through the compatible `Journal` facade.
