# Recovery reliability delta

## ADDED Requirements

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

Restore and erasure confirmations SHALL describe the owned journal inventory, including CBT/ACT worksheets, guided exercises, plans, practice paths, histories and trash. Restore SHALL explain safety backups for journals containing any such records. Erasure SHALL identify both providers' local settings, logs and keys, accurately report partial key-removal failure and distinguish independently retained encrypted backups.

#### Scenario: Exercise-only journal restore

- **WHEN** restore is considered for a journal containing CBT/ACT content but no entry
- **THEN** its confirmation describes replacement of those records and the required safety backup rather than implying an empty journal.

#### Scenario: All-data erasure

- **WHEN** the person reviews erasure or one or more provider keys cannot be removed
- **THEN** the interface includes all delivered journal and provider data, names the remaining key-removal problem without claiming complete removal, and describes the separate backup lifecycle.
