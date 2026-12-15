# personal-memory Specification

## Purpose

Retrieve dated, authorised passages and chosen memory cards so the person can revisit what they actually recorded without invented history.

Sources: appendix INT-04/07/08 (§§6, 9–10, 13.4), README §§8, 15–16, 18.5 and D-017/D-040/D-042; shared product-guardrails and llm-assistance apply.

## Requirements

### Requirement: Verified dated evidence

Looking Back SHALL retrieve only currently authorised saved sources, verify each quoted span against its source revision, and show dated links, coverage, and a clear distinction between quotation and interpretation.

#### Scenario: Supported recollection

- **WHEN** a query finds relevant authorised passages
- **THEN** up to five relevant dated excerpts link to real sources and the summary distinguishes You wrote from an interpretation.

#### Scenario: No evidence

- **WHEN** no credible authorised source supports the requested recollection
- **THEN** the app states insufficient evidence without inventing dates, quotes, motives, actions, or improvement.

#### Scenario: Edited source

- **WHEN** a source's content no longer matches the retrieved revision
- **THEN** the app marks Source changed and refreshes or removes the excerpt rather than presenting it as current.

### Requirement: Local controllable memories

The person SHALL be able to explicitly pin, edit the title of, hide, or remove a local memory card, and remove its derived excerpts independently of the original journal.

#### Scenario: Remove a pinned memory

- **WHEN** the person deletes a memory card
- **THEN** the card and its derived cached text disappear while the original entry remains unchanged.

#### Scenario: Source excluded

- **WHEN** a pinned card's source is deleted, trashed, or excluded from insights
- **THEN** the old excerpt is not available through that card or retrieval, and no permanent external model memory is created.

### Requirement: Bounded local field retrieval

Local Looking Back SHALL search only permitted active journal fields in an explicit date range, using the documented literal-token method, original-language excerpts and half-open UTF-16 offsets. It SHALL show at most five matching field excerpts with actual coverage, refuse oversized requests and keep other source types unavailable until separately delivered.

#### Scenario: Multilingual original source

- **WHEN** a literal query matches an accented Latin word or supported unspaced script
- **THEN** the excerpt preserves the exact original characters and resolves to its saved field and revision.

#### Scenario: Invalid request

- **WHEN** a query exceeds 256 UTF-8 bytes or the inclusive date range exceeds 36,600 days
- **THEN** retrieval is refused without silently truncating the request.

#### Scenario: Oversized source scope

- **WHEN** a selected period contains more than 4,096 permitted nonblank fields or 8 MiB of their UTF-8 text
- **THEN** retrieval asks for a smaller scope instead of searching a silent partial sample.

#### Scenario: Long field

- **WHEN** a matching field contains more text than one excerpt can display
- **THEN** the original-language excerpt contains at most 384 Unicode scalars and the original source remains available to read.

### Requirement: Recoverable source-linked pins

Pinned memories SHALL retain source pointers without copied excerpts, use protected journal upgrades and canonical encrypted recovery, and preserve content-free creation/deletion identities. Corrupt derived metadata SHALL NOT block journal writing. Gentle view SHALL preserve authored pins and source reading while hiding optional coverage counts.

#### Scenario: Deleted card creation retried

- **WHEN** a delayed creation retry reuses a deleted card identity, including after encrypted recovery
- **THEN** the card remains deleted and the original source is unchanged.

#### Scenario: Source unavailable after recovery

- **WHEN** a recovered card points to an edited or excluded source
- **THEN** its title and method metadata remain local but no old excerpt is displayed.

### Requirement: Local reviewed-topic retrieval

Looking Back SHALL optionally retrieve currently permitted passages from explicitly accepted associations in saved topic analyses, with chosen topic, dates and slot. It SHALL preserve each analysis's method/review provenance, distinguish this selected evidence from a complete journal scan, and make no provider request, write or embedding installation.

#### Scenario: Accepted nonliteral association

- **WHEN** a current saved analysis associates an original-language passage with a topic and the person accepted that association
- **THEN** a local topic query can retrieve it without a literal term match or an API key, while rejected and unreviewed associations contribute no result.

#### Scenario: Several analyses of one passage

- **WHEN** different saved analyses contain the same accepted source span
- **THEN** that original span is displayed once with separate analysis identities, method versions and review provenance, without merging review choices or presenting it as several observations.

#### Scenario: Changed or removed evidence

- **WHEN** a selected source or topic changes, is excluded, hidden or removed, or its saved analysis is deleted
- **THEN** its old quotation cannot reappear through local retrieval and original journal records remain unchanged.

#### Scenario: Honest bounded coverage

- **WHEN** a topic query finds matches in saved analyses
- **THEN** at most five dated original spans are shown with coverage limited to the analyses' selected fields; an oversized analysis scope is refused rather than silently sampled, and Gentle view hides optional counts.

#### Scenario: No reviewed evidence

- **WHEN** no current accepted association falls within the chosen dates and slot
- **THEN** the app says no reviewed passage is available in these saved analyses rather than claiming the topic was absent from the person's life or journal.
