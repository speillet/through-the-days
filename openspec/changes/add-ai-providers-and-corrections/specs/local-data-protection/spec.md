# local-data-protection

## MODIFIED Requirements

### Requirement: Complete recovery and erasure disclosure

Restore and erasure confirmations SHALL describe the owned journal inventory, including CBT/ACT worksheets, guided exercises, plans, practice paths, histories and trash. Restore SHALL explain safety backups for journals containing any such records. Erasure SHALL identify local settings, request records and keys for Claude, OpenAI and OpenRouter, accurately report partial key-removal failure and distinguish independently retained encrypted backups.

#### Scenario: Exercise-only journal restore

- **WHEN** restore is considered for a journal containing CBT/ACT content but no entry
- **THEN** its confirmation describes replacement of those records and the required safety backup rather than implying an empty journal.

#### Scenario: All-data erasure

- **WHEN** the person reviews erasure or one or more provider keys cannot be removed
- **THEN** the interface includes all delivered journal and provider data, names the remaining key-removal problem without claiming complete removal, and describes the separate backup lifecycle.
