# keyword-analysis

## Purpose

Make local word exploration auditable with reproducible methods, source passages, and explicit corpus coverage.

Sources: README_THROUGH_THE_DAYS.md §16, 19.2, 20 case 16; D-039. Semantic topics are planned separately in add-semantic-topic-exploration.

## ADDED Requirements

### Requirement: Explicit matching methods

The system SHALL distinguish exact matches and approved lexical families, labelling normalization and algorithm/lexicon versions without presenting these counts as semantic topics or inferred events.

#### Scenario: Phrase minimises rumination

- **WHEN** source text states that the person ruminated less
- **THEN** a literal match is not presented as a confirmed rumination episode.

### Requirement: Separate denominators

Keyword statistics SHALL report occurrences, entries containing matches, distinct journal dates, words in scope, normalized matches per 1,000 words, and actual source coverage separately.

#### Scenario: Empty word scope

- **WHEN** the selected source/range contains no words
- **THEN** normalized frequency is missing rather than a fabricated number.

#### Scenario: Different window types

- **WHEN** the person compares rolling 30 days with a calendar month
- **THEN** each result labels its actual date boundaries.

### Requirement: Auditable current passages

Every match SHALL identify its source, text version, and offsets under a documented convention, and obsolete matches SHALL be invalidated after editing or reimporting.

#### Scenario: Changed text

- **WHEN** the person edits a source passage and the index rebuilds
- **THEN** old-version matches are removed rather than counted alongside the new matches.

### Requirement: Multilingual source control

The system SHALL allow selection among installed corpus sources, preserve original-language excerpts, and document tokenization and time-zone rules. Journal is available locally; ChatGPT and Both require the separately delivered import capability.

#### Scenario: Journal before import delivery

- **WHEN** no imported-conversation capability is installed
- **THEN** analysis offers the saved Journal corpus, preserves original-language excerpts and does not fabricate imported sources.

#### Scenario: Combined multilingual source

- **WHEN** the person selects Both over a multilingual corpus
- **THEN** the result identifies sources, preserves excerpts, and reports the documented counting method and coverage.

### Requirement: Versioned rescanning

A vocabulary change SHALL produce a separately versioned analysis run with its stated coverage, keeping earlier method metadata distinct without retaining source text that the person has deleted or excluded.

#### Scenario: New lexical dictionary

- **WHEN** the same authorised corpus is rescanned with an updated lexical dictionary
- **THEN** the new run identifies the new version and does not silently present its recalculated counts as the original run.

#### Scenario: Sensitive metric hidden

- **WHEN** the person hides a sensitive keyword metric
- **THEN** its optional interpretation stays hidden in derived comparisons as well as its original view.

#### Scenario: Historical source permission or revision changes

- **WHEN** a source is edited, excluded, trashed or permanently deleted after a run
- **THEN** its old passages are unavailable and historical counts are not published as current eligible results; method metadata remains available without copied source text.

### Requirement: Gentle keyword display

The system SHALL hide current and historical keyword statistics, numeric date strips and total-match pagination in Gentle view while preserving source passages, explicit tag approval, method metadata and source navigation. Leaving Gentle view SHALL restore permitted counts without rewriting saved definitions or runs.

#### Scenario: Read sources without metrics

- **WHEN** the person runs local analysis or opens saved run history in Gentle view
- **THEN** statistics and date-strip counts are absent, source passages and method metadata remain available and no hidden counts are included in accessible labels or titles.

#### Scenario: Restore metrics

- **WHEN** Gentle view is turned off
- **THEN** permitted statistics can be displayed again and previously saved keyword definitions and run history are unchanged.
