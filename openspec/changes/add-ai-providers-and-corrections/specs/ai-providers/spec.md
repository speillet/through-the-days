# ai-providers

## Purpose

Let the person connect an AI provider with their own API key and choose a tested model, without making any journal feature depend on it.

Sources: D-018 (29 November 2026); README_THROUGH_THE_DAYS.md §18.5. Every request also follows llm-assistance: per-request consent, validation, untrusted content and metadata-only retention.

## ADDED Requirements

### Requirement: Off until the person connects a provider

The system SHALL offer no AI action until the person saves a key for a supported provider, and SHALL keep writing, check-ins, reading, backups and manual worksheets fully usable without one.

#### Scenario: No provider connected

- **WHEN** no provider key is saved
- **THEN** no AI action is offered and every journal feature works offline as before.

#### Scenario: Key removed

- **WHEN** the person removes the saved key
- **THEN** the key is deleted from Keychain, AI actions become unavailable, and journal content is unchanged.

### Requirement: Keys only in Keychain

The system SHALL store a provider key only in macOS Keychain, and SHALL never write it to the journal, backups, exports, logs, request records or the interface once it is saved.

#### Scenario: Backup after saving a key

- **WHEN** the person saves a key and a backup runs
- **THEN** neither the backup nor the journal contains any part of the key.

#### Scenario: Restore on another Mac

- **WHEN** a backup is restored on a Mac where no key was saved
- **THEN** AI actions stay unavailable until the person saves a key on that Mac.

#### Scenario: Saved key in Settings

- **WHEN** Settings shows a provider with a saved key
- **THEN** it says that a key is saved without showing any of its characters, and offers to replace or remove it.

### Requirement: Supported providers

The system SHALL allow the person to connect Claude first, followed by OpenAI and OpenRouter when their adapters are delivered. It SHALL offer AI actions only with an available model that passed the app's evaluation cases, and SHALL neither require nor run a local model.

#### Scenario: Provider not yet evaluated

- **WHEN** the OpenAI adapter has not yet been delivered and evaluated
- **THEN** Settings does not offer OpenAI, and Claude remains available.

### Requirement: Tested model choice with a default

For the connected provider, Settings SHALL offer only models that are available to the key and passed the app's evaluation cases for each surface that uses them, and SHALL preselect the provider's default: Claude Opus 5.5 for Claude.

#### Scenario: Default model

- **WHEN** the person connects Claude and Claude Opus 5.5 is both tested and available to the key
- **THEN** Claude Opus 5.5 is selected, and any other tested model available to the key can be chosen instead.

#### Scenario: No evaluated model

- **WHEN** the person connects Claude but no model has passed the current evaluation
- **THEN** Settings offers no model and no AI action becomes available, while the saved key can still be checked, replaced or removed.

#### Scenario: Untested model

- **WHEN** the provider offers a model the app has not evaluated
- **THEN** Settings does not offer it.

#### Scenario: Chosen model no longer available

- **WHEN** the chosen model is no longer available to the key
- **THEN** no request is sent, and the person is asked to choose another tested model.

### Requirement: Checking a key without journal content

When the person saves a key, the system SHALL check it with a request that carries no journal content, and SHALL report an invalid or unauthorised key without enabling AI actions.

#### Scenario: Invalid key

- **WHEN** the provider rejects the saved key
- **THEN** Settings says the key was not accepted, AI actions stay unavailable, and nothing from the journal was sent.

#### Scenario: Provider unreachable during the check

- **WHEN** the check cannot reach the provider
- **THEN** Settings says the key could not be checked yet, and the check runs again before the first request.

### Requirement: Requests only to the chosen provider

The system SHALL send AI requests only from the native app, over HTTPS, to the chosen provider's API host, never from the interface, and SHALL let the person cancel a request without any change to the journal.

#### Scenario: Interface reaching a provider

- **WHEN** interface code tries to contact a provider host directly
- **THEN** the request is blocked and the key is never available to it.

#### Scenario: Cancelled request

- **WHEN** the person cancels a request that is in progress
- **THEN** no result is applied, and the text and answers stay as they were.

### Requirement: Device-local technical request records

The system SHALL keep only technical request metadata outside the journal on this Mac, neither back it up nor restore it, retain at most the latest 500 request records, and remove the records when app data is erased (D-021).

#### Scenario: Correction request recorded

- **WHEN** a correction request completes, fails or is refused
- **THEN** its record contains its surface, provider, model, prompt version, times, outcome and correction counts, without the key, journal text or provider answer.

#### Scenario: Backup and erasure

- **WHEN** the person backs up the journal and later erases app data
- **THEN** the backup contains no request records and app data erasure removes the local records.

### Requirement: Surface-specific OpenAI connection

The system SHALL offer a separate OpenAI Keychain connection and tested model choice for CBT prompt selection, using the existing native request boundary, cancellation and device-local metadata policy. Passing CBT cases SHALL not enable OpenAI writing corrections or another provider. The small default snapshot SHALL be offered only when available to the key and evaluated for the current CBT prompt version.

#### Scenario: Connect OpenAI for CBT

- **WHEN** the person saves an OpenAI key and the evaluated small snapshot is available to it
- **THEN** Settings selects that snapshot for CBT while writing corrections keep their own provider and evaluation gates.

#### Scenario: Remove one provider

- **WHEN** the person removes an OpenAI key
- **THEN** that connection is disabled, its key leaves Keychain and the separate Claude connection is unchanged.

#### Scenario: CBT request metadata

- **WHEN** a CBT request completes, fails, is refused or is cancelled
- **THEN** device-local metadata names its surface, provider, model, prompt version, times and outcome without retaining its answer or response; journal backups contain no request records.
