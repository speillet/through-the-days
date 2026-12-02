# local-data-protection

## Purpose

Give the person deliberate deletion and recoverable local backups with accurate explanations of how private records are protected.

Sources: README_THROUGH_THE_DAYS.md §§10.3, 12, 13 phase 6, 19.3, 20 case 12; D-003–D-007.

## ADDED Requirements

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

### Requirement: Accurate live-store protection

The application SHALL describe its MVP live journal as protected by macOS session/disk controls, without claiming application-level SQLite encryption or assuming FileVault is enabled.

#### Scenario: Protection information

- **WHEN** the person opens privacy information
- **THEN** it states the live-store protection model and distinguishes it from encrypted backups.

### Requirement: Encrypted local backups before real use

The system SHALL provide encrypted local backups and a tested restore path before real personal use, keeping backup contents outside the repository and avoiding automatic remote upload.

#### Scenario: Backup created

- **WHEN** the person creates a backup from synthetic journal data
- **THEN** the result is encrypted, identifies its backup format/version, and contains no unencrypted journal payload alongside it.

#### Scenario: Interrupted backup write

- **WHEN** backup creation is interrupted
- **THEN** a previously valid backup remains available and an incomplete artifact is not reported as a successful backup.

#### Scenario: Backup folder that others can write to

- **WHEN** someone else who can write to the backup folder replaces its list of backups with a symbolic link, a named pipe, a device or a file larger than 1 MiB
- **THEN** backing up to that folder and listing its backups fail at once with an explanation that the list is damaged, nothing is read through that file or deleted, and journal writing remains available.

#### Scenario: Impossible backup time

- **WHEN** the folder's list of backups records a backup made before 1970 or after the year 9999
- **THEN** that backup is neither listed nor offered for restore, pruning forgets it without deleting its file and still keeps the 30 latest backups, and the backup settings remain usable.

#### Scenario: Display preferences this version cannot read

- **WHEN** the journal's stored display preferences cannot be read, for example because a newer version saved them, and the app backs up the journal, including the safety backup before a restore and the backup before an upgrade
- **THEN** the backup succeeds and keeps those preferences exactly as stored, and restoring it brings them back unchanged.

### Requirement: Safe restore

The system SHALL validate a backup before making it active and SHALL preserve the current journal when the backup cannot be reached, decrypted or validated, or when the safety backup of a readable journal fails. When a backup folder and the session passphrase are available and the current journal holds entries, trash, weekly notes or milestones, the system SHALL publish a safety backup of it before replacing it, and SHALL skip it only if the journal cannot be read and the person confirms it.

#### Scenario: Backup replaced before it is copied

- **WHEN** someone else who can write to the backup folder replaces a listed backup with a symbolic link, a named pipe, a device or a file that keeps growing past the largest backup that can be restored
- **THEN** the restore fails at once without filling the disk, leaves no copy behind, and the current journal remains intact.

#### Scenario: Wrong credential or corrupt backup

- **WHEN** the person attempts to restore a backup that cannot be decrypted or validated
- **THEN** restore fails clearly and the current journal remains intact.

#### Scenario: Backup no longer reachable

- **WHEN** the person restores a backup whose drive was disconnected, or whose file was moved, after it was chosen
- **THEN** restore fails with an explanation that the backup is unavailable, without asking to check the passphrase, and the current journal remains intact.

#### Scenario: Safety backup fails

- **WHEN** the safety backup made before replacing a readable journal fails, for example because the backup drive was disconnected
- **THEN** the restore is cancelled with an explanation of that cause, no confirmation can replace the journal without that safety backup, and the current journal remains intact.

#### Scenario: Unreadable current journal

- **WHEN** the current journal cannot be read to make its safety backup
- **THEN** the restore replaces it only after the person explicitly confirms restoring without a safety backup.

#### Scenario: Weekly notes or a milestone without any entry

- **WHEN** a backup folder and the session passphrase are available and the current journal holds no entry, active or in the trash, but weekly notes or a milestone written since the last backup
- **THEN** a safety backup that brings those notes or that milestone back is published before the journal is replaced, and the restore reports it; a journal whose only reading record is a generated weekly summary is replaced without one.

#### Scenario: Clean restore

- **WHEN** a valid synthetic backup is restored to a clean destination
- **THEN** entries, dates, slots, and structured answers match the backed-up revision.

#### Scenario: Interrupted restore

- **WHEN** the application quits, crashes or loses power before a restore completes, including a restore that replaces a journal that could not be opened
- **THEN** the next launch opens either the unchanged current journal or the complete restored journal, never an empty or partially restored one, and no journal file that the restore set aside is deleted.

### Requirement: Portable backup recovery

Backups SHALL be recoverable on another Mac with a dedicated backup passphrase and SHALL offer optional passphrase storage in macOS Keychain without requiring it. A Keychain or backup-settings failure SHALL NOT undo a passphrase change; after a change in Settings or the backup banner, the app SHALL say what was not kept. A remembered passphrase read at launch SHALL NOT hold up or override a passphrase change, and the app SHALL say when a due backup or opening the journal waits for that read.

#### Scenario: New Mac restoration

