# ai-providers Specification

## Purpose

Let the person connect an AI provider with their own API key and choose a tested model, without making any journal feature depend on it.

Sources: D-018–D-021 and README_THROUGH_THE_DAYS.md §18.5. Claude, OpenAI and OpenRouter correction workflows have synthetic verification. None has a passing live correction run. OpenAI interpretation uses separate evidence.

## Requirements

### Requirement: Off until the person connects a provider

The system SHALL offer no AI action without a saved provider key and an available tested model, and SHALL keep existing writing, check-ins, reading and backups usable offline without one.

#### Scenario: No provider connected

- **WHEN** no provider key is saved
- **THEN** no AI action is offered and existing journal features remain usable offline.

#### Scenario: Key removed

- **WHEN** the person removes the saved key
- **THEN** its key leaves Keychain and that provider's actions become unavailable without changing other connections or journal content.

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

Settings SHALL allow independent Claude, OpenAI and OpenRouter connections with separate keys and model checks. The system SHALL require no local model.

#### Scenario: Key without a tested correction model

- **WHEN** a person saves an accepted OpenRouter key and no available model has passed its current correction cases
- **THEN** Settings offers key management, no OpenRouter correction action becomes available and the other providers keep their existing status.

### Requirement: Evaluated OpenRouter corrections

The system SHALL offer OpenRouter only for corrections and only for an available permanent model identifier with structured output support and complete passing evidence for the current route, prompt, schema, cases and output budget. It SHALL restrict each send to the displayed model provider and disable fallbacks.

#### Scenario: Connect a tested route

- **WHEN** the person saves a new OpenRouter key
- **THEN** the app checks the key's model catalogue without journal content and preselects the first eligible model in identifier order if there is no previous selection.

#### Scenario: Missing evidence or changed route

- **WHEN** the latest matching evaluation has a failed or missing case, or the only passing result uses different routing options
- **THEN** Settings excludes the model and the app sends no correction text to it.

#### Scenario: Model lost after restart

- **WHEN** a key check before the first request no longer lists the selected permanent model
- **THEN** the app sends no writing and asks the person to choose again.

#### Scenario: Ineligible reply

- **WHEN** the reply identifies a different provider or model, contains an unexpected tool call or ends before completion
- **THEN** the app offers no correction, leaves the original field intact and makes no second request.

### Requirement: Tested model choice with a default

Settings SHALL offer only models available to the key with passing evaluation evidence for the requested use. It SHALL preselect Claude Opus 5.5 or the OpenAI small snapshot for corrections only when independently eligible and no previous choice exists.

#### Scenario: Default model

- **WHEN** the person connects Claude and Claude Opus 5.5 is both tested and available to the key
- **THEN** it is selected and any other tested model available to the key can be chosen instead.

#### Scenario: Untested model

- **WHEN** the provider offers a model the app has not evaluated
- **THEN** Settings does not offer it.

#### Scenario: No evaluated model

- **WHEN** the person connects Claude but no model has passed the current evaluation
- **THEN** Claude offers no correction model and the saved key can still be checked, replaced or removed.

#### Scenario: Chosen model no longer available

- **WHEN** a new key check no longer lists the chosen model
- **THEN** the affected use stays unavailable and Settings asks the person to choose another tested model.

### Requirement: Checking a key without journal content

When the person saves a key, the system SHALL check it without journal content and report a rejected key without enabling AI actions. An unsuccessful check SHALL remain retryable through Check again or a later explicitly consented request, without an automatic retry or model change.

#### Scenario: Invalid key

- **WHEN** the provider rejects the saved key
- **THEN** Settings says the key was not accepted, AI actions stay unavailable and nothing from the journal was sent.

#### Scenario: Provider unreachable during the check

- **WHEN** the check cannot reach the provider
- **THEN** Settings says the key could not be checked yet and offers Check again.

#### Scenario: First correction request of a session

- **WHEN** the person consents to the first correction request after opening the app
- **THEN** the saved key and model availability are checked again without journal content, and a rejected key, unavailable model or failed check stops the correction request.

#### Scenario: Explicit request after an unsuccessful manual check

- **WHEN** a previously accepted key cannot be checked manually because the provider is unreachable, and the person later consents to CBT assistance or journal analysis
- **THEN** the app checks that key again without journal content and sends the selected content only after acceptance and model validation; no automatic retry or alternative model is used.

### Requirement: Requests only to the chosen provider

The system SHALL send provider requests only from the native app over HTTPS to the chosen provider's API host. Cancellation SHALL stop unsent stages of the consented operation, including Keychain waits, key checks and gaps before content transmission, without changing journal content; late answers SHALL not be applied. Failures SHALL report the actual outcome without naming another provider.

#### Scenario: Interface reaching a provider

- **WHEN** interface code tries to contact a provider host directly
- **THEN** the request is blocked and the saved key is never available to it.

#### Scenario: Cancelled check

- **WHEN** the person cancels a key check in progress
- **THEN** its late answer is discarded and journal content is unchanged.

#### Scenario: Cancelled correction request

- **WHEN** the person cancels a correction request in progress
- **THEN** no result is applied and a late answer is discarded.

#### Scenario: First request cancelled during its key check

- **WHEN** a correction or CBT request uses previously accepted settings after relaunch and the person cancels during its initial model check
- **THEN** the operation reports cancellation, sends no subsequent content request and applies no late answer, even though the saved key check previously said Accepted.

#### Scenario: Cancellation between request stages

- **WHEN** the person cancels after the key check finishes but before the consented content request starts
- **THEN** that content request does not start and a future freshly consented operation remains available.

#### Scenario: Cancellation while Keychain waits

