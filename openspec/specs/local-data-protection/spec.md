# local-data-protection Specification

## Purpose

Preserve recoverable deleted records, verified backup publication and remembered credentials after startup retry, with accurate recovery and erasure disclosures. Other milestone-1 protection and physical native acceptance remain active in build-offline-journal.

Sources: README_THROUGH_THE_DAYS.md §§10–12; D-006–D-009; docs/backup-format.md. Only software-verified behavior is synchronized here; docs/journal-reliability.md records the retry and disclosure evidence.

## Requirements

### Requirement: Thirty-day recoverable trash

The system SHALL retain deleted entries in local trash for 30 days, permit restoration during retention, and remove expired retained journal data while active or at the next launch. Explicit permanent deletion SHALL also be available.

#### Scenario: Accidental deletion

- **WHEN** the person restores a deleted entry within 30 days and its slot is free
- **THEN** the complete entry and its answers return to the active journal.

#### Scenario: Retention expires

- **WHEN** a trashed entry has passed its 30-day retention period and the application is active or next launches
- **THEN** the entry and its related retained live-journal data are removed, ordinary restoration is unavailable, and older independent backups remain subject to their separate policy.

#### Scenario: Occupied restore slot

- **WHEN** restoration targets an occupied journal date/slot
- **THEN** the system reports the conflict without overwriting or purging either record.

#### Scenario: Explicit permanent deletion

- **WHEN** the person explicitly confirms permanent deletion of a trashed entry
- **THEN** the entry is removed from the application's retained journal records and the app explains that earlier backups may still contain it.

#### Scenario: Permanent deletion during a pending restore

- **WHEN** the person has asked to restore a trashed entry and that restore is still waiting, for example behind a backup
- **THEN** permanent deletion of that entry is unavailable until the restore finishes, so an entry the restore brings back is neither removed nor reported as permanently deleted.

#### Scenario: Entry already out of the trash

- **WHEN** a restore or a confirmed permanent deletion reaches an entry that was restored, permanently deleted or purged after the trash was listed
- **THEN** the app says that the entry is no longer in the trash, never reports a permanent deletion that did not happen, reloads the trash, closes any confirmation for an entry no longer listed, and leaves a restored entry in the journal.

#### Scenario: Deleted text leaves the live journal files

- **WHEN** a confirmed permanent deletion or an expiry purge removes a trashed entry
- **THEN** the live journal files in the application data folder no longer contain the entry's text once the removal completes, without waiting for the application to quit, and a launch after an interrupted session removes any of that text that remained.

#### Scenario: Stored time zone unknown to the interface

- **WHEN** the saved IANA time zone is unavailable in the interface's Intl data
- **THEN** Trash still shows kept-until dates using UTC as a display fallback and restores the original entry without changing its stored date, zone, answers or retention instant.

### Requirement: Managed backup publication

The system SHALL durably register a verified backup's final name and digest before publishing that name. Interrupted or failed publication SHALL preserve earlier backups and leave no unregistered published backup. Verification SHALL distinguish unavailable storage from invalid encrypted content.

#### Scenario: Interrupted after publication

- **WHEN** the process stops immediately after the verified temporary backup receives its final name
- **THEN** the durable registry already identifies that file and the next listing and retention pass manage it without reporting the interrupted operation as a successful daily backup.

#### Scenario: Interrupted before publication

- **WHEN** the process stops after registration but before the final rename
- **THEN** listing skips the missing final file, a later retention pass forgets its reservation and temporary cleanup removes only the managed incomplete file.

#### Scenario: Refused or colliding final name

- **WHEN** the final rename fails or finds a file already using its name
- **THEN** the earlier file is unchanged, no unpublished backup is listed, and the unused reservation is rolled back or later forgotten without deleting unregistered files.

#### Scenario: Storage disappears during verification

- **WHEN** the verification read cannot access its file or drive
- **THEN** the operation reports the backup-folder cause rather than corrupt-backup validation, records no success and leaves earlier backups untouched.

#### Scenario: Invalid encrypted bytes

- **WHEN** verification reads damaged, truncated or mismatched encrypted content
- **THEN** it reports backup validation rather than a folder outage and never publishes or prunes from that failed attempt.

### Requirement: Remembered backup credentials after startup retry

Retrying startup after another owner releases the journal SHALL recover an opted-in remembered backup passphrase through the normal protected credential boundary. Successful recovery SHALL enable eligible backup and protected-upgrade work without requesting the same passphrase again. Waiting for credentials SHALL not block an already open journal, and a late read SHALL not replace newer or forgotten credentials.

#### Scenario: Current journal owner releases its lock

- **WHEN** a second copy initially cannot own the folder, the owner exits, and startup retry finds a current journal with a valid remembered passphrase
- **THEN** the retry makes that passphrase available for a successful eligible daily backup without journal content or secrets in diagnostics.

#### Scenario: Previous journal needs protected upgrade

- **WHEN** startup retry gains ownership of a supported older journal whose remembered passphrase can be recovered
- **THEN** a verified encrypted pre-upgrade backup precedes migration and the journal becomes ready without an unnecessary passphrase prompt.

#### Scenario: Credential read races with a newer choice

- **WHEN** the person replaces or forgets the backup passphrase while a retry credential read is pending
- **THEN** the late read cannot overwrite that choice, and an already open journal can continue saving while the read waits.

### Requirement: Complete recovery and erasure disclosure

Restore and erasure confirmations SHALL describe the owned journal inventory, including CBT/ACT worksheets, guided exercises, plans, practice paths, histories and trash. Restore SHALL explain safety backups for journals containing any such records. Erasure SHALL identify local settings, request records and keys for Claude, OpenAI and OpenRouter, accurately report partial key-removal failure and distinguish independently retained encrypted backups.

#### Scenario: Exercise-only journal restore

- **WHEN** restore is considered for a journal containing CBT/ACT content but no entry
- **THEN** its confirmation describes replacement of those records and the required safety backup rather than implying an empty journal.

#### Scenario: All-data erasure

- **WHEN** the person reviews erasure or one or more provider keys cannot be removed
- **THEN** the interface includes all delivered journal and provider data, names the remaining key-removal problem without claiming complete removal, and describes the separate backup lifecycle.