- **WHEN** the person supplies a valid backup and its passphrase on a clean supported Mac
- **THEN** restoration succeeds without depending on a secret stored only on the original Mac.

#### Scenario: Keychain storage declined

- **WHEN** the person declines to remember the backup passphrase
- **THEN** the passphrase is not retained for future sessions and journal writing remains available.

#### Scenario: Keychain refuses a passphrase change

- **WHEN** macOS Keychain refuses to store or remove the backup passphrase while the person sets, changes or forgets it in Settings or from the backup banner
- **THEN** the change still applies to the current session, a due backup proceeds with a newly entered passphrase, and the app says what Keychain did not do: the passphrase was not remembered, one remembered before may remain in Keychain, or both, with how to delete one that may remain.

#### Scenario: Backup settings cannot be saved after a passphrase change

- **WHEN** the backup settings of this Mac cannot be saved, for example because its startup disk is full, while the person sets, changes or forgets the backup passphrase in Settings, from the backup banner or on the protected-upgrade screen
- **THEN** the change still applies to the current session, a due backup or the upgrade proceeds with a newly entered passphrase, no backup failure is reported, and in Settings or the banner the app says when the next launch may follow the earlier Keychain choice: asking again for a passphrase remembered now, or using one that Keychain still holds, with how to delete it.

#### Scenario: Keychain prompt unanswered with the journal open

- **WHEN** a backup is due on an open journal while reading the remembered passphrase at launch waits for an answer to a macOS Keychain prompt, which may open behind the window
- **THEN** the backup banner says that the app waits for Keychain, journal writing remains available, a passphrase entered or forgotten meanwhile does not wait for that read, and the late answer never replaces it.

#### Scenario: Keychain prompt unanswered before a protected upgrade

- **WHEN** an existing journal needs its protected upgrade and the launch waits for an answer to a macOS Keychain prompt to read the remembered passphrase for the pre-migration backup
- **THEN** after a few seconds the opening screen says that the app waits for Keychain and that the backup and upgrade follow the answer, and the journal stays unchanged until then.

### Requirement: Protected secrets and logs

The system SHALL store configured API credentials using macOS Keychain and SHALL exclude private journal text, credentials, and private model payloads from default logs.

#### Scenario: Failure logging

- **WHEN** a private-data operation fails
- **THEN** diagnostics identify the operation without disclosing journal text or secrets.

### Requirement: Daily backups with launch catch-up

The system SHALL perform a daily encrypted local backup while active and catch up on the next launch after a missed day, without requiring an MVP background service or inventing historical snapshots. Journal writing and reading SHALL remain usable while a daily or explicit backup is made, however slowly the backup folder answers.

#### Scenario: App active on a new day

- **WHEN** the app is active on a civil date without a successful daily backup and the backup credential is available
- **THEN** it creates a consistent encrypted snapshot and records success only after completion.

#### Scenario: App was closed

- **WHEN** the person launches the app after a daily backup was missed
- **THEN** the app initiates a backup of the currently recoverable state without claiming to reconstruct missed days.

#### Scenario: Backup credential unavailable

- **WHEN** a due backup needs a passphrase that is not available
- **THEN** the app requests it and reports backup as pending while keeping journal writing usable.

#### Scenario: Backup attempt fails

- **WHEN** a due backup fails, for example because part of the journal cannot be read
- **THEN** the backup status reports the failure and its cause instead of staying due, and journal writing remains available.

#### Scenario: Writing during a backup

- **WHEN** a daily or explicit backup is being made, including while its folder is slow or stops answering
- **THEN** saving and reading entries continue without waiting for it, and the backup holds the journal as it was when the backup started.

#### Scenario: Settings changed during a backup

- **WHEN** the person chooses another backup folder, or changes or forgets the passphrase, while a backup is being made
- **THEN** the new settings are kept and that backup's result is not recorded for them, so today's backup is still due with the new settings.

### Requirement: Recoverable pre-migration backup

Before migrating an existing journal, the system SHALL create a consistent encrypted recoverable backup or pause migration with a clear recovery action; creating a fresh empty database SHALL not require a nonexistent prior snapshot.

#### Scenario: Upgrade needs a passphrase

- **WHEN** an existing journal needs migration and the backup credential is unavailable
- **THEN** migration waits for backup/recovery input without altering the prior database.

#### Scenario: Backup fails before migration

- **WHEN** the pre-migration backup cannot be completed or validated
- **THEN** the existing journal remains intact and no unprotected schema upgrade proceeds.

#### Scenario: Passphrase typed while Keychain answers late

- **WHEN** the person upgrades an existing journal with a newly typed passphrase while the launch is still reading the remembered passphrase from macOS Keychain
- **THEN** the pre-migration backup is encrypted with the typed passphrase, even when Keychain answers the launch's read first.

#### Scenario: Recovery after a failed upgrade

- **WHEN** an upgrade attempt fails, including when part of the existing journal cannot be read or validated so that every retry fails
- **THEN** the paused upgrade explains the failure, keeps the existing journal unchanged, and offers to restore a validated backup, which keeps the existing journal aside without deleting it, or to erase application data.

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
