# tags-and-search Specification

## Purpose

Organise journal dates and entries using intentional annotations that remain distinct from automatically detected text or events.

Sources: README_THROUGH_THE_DAYS.md §15 and 20 case 15.

## Requirements

### Requirement: Manual taxonomy

The system SHALL allow editable tags on entries or journal dates, optional tag types, aliases, autocomplete/favourites, and source-linked filtering.

#### Scenario: Manual annotation

- **WHEN** the person tags an entry and then filters by that tag
- **THEN** the exact annotated entry can be opened.

#### Scenario: Entry and date scopes

- **WHEN** a tag is attached to one entry or to a chosen journal date
- **THEN** the entry tag selects only that source and the date tag selects either saved slot on that date, combined with the other reading filters.

#### Scenario: Aliases and favourites

- **WHEN** the person searches using an alias or chooses a favourite
- **THEN** the existing tag is offered for explicit assignment without creating another taxonomy item.

#### Scenario: Failed or concurrent change

- **WHEN** a tag change fails or its library revision is stale
- **THEN** the acknowledged taxonomy and annotations remain unchanged and the interface retains the person's unsaved edit for explicit review or retry.

### Requirement: Non-destructive rename and merge

The system SHALL rename or merge tags without losing their annotations or source history.

#### Scenario: Merge aliases

- **WHEN** the person merges two tags used on different dates
- **THEN** both sets of dates remain discoverable under the surviving tag.

#### Scenario: Source lifecycle

- **WHEN** a tagged entry changes date, enters Trash, is restored or is permanently deleted
- **THEN** its annotation follows entry identity, stays hidden with Trash, returns on restoration and is removed on permanent deletion; independent date annotations remain on their chosen dates.

#### Scenario: Protected recovery

- **WHEN** a journal containing tags is backed up and restored
- **THEN** taxonomy, annotations and original merged identities return together, and replacing a journal with tag-only records requires the existing safety-backup flow.
