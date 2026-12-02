# desktop-shell Specification

## Purpose

Protect each native data folder with one synchronous owner and keep release window activation separate. Other workspace and physical macOS acceptance requirements remain active in build-offline-journal.

Sources: README_THROUGH_THE_DAYS.md §§1, 10–12; D-016; build-offline-journal software ownership and two-process tests. This subset does not close native release-activation acceptance.

## Requirements

### Requirement: One running copy

Every build SHALL synchronously hold an exclusive data-folder lock before backup settings, journal, cleanup or recovery work until its journal connection is closed. A blocked copy SHALL change no journal, backup settings or AI files. The lock SHALL survive erasure/restore. Release activation SHALL bring the existing window forward when handover succeeds; failed handover SHALL never bypass ownership.

#### Scenario: Second launch while open

- **WHEN** the person launches the app again while its window is open and release activation succeeds
- **THEN** the open window comes forward with its writing intact, no second journal opens, and the second launch leaves the journal, its backups and the backup settings untouched.

#### Scenario: Shared activation socket unavailable

- **WHEN** another account owns the activation socket, handover fails or two launches race on the same data folder
- **THEN** only the process that synchronously claims that folder's exclusive lock can load its settings or open/recover the journal; the denied copy reports ownership and leaves pending files and independent AI data untouched.

#### Scenario: Erasure or restore keeps ownership

- **WHEN** the owning copy erases its application data or replaces its journal from a backup
- **THEN** its held lock and lock-file identity remain in place and another copy cannot enter during replacement or cleanup.

#### Scenario: Owner exits and separate folders

- **WHEN** the owner has closed its journal and exited, or a development copy opens a distinct isolated data folder
- **THEN** a later owner can claim the released folder and distinct folders operate independently; a lock error never starts an unguarded journal.
