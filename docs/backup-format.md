# Backup format and recovery contract

Encrypted backups are how a person gets their journal back after losing a Mac, damaging a disk or making a mistake. This contract specifies what a backup contains, how it is written, validated, kept and restored, and what stays unencrypted. It is written for people who maintain the backup code and for anyone who needs to trust it.

The behaviour described here is implemented in `crates/journal-core` (`recovery.rs`, `registry.rs`, `plan.rs`, `schema.rs`, `store.rs` and, for milestone deletion, `reviews.rs`) and covered by the tests listed under [Verification](#verification). The desktop shell in `apps/desktop/src-tauri` adds the native dialogs, Keychain storage and scheduling. Sections that describe desktop behaviour say so.

## Decisions

| Source | Consequence for backups |
|---|---|
| [D-004](product-decisions.md) and [ADR 0002](adr/0002-separate-live-store-protection-from-backup-encryption.md) | The live database relies on macOS protections. Backup encryption is a separate, independent protection. |
| [D-005](product-decisions.md) | Encrypted backup and a tested restore exist before real personal use. |
| [D-006](product-decisions.md) | Backups use a dedicated, portable passphrase. Keychain storage is optional. |
| [D-007](product-decisions.md) | One backup per day while the app is open, with catch-up at the next launch. |
| [D-009](product-decisions.md) | The 30 latest validated backups are kept, in a folder chosen in the app. Pruning happens only after a replacement succeeds. |
| [D-003](product-decisions.md) | The 30-day trash is a separate policy from the 30-backup retention. |

## What a backup contains

A backup holds the whole journal database at one consistent moment:

- every active entry with its writing, check-in answers, actions and small wins;
- the trash: entries deleted less than 30 days earlier, with their deletion time;
- authored weekly notes and private timeline milestones, with their identities and revisions;
- independently revisioned goals, explicit dated events, correction audits and content-free creation/deletion identities;
- CBT worksheets, action plans and their correction histories/trash;
- versioned ACT guided reflections, authored values/answers, correction histories/trash and typed action origins;
- practice paths, selected retained hypotheses, authored review notes, correction histories/trash and valid typed attempt associations;
- content-free record/operation identities and request fingerprints used to prevent duplicate creation or resurrection by a delayed retry;
- explicitly pinned local memory titles, visibility and source pointers, without copied excerpts;
- explicitly saved journal-answer titles, selected interpretation kinds, feedback, method metadata and source pointers, without questions, search words, raw replies or copied quotes;
- optional local weekly summaries and their source fingerprints, subject to freshness checks after restore;
- the display preferences stored in the journal, exactly as stored, including preferences that this version cannot read (D-016).

A backup does not contain the backup plan (chosen folder, last successful backup, Keychain choice), the passphrase or anything else from Keychain.

Content removed from the journal before a backup is made is not in that backup: the snapshot is rebuilt, which discards freed database pages. Older backups keep whatever they contained until they are pruned.

## File format

A backup file is an [age v1](https://c2sp.org/age) encrypted file in binary form (not ASCII-armoured), with exactly one scrypt passphrase recipient. Any age v1 implementation can decrypt it.

- **Key derivation:** scrypt with r = 8 and p = 1. The age library chooses the work factor N so that key derivation takes about one second on the Mac that creates the backup: 2^19 or 2^20 on a recent Mac. Decryption accepts work factors up to 2^22 (about 4 GiB of memory) on every Mac. An age header is authenticated only after key derivation, so this limit bounds the memory and time that a crafted file can demand; a higher work factor is refused before any derivation runs. A new backup is verified with the same limit, so a Mac that calibrated above it would report a failed backup instead of keeping one it could not restore.
- **Encryption:** ChaCha20-Poly1305 in 64 KiB chunks (age's STREAM construction). The header is authenticated with HMAC-SHA-256. Modified, reordered or truncated files fail to decrypt.

The decrypted payload has this layout:

| Offset | Length | Content |
|---|---|---|
| 0 | 24 bytes | Magic: `THROUGH-THE-DAYS`, NUL, `BACKUP`, NUL (hex `54 48 52 4F 55 47 48 2D 54 48 45 2D 44 41 59 53 00 42 41 43 4B 55 50 00`) |
| 24 | 1 byte | Format version: `0x01` |
| 25 | rest | SQLite database image, starting with `SQLite format 3` and a NUL byte |

The image is a consistent copy of the live database:

1. SQLite's online backup API copies the live connection into memory as one read transaction, coordinating with the write-ahead log.
2. `VACUUM` rebuilds the in-memory copy without free pages. The copy's temporary storage is in memory too (`temp_store=MEMORY`), so the rebuild never spills to a temporary file.
3. The copy is serialised, and bytes 18 and 19 of its header (the file-format versions) are set to 1. The live journal uses WAL mode (value 2); SQLite [documents this change](https://www.sqlite.org/c3ref/deserialize.html) so that an image can be deserialised. Restoring into the live journal sets WAL mode again.

The schema version is SQLite's `user_version`, a big-endian integer at offset 60 of the image header. This build writes version 14 and restores supported schema versions 1 through 14. Live schemas 1–13 require the existing protected upgrade; an app supporting schema 14 is the minimum reader for the resulting journal. Schema 14 protects the reviewed guided CBT meanings and expands the bounded exercise IDs on practice operations without rewriting existing payloads. Schema 6 introduced the expanded-vocabulary barrier without adding SQL columns. Schema 7 adds bounded ACT records and typed associations. Schema 8 adds the intentional tag library. The age envelope and backup format remain version 1; the emotion vocabulary remains version 2.

The plaintext exists only in memory. Every SQLite connection that holds decrypted content (the snapshot, the staged copy of a backup and its rebuilt copy) is an in-memory database whose temporary storage is also in memory (`temp_store=MEMORY`). `VACUUM`, integrity checks and upgrades therefore never spill decrypted pages to temporary files, whatever the journal's size. Snapshots, verification and restore never write decrypted data to disk; a restore writes only into the live journal.

## Expanded-vocabulary reader compatibility

Vocabulary v2 has 72 words and preserves the 36 original records exactly. Schema 6 introduced the barrier preventing older readers from opening an editable journal they cannot validate. The current schema 14 retains that protection, protects ACT records from schema-6 readers and protects tags from schema-7 readers and keyword records from schema-8 readers and goals from schema-9 readers and retained semantic metadata from schema-10 readers and pinned memories from schema-11 readers and saved journal answers from schema-12 readers and new guided CBT template/exercise IDs from schema-13 readers. Schemas 1–13 use the same protected, verified pre-upgrade backup before the live upgrade commits. Active/trash IDs and multilingual custom words survive recovery together with the other journal records; an unknown ID rejects the restore without replacing the live journal.

Rollback requires a compatible older build and its verified pre-upgrade backup, keeping the newer journal and companions aside. A restore performed by this build rebuilds to schema 14; it does not make the live journal readable by schema-5/schema-6 apps or convert later words or ACT answers. The actual old-reader/recovery probes and SQLite coordination-file limits are described in [expanded emotion vocabulary](emotion-vocabulary.md) and [ACT recovery](act-practices.md#persistence-deletion-and-recovery). Existing registry ownership and 30-backup retention rules below remain applicable; keep a separately protected copy of a pre-upgrade backup if it must remain available beyond managed retention.

## File names and permissions

A published backup is named `ttd-<created-at>-<uuid>.ttd.age`: `<created-at>` is the creation time in Unix seconds (UTC) and `<uuid>` is a random version-4 UUID. Listing and pruning only consider names that:

- start with `ttd-` and end with `.ttd.age`;
- contain only ASCII letters, digits, `-` and `.`, and never `..`;
- are at most 128 bytes long.

While a file is being written, it is named `.ttd-incomplete-<random>` in the same folder and holds ciphertext only. Backups, the registry and the backup plan are created with permissions `0600`, so only the person's macOS account can read them.

## The registry

Each backup folder has a registry, `.through-the-days-backups.json`. It reserves verified backup names and digests before publication; listing exposes only those whose final regular file exists:

```json
{
  "version": 1,
  "backups": [
    {
      "name": "ttd-1795363200-0d4f6c1e-3b8a-4f57-9a43-2f8c5e7b1d90.ttd.age",
      "createdAt": 1795363200,
      "sha256": "<64 lowercase hexadecimal characters>"
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `version` | Registry format version. Only `1` is accepted. |
| `name` | File name inside the folder. |
| `createdAt` | Creation time in Unix seconds, from `0` to `253402300799` (1 January 1970 to the end of 31 December 9999, UTC). Listing orders backups by it, then by name. Pruning uses the same order but always keeps the backup just published (see [Retention](#retention)). An entry with any other time is treated like one with an unsafe name. |
| `sha256` | SHA-256 digest of the encrypted file as published. |

The registry holds no journal content: only file names, times and digests. It is replaced atomically (temporary file, flush, rename, folder flush).

A registry with another version, unknown fields or invalid JSON, a registry larger than 1 MiB, or anything but a regular file where the registry belongs (a directory, a symbolic link, a named pipe or a device), is refused with the `backupRegistry` error, and nothing is deleted. New backups to that folder fail before their snapshot is encrypted, with no key derivation and no file written, and listing reports the same error. To recover, choose a different folder. Backups in the old folder remain restorable with the file picker, but they are no longer listed or pruned. A registry that the folder does not let the app read at all is reported as `backupFolder` instead.

**Folders others can write to.** Another account, another computer sharing the drive or a sync client may be able to change the files in a backup folder. The app opens the registry, and the backups whose digest it checks, without following a symbolic link in their place and without waiting for a writer of a named pipe, and reads them only when they are regular files. It reads at most 1 MiB of registry. A file planted in their place therefore fails at once, instead of keeping the app waiting while it holds the journal or filling its memory. The desktop app copies a backup to restore with the same care (see [Destination](#destination)).

**Listing.** The validated backups of a folder are the registered entries whose name passes the name check, whose creation time lies from 1970 to the end of 9999, and whose file still exists as a regular file. They are listed newest first with their name, creation time and size. A folder without a registry, including one that is currently unavailable, has no validated backups.

## Publishing a backup

Explicit backups, daily backups, pre-migration backups and the safety backup before a restore all follow the same steps:

1. Check the passphrase rule, that the folder exists and is a folder (`backupFolder` otherwise), and that its registry can be read (`backupRegistry` or `backupFolder`). These checks come before the snapshot is encrypted, so a folder or registry problem never costs two key derivations and a written file.
2. Remove regular files named `.ttd-incomplete-*` left by an interrupted earlier attempt. Directories, symbolic links and all other files are never touched.
3. Create a new temporary file in the folder. A folder that refuses it, for example because it is read-only, fails here as `backupFolder`.
4. Take the snapshot described above. The desktop app's explicit and daily backups take it before step 1 instead (see *Writing during a backup* below).
5. Encrypt it into the temporary file and flush the file to permanent storage.
6. Verify it: decrypt the temporary file, compare it byte for byte with the plaintext, then load and validate it exactly as a restore would, including the upgrade of an older schema. An inaccessible verification file/drive is a backup-folder failure; malformed, truncated or mismatched encrypted content is backup validation.
7. Compute the SHA-256 digest of the encrypted file.
8. Durably register its new final name, creation time and verified encrypted digest. The final file does not exist yet, so listing ignores the reservation until publication. A registration failure stops before the rename.
9. Publish it by renaming it to its final name in the same folder. The rename never replaces an existing file. Some file systems cannot rename without replacing: exFAT on macOS, the usual format of drives shared with other computers, reports the exclusive rename as unsupported (`ENOTSUP`). The app then checks that the final name, which contains a new random UUID, is unused and renames the file with a plain rename. A name that is already taken fails the backup and leaves that file untouched. Then flush the folder. If publication fails, remove the reservation best-effort; retention also forgets missing files. If the process stops immediately after publication, its final file is already managed by the durable registry.
10. Prune older backups (see [Retention](#retention)).

Success is reported, and the daily backup recorded, only after step 9. A failure in steps 1 to 9 leaves earlier backups untouched. A failure while pruning sets a retention warning but does not make the new backup fail.

**Writing during a backup (desktop app).** For an explicit or a daily backup, the desktop app holds the journal only to take the snapshot, before step 1, and to record the result. The other steps run without it, so saving and reading go on while the backup is encrypted and verified, or while a slow or unresponsive drive keeps it waiting; the backup holds the journal as it was when the snapshot was taken. Counting and listing the folder's backups do not hold the journal either. Backups wait for each other, so two of them never write in a folder and its registry at once; the safety backup before a restore and the pre-migration backup wait too, and hold the journal throughout. A backup or a restore that waited reads the time when it starts, not when it was requested, so each backup is dated with the time it is made and counts for that journal date. A result is recorded only if the backup's folder and passphrase are still the chosen ones when it completes; otherwise the new settings stand and a due backup is made with them. Quitting the app during a backup stops it as a crash would (see [Failure handling](#failure-handling)). The desktop shell's tests in `apps/desktop/src-tauri/src/state/tests.rs` check this by holding a backup's folder accesses, as a stalled drive would.

**Checking a folder.** `probe_backup_folder` checks that a folder can receive backups without making one: it writes and flushes a small file named `.ttd-incomplete-probe-*`, publishes it under a new name with the same exclusive rename and fallback as step 9, and removes it. Any failure is `backupFolder`, and nothing is left behind; a leftover from an interrupted check carries the temporary prefix, so the next backup removes it.

## Validation

A backup is validated when it is created and again before it is restored:

- decryption with the passphrase, which authenticates every chunk;
- the magic and format version 1;
- an SQLite header and `PRAGMA integrity_check` returning `ok` (page structure, indexes, unique and check constraints);
- exactly the expected objects for the source schema: `journal_entries`, `preferences` and `active_slot`; `weekly_reviews` and `timeline_milestones` from schema 3; `cbt_sessions`, `cbt_session_history`, `cbt_action_plans` and `cbt_plan_history` from schema 4; `cbt_practice_paths`, `cbt_practice_history`, `cbt_practice_operations` and `cbt_practice_links` from schema 5; `cbt_practice_creation_ids`, `guided_exercise_ids`, `guided_exercises`, `guided_exercise_history` and `guided_plan_operations` from schema 7; and `tag_library` from schema 8; and `keyword_library` from schema 9; and `goal_ids`/`goals` from schema 10; and `semantic_ids`/`semantic_runs` from schema 11; and `memory_ids`/`memory_cards` from schema 12; and `question_ids`/`question_answers` from schema 13, with SQLite's internal indexes. Triggers, views and unrelated tables are refused;
- a supported schema version; an older one is upgraded first (see [Schema versions](#schema-versions));
- every entry passes the validation used when saving it (date, slot, score ranges, emotion identifiers, actions, small wins and document structure), its columns match its content, its revision is at least 1, and a completed entry still meets the completion rule. The document may contain only the editor's node and mark types (links are not among them), no empty text nodes, and at most 32 levels of nesting, counting the document itself as the first;
- at most one active entry for each date and slot;
- weekly-review keys that match valid Monday week starts and positive stored revisions, and valid milestone IDs/dates that match their keys and revisions;
- a valid tag taxonomy, positive library revision, acyclic merge redirects, unique annotations and existing entry references, including Trash;
- bounded guided template/version/key sets, canonical contiguous histories, original dates/timestamps, exactly one exercise authority per attempt, valid typed plan origins and consistent operation identities/fingerprints. Unsupported ACT versions, extra fields or ambiguous associations refuse the whole restore before replacement.

Stored display preferences are not validated: a backup and a restore copy them exactly as stored (D-016). Preferences that this version cannot read, such as a newer version's, or that break the rules for saving them (a known time zone, the theme `system`, `light` or `dark`, a text size of 100, 115, 130 or 150 per cent, a timeline of 7, 14 or 30 days, and timeline metrics among `mood`, `energy`, `pride` and `progress`) therefore never stop a backup, a safety backup, a pre-migration backup or a restore. Until they are replaced, the journal reports them as unreadable, and the desktop app shows the defaults and offers Reset display settings.

The staged copy lives in memory with SQLite's defensive settings `trusted_schema=OFF` and `cell_size_check=ON`, and its temporary storage in memory.

The schema objects are checked by name only, because their definitions are not taken from the backup. After validation, the rows are copied with explicit column lists into a new in-memory database created with this build's schema. A restore therefore installs this build's tables, constraints and index, never the definitions stored in the backup, and those constraints apply to the copy: duplicate entry identifiers or preference keys, two active entries for one date and slot, an invalid slot, a revision below 1 or invalid JSON fail the restore.

## Schema versions

A restore accepts schema versions 1 through 13. Older backups are upgraded inside the staged in-memory copy with the same migration steps used for the live journal, then validated and canonically rebuilt as version 13. A backup with a newer or unknown version is refused, and the journal is unchanged.

The upgrade from version 1 to version 2:

- adds the trash column;
- limits the one-entry-per-slot index to entries that are not in the trash;
- records perceived progress as missing for existing entries.

The upgrade from version 2 to version 3 adds `weekly_reviews` and `timeline_milestones`, preserving existing entry aggregates and preferences. Reading-source inclusion defaults to enabled for older entries. An existing live journal still requires its protected pre-migration backup before either upgrade proceeds. Weekly notes and private milestones are authored journal records, not disposable indexes.

Schema 4 adds legacy worksheets/plans and histories; schema 5 adds practice paths and worksheet/plan associations. Schema 6 adds the expanded-emotion minimum-reader marker. Schema 7 adds separate versioned guided records/history, content-free identity ledgers and explicit guided-plan operations, and extends the practice associations to exactly one worksheet, plan or guided record. Earlier payloads and histories are preserved without fabricated ACT exercises, values or outcomes. All live upgrades from supported schemas 1–8 wait for the verified pre-upgrade backup.

## Restoring

Restoring replaces the entire journal, including entries, reading records, tags, keyword definitions/runs and annotations, CBT/ACT exercises, plans, practice paths, trash, histories and preferences, with the content of the backup. The backup plan and the Keychain item are not part of the journal, so they are unchanged. In the desktop app, no display preference can be changed while the restore dialog is open, so the restored journal keeps the backup's preferences.

1. The backup is decrypted, validated and rebuilt with this build's schema in memory (see [Validation](#validation)). Any failure stops the restore here, and the live journal is unchanged.
2. The rebuilt copy replaces the live database through SQLite's online backup API. The replacement is committed as a whole or rolled back. It copies every page, so it also replaces a live journal with damaged pages (see [Damaged journal files](#damaged-journal-files)).

**Safety backup (desktop app).** Before replacing a journal that contains entries, weekly notes, milestones, CBT/ACT exercises or practice paths, the desktop app publishes a regular backup of it when a folder is chosen and the passphrase is available in this session. Records in the trash count, including guided-only/guided-trash-only and path-only/path-trash-only journals without entries (`Journal::holds_cbt_records`); weekly notes and milestones also count (`Journal::holds_reading_records`). Tags, keywords, goals, retained semantic records, pinned memories and saved journal answers also trigger safety protection. Goal, semantic, memory and question creation/deletion identities count even without a remaining record. A generated weekly summary alone does not count as an authored record. If that safety backup fails, the restore is cancelled.

When the current journal cannot be read, because a read fails or its snapshot reports `damaged` (see [Damaged journal files](#damaged-journal-files)), no safety backup of it can be made: the restore stops with `safetyBackupFailed`, and the person can then confirm replacing the journal without one. Any other failure, such as `backupFolder` for a disconnected drive, cancels the restore with that error even with this confirmation, and the restore dialog names the cause.

**Choosing the backup (desktop app).** A registered backup is restored only while the chosen folder still lists it, and a picked file only while it can be read. The app first copies the encrypted file into its data folder, because the safety backup may prune the backup being restored. A backup that cannot be reached, for example on a disconnected drive, fails with `backupUnavailable` rather than `restore`, so the passphrase is not put in doubt; a copy that cannot be written in the data folder fails with `storage`. In both cases the journal is unchanged.

Restored trash entries keep their original deletion time. Those whose 30 days have passed are removed by the next trash purge, at launch or while the app is open. Until then they cannot be restored from the trash: `journal-core` refuses to restore any trashed entry whose 30 days have passed, as if it were already gone (`notFound`).

**Journal that cannot be opened (desktop app).** When the journal cannot be opened at launch, for example because it is damaged or was made by a newer version, the startup screen restores a backup by replacing the journal file. That file stays untouched until the replacement is complete:

1. The backup is verified, then restored into a new journal file in the data folder, named with the `.ttd-restore-staging-` prefix. That journal is closed, so the file alone holds it.
2. A marker, `restore-in-progress.json`, is written and flushed. It names the restored file and the name under which the journal will be kept aside.
3. The journal database and its companions are renamed `journal.unreadable-<seconds>.sqlite`, with the same suffixes, and are kept, never deleted. The restored file is then renamed `journal.sqlite`, the folder is flushed and the marker is removed.

If the app quits, crashes or loses power during these steps, the next launch settles the marker before anything else. Until the restored file has the journal's name, the journal's files go back to their names and the journal opens as it was; after that, the restored journal opens. Leftover staging files are removed next, so a launch never opens an empty journal in place of the one being replaced. While a marker cannot be settled, the start fails instead. Erasing all app data removes the marker.

The passphrase rule is not applied when restoring, so every backup stays restorable with the passphrase it was created with.

## Damaged journal files

When SQLite cannot read part of the live journal file, `journal-core` reports `damaged` ("Part of the journal file is damaged and could not be read. You can restore your journal from a backup.") rather than the storage error about disk space. This covers a damaged page, schema or header (`SQLITE_CORRUPT`, `SQLITE_NOTADB`) and a failed or short read.

- **At open.** A file whose header or schema cannot be read, including a file that is not an SQLite database at all, is `damaged`. `unsupported` stays for a readable database that is newer or not a journal. Both are detected through a read-only connection and never changed.
- **While open.** A journal with a damaged page can open, but reads that reach the page fail with `damaged`. A backup of it fails with `damaged` too, because its snapshot cannot be rebuilt; no file is published and earlier backups are untouched.
- **Recovery.** A validated backup still replaces such a journal (see [Restoring](#restoring)).

## Retention

After each successful publication, pruning keeps the 30 newest registered backups whose files still exist, and deletes older registered backups. A file is deleted only when its name passes the name check and the SHA-256 digest of the regular file in its place, never read through a symbolic link, still matches the registry.

- **The new backup is kept.** The backup just published always counts as the first of the 30 and is never deleted by its own publication. The others are ordered by creation time, which shows which are oldest only while none of them is newer than the backup just made. When one is newer (the clock was set back, or ran ahead earlier) and a backup would be pruned, nothing is deleted and a retention warning is reported, until the clock again passes every registered creation time.
- **Count, not time.** Retention keeps 30 backups, whatever their dates, independently of the 30-day trash. Explicit, pre-migration and safety backups count like daily ones.
- **Never deleted:** files that are not in the registry, files whose content changed after registration, files that are not regular files, names outside the pattern, files whose entry has a creation time before 1970 or after 9999, and anything outside the folder.
- **Changed or unsafe entries**, including entries with a creation time before 1970 or after 9999, are removed from the registry, their files are left in place, and a retention warning is reported. Such a time therefore never sorts before every real backup or holds back pruning as a clock set back would.
- **Missing files** are removed from the registry silently: the person deleted them.
- **Failures** to inspect, delete or rewrite the registry keep the affected entries and report a retention warning.

Deleted entries, including permanently deleted ones, can remain in older managed backups until those backups are pruned, about 30 backups later, or until the person deletes the backup files. Older versions could leave an unregistered final file if interrupted between publication and registration. Such pre-existing unmanaged files are not automatically adopted or deleted: inspect the chosen backup folder separately, and use the native file picker to recover any copy to keep. This fix prevents that gap for new backups without treating arbitrary existing files as app-owned. Deleting an entry is not forensic erasure.

## Destination

Backups go to a folder the person chooses in the desktop app with the native macOS folder dialog. There is no implicit default folder, and the web interface never supplies paths. Any local or external folder works, including exFAT and FAT32 drives (see step 8 of [Publishing a backup](#publishing-a-backup)); those file systems keep no permissions, so the owner-only permissions described above apply only on APFS and HFS+. The chosen folder is stored in the device-local backup plan (`backup-plan.json` in the application data folder), outside the journal database.

The app never uploads backups. If the person chooses a folder synced by iCloud Drive, Dropbox or a similar service, that service copies the encrypted files; that is the person's choice. Temporary files hold ciphertext only.

Choosing another folder leaves earlier backups where they are. Listing and pruning apply only to the current folder.

**Copy before a restore (desktop app).** A restore first copies the encrypted backup into a private file in the application data folder, so that the safety backup's pruning cannot remove it midway. Someone else who can write to the backup folder could replace a listed backup after it was listed, so the copy opens it without following a symbolic link and without waiting for a writer of a named pipe, and copies only a regular file. A file picked in the open dialog may be reached through a symbolic link, but must also be a regular file. The copy stops once it passes 2 GiB, more than any backup that can be restored, so a file that keeps growing cannot fill the startup disk. Each refusal fails the restore at once, leaves no copy behind and leaves the journal unchanged.

## Passphrase

- **Rule:** at least 12 characters, counted as Unicode scalar values, so `é` counts as one. There are no composition rules. `journal-core` uses the passphrase exactly as given, without trimming or Unicode normalisation.
- **Portable:** the backup file and its passphrase are enough to restore on another Mac. No device key is involved.
- **Keychain (desktop app):** remembering the passphrase in macOS Keychain is optional. The item uses service `com.throughthedays.app.backup` (`com.throughthedays.app.dev.backup` in development builds) and account `backup-passphrase`. A passphrase that is not remembered is kept in memory for the current session only.
- **Keychain failures (desktop app):** when Keychain refuses to store or remove the item, a passphrase entered or forgotten in the app still applies to the session, and, once the backup settings are saved, the app no longer reads the item at launch. After a change in Settings or from the backup banner, the app says what Keychain did not do: the passphrase was not remembered, one remembered before may remain in Keychain, or both, with how to delete one that may remain using Keychain Access. The protected-upgrade screen does not report a refused store or removal yet. The launch reads a remembered passphrase without making a passphrase change wait, and uses the read only after a change under way has finished, so the newer choice wins, including for a pre-migration backup. While a due backup or the opening of an older journal waits for a Keychain prompt, the app says so.
- **Backup settings that cannot be saved (desktop app):** the backup plan lives in the application data folder on the startup disk, so failing to read or write it, for example on a full or read-only disk, is `storage`, never `backup`. A passphrase entered or forgotten in the app still applies to the session, and what Keychain stored or removed stays so, but the next launch follows the Keychain choice stored before. After a change in Settings or from the backup banner, the app says when that matters: a passphrase remembered now may be asked for again, or one that Keychain still holds may be used again, with how to delete it using Keychain Access. The protected upgrade goes on with the session's passphrase and does not report it. A backup folder whose choice cannot be saved is refused with `storage`, and the earlier settings stay. A backup whose success cannot be recorded stays valid, and the next launch backs up again.
- **Changes:** a new passphrase applies to future backups only. Existing backups keep the passphrase they were created with; the app does not re-encrypt them.
- **Loss:** a forgotten passphrase makes the backups created with it unrecoverable. There is no recovery key and no reset.

## Daily schedule and catch-up

A daily backup is due when no backup has succeeded on the current journal date in the configured time zone, or in the default time zone while the stored display preferences cannot be read. The desktop app checks whether a backup is due while it is open, and at launch, which catches up after days when it was closed. A catch-up backup records the current state; it never reconstructs the missed days.

When a backup is due but no folder is chosen or the passphrase is unavailable, the check reports which one is needed instead of failing. The desktop app shows backup as pending and writing continues. Writing also continues while a due backup is being made (see [Publishing a backup](#publishing-a-backup)). The date and time of the last success are recorded in the backup plan only after a backup was published and registered. In the desktop app, a failed attempt, whatever its cause, is reported in the backup status with its explanation.

## Pre-migration backups

Before upgrading an existing journal to a newer schema, the app publishes a regular backup of the unmodified journal, which needs a chosen folder and the passphrase. Verifying that backup also runs the upgrade on its staged copy. The live journal is upgraded only after the backup is registered, in one transaction, and only if nothing else changed the journal in the meantime.

If the backup cannot be made, the journal stays at its earlier version, unchanged, and the app waits for the folder or passphrase. Creating a new, empty journal is not a migration and needs no backup. Pre-migration backups are ordinary registered backups and count towards the 30.

**Older journal that cannot be backed up (desktop app).** The older journal itself can stop its backup: a damaged page fails the snapshot with `damaged`, and a row that this build's validation refuses fails the verification with `backupValidation`, so every retry fails the same way. Once an upgrade has failed, at launch or on the upgrade screen, that screen also shows the data folder and offers the same ways back as for a journal that cannot be opened. A restore from a backup file verifies the backup first, so a wrong passphrase changes nothing; the older journal and its companions are then kept aside in the data folder as `journal.unreadable-<seconds>.sqlite`, never deleted, and the restored journal, already at the current schema, takes its place. Erasing all app data instead starts an empty journal; it removes the older journal too, but nothing in the backup folder. The desktop shell's state test `an_older_journal_that_cannot_be_backed_up_is_kept_aside_and_replaced_from_a_backup_file` covers both causes.

## Failure handling

| Situation | Outcome |
|---|---|
| Wrong passphrase | Restore fails with an English explanation; the journal is unchanged. |
| Corrupted or modified file | Decryption fails authentication; restore fails and the journal is unchanged. |
| Truncated file | age detects that the final chunk is missing or incomplete; restore fails and the journal is unchanged. |
| Newer format or schema version | Restore fails and the journal is unchanged. |
| Header demands a work factor above 2^22 | Refused before key derivation; restore fails and the journal is unchanged. |
| Backup with weakened table definitions | Its rows are restored into this build's schema; rows that break its constraints fail the restore. |
| Backup interrupted by a crash or power loss | Before publication, a managed incomplete file and an unlisted reservation may remain; after publication, the complete backup is already registered for listing and retention. No interrupted attempt is recorded as a successful daily backup. |
| Restore from the startup screen interrupted by a quit, crash or power loss (desktop app) | The next launch opens the journal as it was or the complete restored journal, never an empty one, and removes the staging files. |
| Folder missing, not a folder or read-only | `backupFolder` before the snapshot is encrypted, with no key derivation and no file written; no success is recorded and earlier backups are intact. |
| File system without exclusive renames (exFAT) | Published with a plain rename to its new, unused name. |
| Disk full | `backup`; no success is recorded and earlier backups are intact. |
| Verification fails | The backup fails as a validation failure and its temporary file is removed. |
| Registration fails | The published file is removed and the backup fails. |
| Registry damaged or from a newer version | `backupRegistry` before the snapshot is encrypted, with no key derivation and no file written; listing reports the same error and nothing is deleted. |
| Registry replaced by a symbolic link, a named pipe, a device or a file larger than 1 MiB | `backupRegistry` at once, without reading through it or waiting for a writer; nothing is deleted. |
| Registered creation time before 1970 or after 9999 | The entry is not listed; pruning forgets it with a retention warning and leaves its file in place. |
| Backup to restore replaced by a symbolic link, a named pipe or a device, or growing past 2 GiB while it is copied (desktop app) | The restore fails at once, leaves no copy behind and the journal is unchanged. A picked file may be a symbolic link to a regular file. |
| Clock behind a registered backup | The new backup is kept; when pruning is due, nothing is deleted and a retention warning is reported. |
| Pruning cannot complete safely | Retention warning; the new backup is still valid. |
| Live journal damaged | Reads and backups report `damaged`; a validated backup can replace the journal. |
| Live journal cannot take the restored copy, such as on a full disk | `storage`; the replacement is rolled back and the journal is unchanged. |
| Backup to restore cannot be reached (desktop app): its drive is disconnected, the file was moved or the folder's registry cannot be read | `backupUnavailable`; the journal is unchanged. |
| Safety backup fails while the current journal can be read (desktop app) | The restore is cancelled with the safety backup's error, such as `backupFolder`, even if the person would confirm restoring without one; the journal is unchanged. |
| Current journal cannot be read for its safety backup (desktop app) | `safetyBackupFailed`; the journal is replaced without a safety backup only after the person confirms it. |

Errors contain fixed English messages and stable codes. They never contain journal text, paths or passphrases. The codes `journal-core` uses for backups and recovery:

| Code | Meaning |
|---|---|
| `backupFolder` | The folder is missing, is not a folder, or refuses the files a backup writes. |
| `backupRegistry` | The folder's registry is damaged or from a newer version. |
| `backup` | Any other publication failure, such as a full disk. |
| `backupValidation` | The written backup did not decrypt to exactly the snapshot, or did not validate. |
| `restore` | The backup could not be decrypted or validated; the journal is unchanged. |
| `passphrase` | A new backup's passphrase has fewer than 12 characters. |
| `damaged` | Part of the live journal file cannot be read. |

The desktop app adds two restore codes: `backupUnavailable`, when the backup chosen for a restore cannot be found or read, and `safetyBackupFailed`, when the current journal cannot be read for its safety backup and the restore waits for the person's confirmation. Only `restore` asks the person to check the passphrase.

## Live journal durability

Each acknowledged commit of the live journal, and each checkpoint of its write-ahead log, is flushed past the drive's cache. The journal's connections use `synchronous=FULL` with `fullfsync=ON` and `checkpoint_fullfsync=ON`, so SQLite issues `F_FULLFSYNC` on macOS instead of a plain `fsync`. A power cut or kernel panic just after "Saved" then keeps the acknowledged revision, as it keeps backups, the registry and the backup plan, which are flushed with `F_FULLFSYNC` as well. The commit that upgrades an older journal is flushed the same way. These settings are connection options: they never change the database file.

## Deleted content in the live journal

Permanently deleting an entry, purging trash after its 30 days and deleting a milestone remove the text from the live journal's files, not only from what the app shows. The journal's connections use `secure_delete=ON`, so SQLite overwrites deleted content with zeros. In WAL mode those zeroed pages first reach only the write-ahead log, `journal.sqlite-wal`: `journal.sqlite` keeps the old pages, and the log keeps earlier copies of them, until a checkpoint. Each of these deletions therefore runs `PRAGMA wal_checkpoint(TRUNCATE)` before it returns, which copies the log into `journal.sqlite` and empties it. Opening the journal runs the same checkpoint, so a log that a crash left with deleted text is folded in at the next launch.

The checkpoint is best effort. The deletion stands even when another process keeps the journal busy or the checkpoint fails; the text then leaves at a later checkpoint: the next deletion, the next launch or a clean quit. Removing text from these files is not forensic erasure: the file system and its snapshots, Time Machine and other copies of the disk can still hold earlier versions, and backups keep their content until they are pruned (see [Retention](#retention)).

## What is not encrypted

- **The live journal**, `journal.sqlite` in the application data folder (`~/Library/Application Support/com.throughthedays.app`), is not encrypted by the application. It relies on macOS account and disk protections, including FileVault if the person has turned it on ([D-004](product-decisions.md)).
- **The backup plan** holds the folder path, the last success and two settings, without journal text.
- **A restore from the startup screen** writes the restored journal, unencrypted like the live journal, to a staging file in the data folder before it takes the journal's name. Its marker, `restore-in-progress.json`, holds two file names, without journal text.
- **The registry** holds file names, times and digests, without journal text.
- **File names** reveal when each backup was made. The age header reveals the scrypt salt and work factor, as in every age file.

## Recovery without the app

The format uses standard tools only, so a backup remains readable without Through the Days. With the [age](https://github.com/FiloSottile/age) command-line tool, `age --decrypt -o journal-backup.bin <backup>` asks for the passphrase. Then `tail -c +26 journal-backup.bin > journal.sqlite` removes the 25-byte prefix and leaves an SQLite database. These steps write the decrypted journal to disk, so work in a private location and delete the files afterwards. The app's restore remains the supported path: it validates the backup and upgrades older schema versions.

## Verification

The `journal-core` tests exercise this contract with real temporary SQLite databases and synthetic entries. Integration tests are in `crates/journal-core/tests/`; unit tests that need private steps, such as an injected rename failure, are in the `src/` file named.

| Behaviour | Test (`crates/journal-core/tests/`, or `src/` where named) |
|---|---|
| Encrypted format and prefix, owner-only permissions, no plaintext beside the backup, clean restore including trash, wrong passphrase, truncation | `recovery.rs`: `encrypted_snapshot_restores_on_a_clean_store_and_rejects_bad_credentials` |
| Populated journal unchanged by wrong passphrase, truncated, corrupted, empty, foreign and missing files | `recovery.rs`: `failed_restores_leave_a_populated_live_journal_untouched` |
| Format version, schema version, integrity, schema objects, and entry and document validation (links, empty text, nesting) before restore; display preferences that cannot be read restored as stored | `recovery.rs`: `restore_validates_format_schema_and_content_before_replacing_the_journal` |
| Display preferences that cannot be read kept by backups, pre-migration backups and restores, and reported as unreadable | `recovery.rs`: `backups_keep_display_preferences_that_cannot_be_read_and_restores_bring_them_back`; `preferences.rs`: `stored_preferences_that_break_the_saving_rules_cannot_be_read` |
| A restore installs this build's schema; rows breaking its constraints are refused | `recovery.rs`: `restore_installs_this_builds_schema_whatever_definitions_the_backup_stored` |
| Excessive scrypt work factor refused before key derivation | `recovery.rs`: `a_backup_demanding_excessive_key_derivation_work_is_refused_at_once` |
| Restoring a version-1 pre-migration backup into a current journal | `recovery.rs`: `pre_migration_backup_of_an_older_schema_restores_into_a_current_journal` |
| Restoring the pre-migration backup of a journal exactly as version 2 stored it: entries, trash times and preferences come back, every entry included in insights | `recovery.rs`: `pre_migration_backup_of_a_version_2_journal_restores_its_trash_and_preferences` |
| Weekly notes and milestones call for a safety backup; a generated summary alone does not | `recovery.rs`: `weekly_notes_and_milestones_are_reading_records_but_a_summary_alone_is_not`; `apps/desktop/src-tauri/src/state/tests.rs`: `authored_reading_or_cbt_records_alone_get_a_safety_backup_before_a_restore` |
| Interrupted and failed backups keep the previous backup; only validated backups are listed | `recovery.rs`: `failed_backup_keeps_the_previous_valid_backup_and_lists_only_validated_ones`, `backup_that_cannot_be_registered_is_not_reported_or_left_behind`; `src/recovery.rs`: `publication_starts_only_after_the_verified_backup_is_registered`, `an_interruption_immediately_after_publication_leaves_a_listed_backup`, `verification_tells_an_unavailable_file_from_invalid_encrypted_content` |
| Folder and registry problems fail before the snapshot is encrypted, with `backupFolder` or `backupRegistry` | `recovery.rs`: `folder_and_registry_problems_fail_before_the_snapshot_is_encrypted` |
| Publishing on a file system without exclusive renames; an existing file is never replaced | `src/recovery.rs`: `a_folder_without_exclusive_renames_still_receives_registered_backups`, `the_rename_fallback_never_replaces_an_existing_file`, `a_refused_rename_is_a_folder_failure_without_a_fallback` |
| Folder check | `recovery.rs`: `folder_check_accepts_a_writable_folder_and_leaves_nothing_behind`; `src/recovery.rs`: `the_folder_check_uses_the_rename_fallback_and_leaves_nothing_behind` |
| Decrypted copies keep SQLite's temporary storage in memory | `src/recovery.rs`: `decrypted_copies_keep_temporary_storage_in_memory` |
| Stale temporary files removed, nothing else touched | `recovery.rs`: `publication_removes_stale_incomplete_files_and_nothing_else` |
| Exactly 30 validated backups kept; changed, unsafe and unregistered files never deleted | `recovery.rs`: `retention_keeps_exactly_the_thirty_newest_validated_backups`, `pruning_never_deletes_changed_unsafe_or_unregistered_files` |
| The backup just published is kept when the clock is behind; nothing is deleted and a warning is reported | `recovery.rs`: `a_backup_made_while_the_clock_is_behind_is_kept_and_nothing_is_deleted` |
| Content deleted before a backup is not in it | `recovery.rs`: `backups_exclude_content_deleted_before_they_were_made` |
| Daily schedule, catch-up and pending states; no success recorded on failure | `recovery.rs`: `daily_backups_catch_up_current_state_without_inventing_closed_days`, `failed_daily_backup_records_no_success` |
| A snapshot published without the journal, after later writes, restores exactly the journal as it was when the snapshot was taken | `recovery.rs`: `a_snapshot_published_after_later_writes_restores_exactly_the_snapshot` |
| Registry listing rules and damaged registries | `recovery.rs`: `listing_reports_only_registered_backups_that_still_exist` |
| A registry that is a named pipe, a symbolic link or larger than 1 MiB is refused at once; entries with a creation time outside 1970 to 9999 are never listed or deleted, and do not stop pruning; the digest that lets pruning delete a backup is taken from a regular file only | `recovery.rs`: `a_named_pipe_in_place_of_the_registry_is_refused_without_waiting_for_a_writer`, `a_registry_replaced_by_a_symbolic_link_is_refused_and_never_followed`, `a_registry_larger_than_one_mebibyte_is_refused`, `backups_registered_with_an_impossible_creation_time_are_unlisted_and_never_pruned`; `registry.rs`: `the_digest_of_a_registered_backup_never_waits_for_a_pipe_or_follows_a_link` |
| The desktop app's copy before a restore refuses links in place of a registered backup, named pipes, devices and folders, and stops at its size limit | `apps/desktop/src-tauri/src/state/restore.rs`: `the_private_copy_follows_a_link_only_for_a_picked_file`, `the_private_copy_refuses_a_named_pipe_without_waiting_for_a_writer`, `the_private_copy_refuses_devices_and_folders`, `the_private_copy_stops_at_its_size_limit` |
| Pre-migration backup required; failed migration leaves the journal intact | `migration.rs`, `schema.rs` |
| Migration of frozen version-1 content, and frozen version-2 content still loading | `migration.rs`: `existing_journal_waits_for_recovery_then_migrates_with_nullable_progress`, `frozen_version_2_payload_still_loads_with_every_field` |
| Upgrade of a journal exactly as version 2 stored it, with its trash, its display preferences and a version-2 pre-migration backup; every upgraded entry included in insights | `migration.rs`: `version_2_journal_waits_for_recovery_then_upgrades_with_its_trash_and_preferences`; `apps/desktop/src-tauri/src/state/tests.rs`: `a_version_2_journal_reports_its_version_then_upgrades_at_launch` |
| Damaged pages, headers and schemas reported as `damaged`, never changed, and replaceable from a backup | `damaged.rs` |
| A live journal that cannot take a valid restored copy reports `storage` and keeps its content | `src/recovery.rs`: `a_live_journal_that_cannot_take_the_restored_copy_reports_a_storage_failure` |
| Trash past its 30 days cannot be restored before the purge | `journal.rs`: `trash_past_its_thirty_days_cannot_be_restored_before_the_purge` |
| Permanently deleted, purged and deleted-milestone text leaves the open journal's database file and write-ahead log; a log that a crash left is folded in when the journal opens | `journal.rs`: `permanent_deletion_removes_the_entry_text_from_the_live_database_file`, `purging_expired_trash_removes_the_entry_text_from_the_open_journal_files`, `opening_folds_in_a_log_that_still_holds_deleted_text_after_a_crash`; `reading.rs`: `deleting_a_milestone_removes_its_title_and_notes_from_the_open_journal_files` |
| Live journal and upgrade connections request full flushes | `src/store.rs`: `journal_connections_request_full_flushes_for_commits_and_checkpoints`, `the_upgrade_connection_requests_full_flushes_without_changing_the_file` |
| Backup plan atomic storage and corrupt-file reporting; read and write failures are `storage` | `plan.rs` |

Scrypt calibration makes each published backup take about two seconds in tests: one second to encrypt and one to verify. Retention tests therefore register synthetic stand-in files with known digests instead of publishing 30 real backups. Crafted backups in the validation tests use a low work factor so they decrypt quickly. Published backups always use the calibrated work factor.

The desktop behaviour described above (dialogs, Keychain, the safety backup and scheduling) and recovery with the `age` command-line tool are not exercised by these tests. The decryption limit of 2^22 is the same in every build, so a development build, which may calibrate a lower work factor, still restores backups made by a release build.

The desktop shell's own tests cover the restore from the startup screen. `a_restore_from_the_startup_screen_that_stops_at_any_moment_never_opens_an_empty_journal`, in `apps/desktop/src-tauri/src/state/tests.rs`, copies the data folder at every point where that restore, or the launch that settles it, could stop, and checks what the next launch opens. Each copy is what a quit or a crash at that point leaves; the flushes that keep it so after a power cut are not tested.

Two checks are manual:

- **exFAT drive.** Create and mount a scratch exFAT image (`hdiutil create -size 64m -fs ExFAT -volname TTDCHECK check.dmg`, then `hdiutil attach -nobrowse -mountpoint <empty folder> check.dmg`), check a folder on it, make two backups there, list them and restore one into a fresh journal, then detach the image with `hdiutil detach <folder>`. On macOS 26 the exclusive rename fails there with `ENOTSUP`, and the fallback publishes the backups.
- **Power loss.** No test cuts power. The full-flush settings are checked by the unit tests above.

Schema 4 adds separate authored CBT worksheets and action plans with revision history and 30-day trash. Restoration validates current payloads and contiguous canonical histories, preserving original timestamps and explicitly retained AI annotations. A protected pre-migration backup is required for a live schema-3 journal before this upgrade. Provider credentials, settings and technical request records stay outside journal images.

## Schema-5 practice recovery

Four additive tables hold paths, path history, attempt-operation identities and typed links to the existing worksheet/plan authorities. Canonical restore validates all identities, contiguous histories, dates, source references and parent/child associations before replacing a journal. Schemas 1–4 upgrade behind the existing protected-backup flow, with no fabricated paths. The encrypted envelope stays version 1.

An attempt-operation tombstone retains only the random operation/record identities, exercise kind and chosen date after an exercise is permanently removed. It prevents a delayed retry from recreating the deleted exercise; it retains no answer/outcome text and leaves with the path. Schema 7 separately preserves the opaque path-creation operation ID after path deletion or expiry. Deleting a path preserves independent exercises and journal sources.

A permanent journal-source deletion or explicit Clear saved AI material action scrubs generated content and unedited AI targets from the live path and its history. Authored targets, notes and exercises stay independent. A new canonical backup excludes removed generated material; already published encrypted backups keep their earlier snapshots until separately pruned/deleted. Provider credentials and metadata-only request logs remain outside all journal backups.

Verification: `tests/cbt_practice.rs` covers schema-4 upgrade, path-only/path-trash-only encrypted recovery, deleted-attempt retry refusal, invalid association rejection, independent erasure and source revocation; native state tests cover safety backups when paths or path trash are the only records.

## Schema-7 ACT recovery

The four approved immutable definitions are shared in `crates/journal-core/assets/act-templates.json`. A backup preserves each exercise's template ID/version, keyed authored answers, chosen date, current step/status, insight choice, acknowledged revisions and original timestamps. Definitions remain bundled under their original version so restoration does not reinterpret earlier answers or turn them into seven-step CBT records. The standalone guided reflection is an independent typed source, including when it has no path or journal entry.

`guided_exercises` and `guided_exercise_history` hold active/trash records and corrections. `guided_exercise_ids` retains content-free identities after permanent deletion. `guided_plan_operations` retains operation/origin/plan IDs, guided revision and a SHA-256 request fingerprint, without copying the authored action into bookkeeping. The existing plan owns its finite step, schedule, reminder and outcome; a typed `guidedExerciseId` origin is distinct from the legacy worksheet `sessionId`. Removing the reflection preserves the independent plan.

The opaque `cbt_practice_creation_ids` ledger prevents a delayed original creation command from resurrecting a permanently deleted or expired path. An unchanged retry of a live operation returns its current acknowledged records; changed target, date, template or retained analysis conflicts. These identities survive canonical backup/restore and leave with whole-journal erasure. They contain no deleted target, answer or outcome text. Source revocation scrubs generated ACT material/history while leaving separately authored values and answers intact; earlier published backups remain independent snapshots.

Goals were introduced in schema 10; this build requires editable-reader schema 14. Supported live schemas 1–13 require the verified encrypted pre-upgrade backup; failures preserve the previous journal. Ordinary restore accepts supported older backups and rebuilds to schema 14 without fabricating reflection content. The actual schema-5/schema-6 reader probes refuse the newer live journal; older-build recovery uses its compatible pre-upgrade backup with the newer journal kept aside. Backup envelope version 1 and vocabulary version 2 are unchanged.

Verification: `tests/guided.rs` covers all four templates, multilingual/empty answers, immutable registry/version rejection, histories/trash, strict retry payloads, typed attempts, explicit independent actions, permissions/source scrubbing, encrypted guided-only recovery, invalid replacement refusal and deleted-path identity recovery. `tests/act_compatibility.rs` covers protected schema-6 upgrade and frozen earlier journals. Native state tests `schema_six_waits_for_a_verified_backup_before_guided_act_writes` and `guided_only_and_trash_only_data_get_native_safety_backup_and_recover_after_restart` cover launch protection, safety backups and restart. See [the full ACT delivery evidence and limits](act-practices.md).


## Schema-8 manual tags

The single optimistic `tag_library` aggregate contains taxonomy, aliases,
favourites, optional types, manual entry/date annotations and merge redirects.
Canonical recovery validates positive revisions, UUID identities, names/aliases,
acyclic redirects, unique annotations and existing entry references (including
Trash). Source entry deletion scrubs its annotations in the same transaction;
date annotations remain independently authored records. A tag-only journal
receives the normal native safety backup before replacement. The backup envelope
and vocabulary versions remain unchanged.

Verification: `cargo test -p journal-core --test tags --locked` and native state
`tag_only_records_get_a_safety_backup_and_recover_after_restart`; see
[manual tags](manual-tags.md) for the UI contract and remaining phase-4 scope.


## Schema-9 local keyword exploration

The separate optimistic `keyword_library` holds approved definitions and run
metadata. Source passages are recalculated and never copied into that history.
Canonical validation checks identities, definition revisions, method/offset and
normalization versions, date bounds, counts/denominators, content-free source
revision manifests and optional tag rules. Approved lexical tag provenance is
validated independently and survives removal of its originating keyword.

Public library projections withhold historical counts for hidden definitions or
changed/excluded/deleted source scopes. Backups preserve the private historical
metadata under the existing retention policy. Only projected public responses may
feed derived comparisons. Keyword-only journals receive a native safety backup
before replacement. Backup envelope version 1 and vocabulary version 2 stay the
same. See [local keyword exploration](local-keyword-exploration.md).

## Independent goal recovery

Schema 10 adds per-goal revisions and a content-free UUID ledger. Canonical restore
validates definitions, strict local clock times, event kinds/amounts, audit and
identity links before replacing a live journal. Deleted goal IDs remain to refuse
delayed creation retries. A goal-only or ledger-only journal requires the same
native safety backup as authored reading records. Event notes are authored data
in encrypted backups; published surface reports contain no notes or reasons.
Unit conventions, recovery evidence and remaining phase-5 acceptance are recorded
in [independent goals](independent-goals.md).


## Retained semantic associations

Schema 11 stores source-free semantic run metadata separately from journal and
keyword payloads. Canonical recovery validates source identities, method/review
contracts and keyword ownership. UUID deletion/retry identities survive without
private payloads; even those identities alone require native safety protection.
A corrupt semantic record cannot block journal writing or be installed by an
unvalidated restore. See [semantic topics](semantic-topics.md).


## Pinned memory recovery

Schema 12 stores local card titles, visibility, immutable source references and
content-free creation/deletion identities. Canonical recovery validates methods,
source range shapes, ledger ownership and current source text before replacing
the journal. Stale or excluded sources resolve without quotations. Cards never
retain copied excerpts. Invalid metadata cannot block independent journal writes.
Card-only and identity-only journals receive native safety backups before restore.
A frozen schema-11 fixture verifies the protected upgrade without inventing pins.
See [Looking Back](looking-back.md) for retrieval limits and verification.


## Saved journal-answer recovery

Schema 13 adds independent answer records and content-free creation/deletion
identities. Canonical recovery validates titles, bounded interpretation kinds,
review choices, method/offset/context versions, coverage, date/slot bounds,
source references and identity ownership. Current references must resolve exact
original text ranges; unavailable revisions remain stale and publish no old
interpretation or quotation. Neither questions, search words, raw replies nor
copied excerpts are stored in an answer.

Damaged derived metadata does not block journal writes. Malformed recovered
answers refuse the replacement while preserving existing records. An answer or
its remaining deletion identity requires native safety protection. The frozen
schema-12 fixture verifies the encrypted protected upgrade; backup envelope 1
and emotion vocabulary 2 remain unchanged. See [Ask My Journal](ask-my-journal.md)
and ADR 0013 for the bounded answer and retention trade-off.

## Extended CBT library: schema 14

The original ACT registry and seven-answer thought record retain their meanings. The reviewed Coping estimate and Positive evidence journal use the existing bounded guided authority. Schema 14 rebuilds only `cbt_practice_operations` to admit their two exercise IDs; payloads, operation identities, typed links and all other tables remain unchanged. Current-build restore validates these definitions and upgrades supported older images through the same steps. The backup envelope remains version 1. See [library recovery evidence](cbt-exercise-library.md) and ADR 0016 for the frozen schema-13 fixture, exact row preservation, encrypted pre-upgrade backup and actual previous-reader refusal/recovery probe.
