# Journal domain

This directory owns entry identity, chosen date/slot, writing/check-in models, emotion vocabulary and journal preferences.

- Keep models independent of SQLite, Tauri, React and network/provider code.
- Preserve one validated entry aggregate and optimistic revision.
- Change public behavior only with its OpenSpec change and frozen fixtures.
- Read `GLOSSARY.md` and ADR 0001/0003 before changing dates or entry identity.
- Focused check: `cargo test -p journal-core --test journal --test preferences --test emotions --locked`.
- Do not load Practice, Reading or Preservation internals unless the task crosses a documented port.
