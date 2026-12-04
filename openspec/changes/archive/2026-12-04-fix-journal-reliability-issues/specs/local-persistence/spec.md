# Schema validation reliability delta

## ADDED Requirements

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
