# Preservation subsystem

This directory owns backup plans, encrypted backup publication, validation, registry, migration recovery and file primitives.

- Never change backup or schema compatibility without frozen fixtures and protected-upgrade tests.
- Preserve atomic publication, validated registry entries, 30-backup retention and non-destructive restore.
- Keep passphrases/keys out of logs and public errors.
- Read `docs/backup-format.md`, `docs/journal-reliability.md` and ADR 0002/0005.
- Focused checks: `cargo test -p journal-core --test recovery --test migration --test schema --test files --test plan --locked`.
- SQLite transaction orchestration remains in `persistence`; this subsystem does not own journal CRUD.
