---
status: proposed
date: 2026-12-02
---

# Gate expanded records with an explicit reader version

The current schema-5 app validates emotion IDs against its bundled 36-word vocabulary. Adding IDs without a reader barrier would let an older build open a newer journal but reject saves or recovery containing those IDs. A vocabulary version in a JSON asset does not protect the older binary.

The proposal is to use the journal's existing protected schema-upgrade and newer-reader rejection boundary for this semantic expansion, even without adding SQL columns. Plan vocabulary v2 behind the next allocated schema revision (currently proposed as 6), followed by ACT records in the next revision (currently 7). Recheck these allocations before implementation. This permits additive new records while making unsupported older readers refuse the journal before writes.

The trade-off is that an older app also refuses an upgraded journal that happens not to contain a new ID yet. Tolerating unknown IDs in the new app cannot repair old readers, and silently clearing or remapping an emotion would alter authored data. Retain all original IDs and descriptions, and require frozen old/new recovery fixtures and an encrypted pre-upgrade backup before accepting this design.

Rollback is a recovery operation, not a reverse migration. Preserve the newer journal and use a compatible older build to restore its pre-upgrade backup through supported recovery, or verify an isolated copy. A newer build upgrades restored backups to its own schema; it does not produce an old-reader-compatible live journal. Do not promise conversion or merging of post-upgrade emotion IDs or ACT records into older formats. No migration or backup is executed by this planning decision.
