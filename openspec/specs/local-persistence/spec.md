# local-persistence Specification

## Purpose

Keep acknowledged journal revisions durable across restarts and failures while preserving coherent entry and reflection data.

Sources: README_THROUGH_THE_DAYS.md §§10–12, 19.3, 20 cases 3, 9, 12–13; durability is an engineering clarification.

## Requirements

### Requirement: Atomic acknowledged revisions

The system SHALL acknowledge a saved entry revision only after its writing and structured answers commit together, without exposing a partially saved revision.

#### Scenario: Interrupted transaction

- **WHEN** a failure interrupts saving writing together with check-in answers
- **THEN** reopening exposes the previous coherent revision rather than a mixture of versions.

#### Scenario: Crash after saved acknowledgment

- **WHEN** the app terminates after reporting Saved
- **THEN** reopening restores the exact acknowledged writing and answers.

### Requirement: Progressive autosave and errors

The system SHALL progressively save from the first interaction, distinguish pending, saved, and failed states, and retain unsaved input for retry when persistence fails.

#### Scenario: Resume writing after an autosave

- **WHEN** the person pauses long enough for an autosave, continues writing in the same entry, and the app acknowledges the final edit
- **THEN** reopening the journal restores the complete entry with the text written before and after the pause.

#### Scenario: Disk or lock failure

- **WHEN** a save fails while the person is writing
- **THEN** the interface shows an English failure state, retains the current input, and offers retry without reporting Saved.

#### Scenario: Retry from the failure notice

- **WHEN** the person chooses Try again in the save failure notice
- **THEN** the notice stays, with Try again busy and keeping keyboard focus, until the journal answers; a repeated failure leaves the focus there, and once the entry is saved the notice goes and focus returns to the writing with the caret where it was.

#### Scenario: Partial reflection restart

- **WHEN** a partially answered check-in is acknowledged and the app is closed
- **THEN** the same partial answers are restored without requiring completion.

#### Scenario: Pending save during supported quit

- **WHEN** a supported app-quit request is waiting for a save or cannot obtain a renderer flush acknowledgement
- **THEN** the app remains open with unacknowledged input available for retry; a timeout or event failure does not authorise exit.

#### Scenario: Leaving an entry whose save failed

- **WHEN** the person chooses another view, Today again, or another date or slot while the open entry's save has failed or is still running
- **THEN** the view changes only once the entry is acknowledged; a failed save keeps the entry open with its failure notice and an English notice that it stays open until it is saved, and a save that can never succeed keeps it open with the offer to reload the saved version.

#### Scenario: Refused close, quit, restore or erasure opens the unsaved input

- **WHEN** closing the window, quitting, restoring a backup or erasing app data is refused because input still cannot be saved after a flush, for example an entry left behind by a view that failed
- **THEN** the app shows that input with its failure, Today on its date and slot or Weekly Review on its week, with an English notice saying why the action did not proceed, rather than asking to wait for Saved.

#### Scenario: Insights choice during a failed save

- **WHEN** an entry's save has failed and, before its retry, the person changes that entry's Include in insights and timelines choice in a reading view, reached after Today failed while showing the entry
- **THEN** the choice is saved together with the unsaved input, or withdrawn if that save fails too, so the retry needs no reload that would discard the input.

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

### Requirement: Local authority

The system SHALL keep the authoritative journal in the dedicated application-data location and SHALL operate without Python, internet connectivity, or an LLM.

#### Scenario: Offline restart

- **WHEN** the app restarts offline with no Python or model installed
- **THEN** saved entries can be read, edited, and saved using the same local authority.

### Requirement: Complete version-specific journal structure

The system SHALL reject a journal missing any required table for its declared supported version before exposing it as ready or migration-required. Refusal SHALL leave the database unchanged and SHALL not attempt migration or publish a pre-upgrade backup of an unsupported structure. Validation SHALL include the practice tables introduced in version 5 and guided-exercise and identity-ledger tables introduced in version 7.

#### Scenario: Missing practice table in a previous journal

- **WHEN** a schema-5 or schema-6 journal lacks one required practice table and is opened or offered for migration
- **THEN** it is reported as unsupported before writes, its database bytes remain unchanged and no migration backup is published.

#### Scenario: Missing guided or ledger table in a current journal

- **WHEN** a schema-7 journal lacks one required guided-exercise or identity-ledger table and is opened or offered for migration
- **THEN** it is reported as unsupported before writes, with no editable ready journal or later missing-table failure and unchanged database bytes.

#### Scenario: Complete supported journal

- **WHEN** the declared version has all required tables
- **THEN** the existing ready or protected-migration path remains available without increasing the schema version.
