# Expanded-vocabulary compatibility and recovery

## MODIFIED Requirements

### Requirement: Safe migrations

The system SHALL preserve journal content through versioned migrations, publish and verify a recoverable pre-upgrade backup before changing an existing journal, and leave the prior journal unchanged on failure. Before new emotion IDs can be saved, the journal SHALL declare a minimum reader version that makes incompatible older readers refuse it before writes.

#### Scenario: Upgrade fictional database

- **WHEN** a previous supported database version is opened
- **THEN** migration preserves its entries, dates, and structured answers.

#### Scenario: Upgrade from the version before reading

- **WHEN** a journal stored exactly as schema version 2 did, with an active entry, an entry in the trash and display preferences, is opened by a version that reads it as version 2 and upgrades it after its pre-migration backup
- **THEN** that backup holds the version-2 journal, the entries load as stored, the trashed entry keeps its deletion time, every display preference is kept, and every upgraded entry is included in insights, so Trends and Weekly Review count it.

#### Scenario: Migration failure

- **WHEN** a migration cannot complete
- **THEN** the app reports the failure and does not replace the existing journal with an empty database.

#### Scenario: Every supported vocabulary upgrade

- **WHEN** a synthetic journal from any supported schema version 1 through 5 is upgraded for the expanded vocabulary
- **THEN** a verified backup preserves its pre-upgrade version and content, all original emotion IDs and other supported records survive, and new IDs are accepted only after the minimum-reader barrier commits.

#### Scenario: Pre-upgrade backup cannot be protected

- **WHEN** the backup folder, passphrase, verification or registration prevents publishing the required pre-upgrade backup
- **THEN** the app reports the problem, retains the existing journal unchanged, and does not enable writes of expanded-vocabulary identifiers.

#### Scenario: Older reader meets the expanded journal

- **WHEN** a schema-5 reader that lacks the expanded vocabulary opens a journal declaring the schema-6 minimum-reader barrier
- **THEN** it refuses the newer journal before an editable journal or data write opens, preserving database bytes and WAL content; read-only SQLite inspection may create an empty WAL and transient shared-memory coordination metadata.

#### Scenario: Checkpointed newer journal remains untouched

- **WHEN** the schema-5 reader opens a closed, checkpointed non-WAL copy of the schema-6 journal
- **THEN** it refuses the newer journal with every file byte-identical.

#### Scenario: New and original IDs survive encrypted recovery

- **WHEN** a compatible build restores a verified backup containing active and trashed entries with original and expanded emotion IDs
- **THEN** those IDs, custom multilingual words, independent scores, authored writing, deletion times and remaining records are recovered together without substitution or loss.

#### Scenario: Unknown ID in a backup

- **WHEN** a backup contains an emotion ID outside the restoring build's supported vocabulary
- **THEN** validation refuses the restore and leaves the existing journal unchanged rather than erasing, relabelling or silently dropping the record.

#### Scenario: Explicit return to the prior reader

- **WHEN** the person elects to return to an older compatible build and restores the verified pre-upgrade backup through that build's recovery flow
- **THEN** its prior readable journal is recovered with the newer journal preserved aside, and post-upgrade records are not silently merged into the older vocabulary.

#### Scenario: Restore does not disguise reader compatibility

- **WHEN** the new build restores a pre-upgrade backup through its normal recovery flow
- **THEN** the restored journal uses that build's current compatibility version; the interface does not claim that this operation makes the live journal readable by an older build.