- **WHEN** the person cancels a consented request while its saved key is waiting on Keychain
- **THEN** completing the Keychain read starts no key check or content request for the cancelled operation.

#### Scenario: Failure wording matches the selected surface

- **WHEN** an OpenAI CBT or journal-analysis request is unreachable, times out, rejects the key, refuses or returns invalid output
- **THEN** the English failure reports that actual outcome using provider-neutral wording, never names Claude as the failed recipient and does not describe an analysis result as a writing correction.

### Requirement: Device-local technical request records

The system SHALL keep only technical request metadata outside the journal on this Mac, neither back it up nor restore it, retain at most the latest 500 request records, and remove the records when app data is erased.

#### Scenario: Correction request recorded

- **WHEN** a correction request completes, fails or is refused
- **THEN** its record contains its surface, provider, model, prompt version, times, outcome and correction counts, without the key, journal text or provider answer.

#### Scenario: Backup and erasure

- **WHEN** the person backs up the journal and later erases app data
- **THEN** the backup contains no request records and app data erasure removes the local records.

### Requirement: Surface-specific OpenAI connection

The system SHALL use one OpenAI Keychain connection and independent model choices for worksheet prompts and writing corrections. Only an available model passing that use's current evaluation SHALL be offered. Both uses SHALL share the native request boundary, cancellation and device-local metadata policy.

#### Scenario: Connect OpenAI for CBT

- **WHEN** the person saves an OpenAI key and the evaluated small snapshot is available to it
- **THEN** Settings selects that snapshot for CBT while writing corrections keep their own provider and evaluation gates.

#### Scenario: Remove one provider

- **WHEN** the person removes an OpenAI key
- **THEN** that connection is disabled, its key leaves Keychain and the separate Claude connection is unchanged.

#### Scenario: OpenAI corrections have independent model evidence

- **WHEN** an OpenAI model passed CBT or analysis cases but has no passing correction evaluation for the current correction prompt and cases
- **THEN** its OpenAI connection remains usable for its evaluated surfaces but no OpenAI correction action is offered or sent.

#### Scenario: Choose an evaluated correction model

- **WHEN** the person chooses an available OpenAI model that passed the independent correction cases
- **THEN** that model can serve corrections through the existing OpenAI connection, without granting CBT, ACT, topic or question permissions to a model that did not pass those surfaces' cases.

#### Scenario: OpenAI correction routing and cancellation

- **WHEN** the person consents to an OpenAI correction request and subsequently cancels, removes the key or changes the model
- **THEN** only the OpenAI request coordinator is cancelled, no late correction is applied, and there is no retry or fallback to Claude.

#### Scenario: Outdated OpenAI evaluation

- **WHEN** a result is for a different provider, surface, prompt, schema, case version, reasoning effort or output limit, or the latest matching run lacks any passing verdict
- **THEN** the app cannot use that result to enable OpenAI corrections, even if a different task passed.

#### Scenario: CBT request metadata

- **WHEN** a CBT request completes, fails, is refused or is cancelled
- **THEN** device-local metadata names its surface, provider, model, prompt version, times and outcome without retaining its answer or response; journal backups contain no request records.

### Requirement: Independent journal-analysis gate

The OpenAI connection SHALL enable journal-led CBT analysis only for an available model snapshot with passing evidence for that surface's exact prompt and schema versions. Passing existing one-answer cases SHALL not enable it. Selection SHALL reuse the provider's Keychain/native boundary, preserve other surface gates and offer no untested fallback.

#### Scenario: Only one-answer evidence exists

- **WHEN** a connected model has passing one-answer CBT cases but no journal-analysis evidence
- **THEN** existing answer assistance remains available and journal analysis stays unavailable with an explanatory state.

#### Scenario: Surface version changes

- **WHEN** the analysis model, instructions or schema version changes
- **THEN** journal analysis stays disabled until that combination passes its synthetic behavioural cases, including evidence/recurrence, uncertainty, justified agreement, counterexamples, self-correction, multilingual citations, instructions in sources and acute support.

#### Scenario: Analysis request metadata

- **WHEN** an analysis succeeds, fails, is cancelled or is refused
- **THEN** its device-local record identifies the journal-analysis surface and model/prompt/schema versions without texts, dates, source identities, quotes, hypotheses or private responses, and journal backups contain no request record.

#### Scenario: New surface uses existing connection

- **WHEN** a tested journal-analysis surface is enabled for the person's connected OpenAI model
- **THEN** it uses the existing OpenAI key without copying it into another store and leaves Claude corrections and one-answer CBT permissions unchanged.

### Requirement: Accurate AI surface and retention disclosures

Privacy and provider settings SHALL distinguish the three correction connections, OpenAI one-answer assistance and explicitly selected journal CBT/ACT analysis, with exact consent and independent model checks. They SHALL distinguish temporary unsaved replies from explicitly saved prompts and approved analysis retained with journal records/history and backups, including the delivered clearing and deletion controls and independent backup retention.

#### Scenario: Settings and privacy reviewed

- **WHEN** the person reviews provider settings or Privacy
- **THEN** the descriptions identify all three providers and their bounded input scopes, do not promise an unevaluated surface, and explain that no automatic journal send occurs.

#### Scenario: Temporary and saved content

- **WHEN** the person reads how AI content is retained
- **THEN** unsaved replies are described as temporary, saved material as journal content with applicable history and encrypted-backup retention, and clearing or deletion is not described as changing earlier independent backups.

#### Scenario: Delivered trash inventory

- **WHEN** the person reviews journal privacy and deletion
- **THEN** thirty-day trash is described for entries and delivered CBT/ACT records rather than entries alone, with permanent deletion and independently retained backups distinguished.
