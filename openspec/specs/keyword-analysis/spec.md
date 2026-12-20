# keyword-analysis Specification

## Purpose

Make local word exploration auditable with reproducible methods, source passages, and explicit corpus coverage.

Sources: README_THROUGH_THE_DAYS.md §§16, 19.2, 20 case 16; D-017 and D-039. Imported corpora require the separate import milestone.

## Requirements

### Requirement: Explicit matching methods

The system SHALL distinguish literal exact matches and explicitly approved lexical families, expose their case/spelling rules and method versions, and keep these counts separate from inferred topics or reported events.

#### Scenario: Literal denial or reduction

- **WHEN** writing says the person ruminated less
- **THEN** a literal match remains a text occurrence rather than a confirmed episode.

#### Scenario: Approved word family

- **WHEN** a person saves related forms and selects the family method
- **THEN** only those approved forms contribute, with the longest non-overlapping match taking precedence; exact matching remains separately selectable.

#### Scenario: Accents and complete characters

- **WHEN** the person searches case-insensitively across accented, decomposed or supplementary characters
- **THEN** accents and original spelling remain distinct, case folding does not match half an expansion, and returned offsets identify complete original characters.

### Requirement: Separate denominators

Keyword reports SHALL separately state occurrences, matching entries, matching dates, eligible words, matches per 1,000 words and observed-source coverage, with inclusive date bounds for rolling 7/30/90 days, calendar weeks/months and custom ranges.

#### Scenario: Empty scope

- **WHEN** the selected scope contains no eligible words
- **THEN** normalized frequency is missing and source coverage remains explicit, without suggesting absence of a behaviour.

#### Scenario: Different window types

- **WHEN** rolling days or a calendar period is chosen
- **THEN** the report shows its actual chosen-date bounds, and missing dates remain separate from recorded dates with zero literal matches.

### Requirement: Auditable current passages

Every match SHALL identify its journal entry/revision, named canonical plain-text field and half-open UTF-16 offsets. Editing, permission changes, trash or deletion SHALL invalidate displayed passages; historical metadata SHALL contain no copied source passages.

#### Scenario: Unicode source navigation

- **WHEN** a match follows an emoji in writing
- **THEN** the exact original quotation is highlighted and its entry can be opened in Book View, retaining the selected query on return.

#### Scenario: Late response after a source change

- **WHEN** an earlier pending calculation completes after the source context changes
- **THEN** its old passages do not reappear in the interface.

### Requirement: Multilingual source control

Local exploration SHALL analyse saved journal fields and permitted wins only for entries included in insights, preserve original-language excerpts and document counted-unit and civil-date rules. Unavailable imported corpora SHALL not be fabricated.

#### Scenario: Journal before import delivery

- **WHEN** conversation import is unavailable
- **THEN** Journal is the available corpus and the same eligible-source controls apply to all report denominators and passages.

#### Scenario: Text without spaces

- **WHEN** writing contains Han, kana, Hangul or Thai text
- **THEN** reports use the documented grapheme-unit approximation instead of claiming dictionary segmentation or inferred events.

### Requirement: Versioned rescanning

Saved-keyword analyses SHALL retain distinct run/method/lexicon versions, bounds and coverage without retaining source passages. Hidden keywords and changed or revoked sources SHALL suppress published historical counts. Removing a keyword SHALL remove its run metadata while preserving independent journal writing and approved tags.

#### Scenario: Revised dictionary

- **WHEN** the same eligible corpus is rescanned after approved forms change
- **THEN** the new run records the new keyword revision and does not relabel earlier method metadata.

#### Scenario: Hidden or stale historical metric

- **WHEN** a keyword is hidden or the source identity/revision scope changes
- **THEN** historical method metadata remains distinct but its numbers are unavailable in published comparisons.

#### Scenario: Protected recovery

- **WHEN** a supported older journal is upgraded or keyword-only data is restored
- **THEN** the verified encrypted pre-upgrade/safety backup protects existing records and definitions/run versions recover without changing journal entries.

### Requirement: Gentle keyword display

The system SHALL hide current and historical keyword statistics, numeric date strips and total-match pagination in Gentle view while preserving source passages, explicit tag approval, method metadata and source navigation. Leaving Gentle view SHALL restore permitted counts without rewriting saved definitions or runs.

#### Scenario: Read sources without metrics

- **WHEN** the person runs local analysis or opens saved run history in Gentle view
- **THEN** statistics and date-strip counts are absent, source passages and method metadata remain available and no hidden counts are included in accessible labels or titles.

#### Scenario: Restore metrics

- **WHEN** Gentle view is turned off
- **THEN** permitted statistics can be displayed again and previously saved keyword definitions and run history are unchanged.
