# Backup format crate

This crate owns the versioned plaintext backup envelope and its byte-size/passphrase limits.

- Do not import SQLite, age, files, Tauri or journal-core.
- Keep the magic, version and SQLite compatibility bytes stable unless the backup format is versioned.
- Only pure envelope parsing, normalisation and bounded passphrase checks belong here.
- Validate with `cargo test -p backup-format --locked`.
- Read `docs/backup-format.md` before changing a byte contract.
