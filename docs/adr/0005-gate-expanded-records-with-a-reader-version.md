---
status: accepted
date: 2026-12-02
---

# Gate expanded records with an explicit reader version

The current schema-5 app validates emotion IDs against its bundled 36-word vocabulary. Adding IDs without a reader barrier would let an older build open a newer journal but reject saves or recovery containing those IDs. A vocabulary version in a JSON asset does not protect the older binary.

The decision is to use the journal's existing protected schema-upgrade and newer-reader rejection boundary for this semantic expansion, even without adding SQL columns. Use vocabulary v2 behind schema 6, followed by the separate proposed ACT records in schema 7. The baseline was checked at `ee357c58a677e7f1075e4173630fa3d37b0126fc`: schema 5, backup format 1, no existing schema-6 migration. ACT must recheck the allocation when its implementation begins. This permits additive new records while making unsupported older readers refuse the journal before writes.

The trade-off is that an older app also refuses an upgraded journal that happens not to contain a new ID yet. Tolerating unknown IDs in the new app cannot repair old readers, and silently clearing or remapping an emotion would alter authored data. Retain all original IDs and descriptions, and require frozen old/new recovery fixtures and an encrypted pre-upgrade backup.

Rollback is a recovery operation, not a reverse migration. Preserve the newer journal and use a compatible older build to restore its pre-upgrade backup through supported recovery, or verify an isolated copy. A newer build upgrades restored backups to its own schema; it does not produce an old-reader-compatible live journal. Do not promise conversion or merging of post-upgrade emotion IDs or ACT records into older formats. Verification uses the frozen version-1 catalogue and schema-5 SQL fixtures plus the actual baseline core from the named commit in an isolated reader/recovery probe; no personal journal is involved.

The actual schema-5 reader refuses before a writable connection, but SQLite read-only WAL inspection can create an empty WAL and SHM index. The safety contract is unchanged database bytes and WAL content, not immutable coordination metadata; a separate checkpointed copy is checked for literal file equality.
