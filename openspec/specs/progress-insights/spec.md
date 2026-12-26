# progress-insights Specification

## Purpose

Show descriptive, source-linked progress without converting missing observations or difficult feelings into performance judgments.

Sources: README_THROUGH_THE_DAYS.md §§8, 14.2–14.3, 16.3, 20 case 14.

## Requirements

### Requirement: Navigable progress timeline

The timeline SHALL offer 7/14/30-day ranges ending at the viewed journal date, default to 14 days, and allow pointer and keyboard navigation to a day.

#### Scenario: Viewed historical date

- **WHEN** the person selects a 14-day timeline for an earlier entry
- **THEN** the range includes that viewed date and the preceding 13 civil dates.

#### Scenario: Hidden series

- **WHEN** the person hides every metric series
- **THEN** the preference is retained and no score is forced into view.

#### Scenario: Ending date outside the journal dates

- **WHEN** the person types a Trends ending date after 31 December 9999, such as a year with a stray fifth digit
- **THEN** the timeline keeps its previous ending date and range, and every view remains usable.

#### Scenario: Ending on today past midnight

- **WHEN** Calendar's Today, Weekly Review's This week or End today on a preset range in The Path So Far last set the reading date, and the clock then passes midnight while the app stays open
- **THEN** Trends ends on the new date, as when no date was chosen.

### Requirement: Explicit observations and missing data

Progress views SHALL include nullable perceived progress when selected, preserve Morning/Evening observations, label any explicitly selected aggregation, show sample sizes and coverage, and treat missing values as gaps rather than zero.

#### Scenario: One recorded value

- **WHEN** one selected day has one recorded mood value and the other slot is missing
- **THEN** the display shows the observation and n=1 without adding a zero.

#### Scenario: Missing pride

- **WHEN** pride is absent on one day
- **THEN** the pride chart has a gap and keeps the documented 1–10 scale.

### Requirement: Transparent inclusion

The system SHALL include saved scored drafts and completed entries (D-010), omit missing values and excluded sources, and display each metric's observation count, distinct recorded days and civil-date coverage.

#### Scenario: Mixed entry statuses

- **WHEN** a selected range contains a draft and a completed entry
- **THEN** the statistic states its inclusion rule and count rather than silently changing the population.

#### Scenario: Different coverage per metric

- **WHEN** three saved drafts on two dates contain three mood values but pride only on one date
- **THEN** mood shows n=3 across two recorded days and pride shows n=1 across one recorded day, each within the same civil-date range.

#### Scenario: Only insight-visible wins affect filters

- **WHEN** one entry has only an excluded win and another has an included win
- **THEN** the insight filter With a small win selects only the latter, Without a small win selects only the former, and their denominators use the same eligible sources.

#### Scenario: Search word only in an excluded win

- **WHEN** a searched word appears in an entry only in a small win excluded from insights
- **THEN** My Journal, Calendar and Book View still find the entry, while Trends and The Path So Far leave it out of their insight sources and denominators.

### Requirement: Consistent gentle visibility

Reading views SHALL honour Gentle view and score-display preferences by hiding numeric tracking and optional counts and suspending numeric filters without deleting stored data or filter choices. Writing, original sources, authored notes, permitted wins, save errors and backup prompts SHALL remain accessible.

#### Scenario: Hidden score filter

- **WHEN** Gentle view hides an active minimum-score filter
- **THEN** Calendar, My Journal, Book View, Trends and The Path So Far stop applying it; turning Gentle view off restores the person's unchanged filter choices.

#### Scenario: Weekly and timeline layers

- **WHEN** Gentle view is enabled with weekly notes and excluded wins present
- **THEN** notes and permitted sources remain accessible, numeric summaries stay hidden, and excluded wins do not reappear in any insight layer.

#### Scenario: Notice names why measures are hidden

- **WHEN** Show scores is off in Settings while Gentle view is off
- **THEN** Trends, Weekly Review and The Path So Far say that scores are hidden in Settings, under Writing, without mentioning Gentle view; when Gentle view hides them, the notice names Gentle view.

#### Scenario: Exercises notice with hidden scores

- **WHEN** Gentle view or Show scores in Settings hides scores and the person opens Weekly Review before CBT exercises are available
- **THEN** the win and action counts stay hidden, and the review still states that exercises are unavailable and not counted.

### Requirement: Multiple progress dimensions

Progress views SHALL distinguish experience, reported actions, coping, and explicitly reported follow-through, with links to their sources and descriptive rather than causal language.

#### Scenario: Useful action with low mood

- **WHEN** the person reports rest while mood remains low
- **THEN** the action can be recognised without claiming mood improvement.

#### Scenario: Intention without outcome

- **WHEN** an intention has no user-confirmed outcome
- **THEN** it is not counted as a completed action.

### Requirement: Logged activities alongside self-reports

The shared timeline SHALL remember the optional count of reported activities independently of its four scores. It SHALL preserve each eligible slot, show a gap for no logged activity, and provide a temporary “See what moved forward” view of pride and activities without ranking dates or modifying saved choices.

#### Scenario: Rest and a plan on the same day

- **WHEN** an included Morning draft records rest and a walk at mood 2, and Evening records an intention and a win but no activity
- **THEN** Morning shows two activities alongside its selected scores, Evening shows a gap for activities, and the range counts two activities in one slot on one date without scoring the actions.

#### Scenario: Follow the source and restore measures

- **WHEN** the person temporarily focuses on pride and activities and then returns to their measures
- **THEN** the original selection returns, even if empty, and each date can be opened by keyboard. A saved activity selection also applies to the Today and Calendar timelines.

#### Scenario: Hidden measures and excluded sources

- **WHEN** an entry is excluded from insights or filtered out
- **THEN** its activities contribute to neither the timeline nor its totals. Gentle view and hidden scores suppress the count and the focus control without clearing preferences.

#### Scenario: Long timeline within a narrow window

- **WHEN** a person chooses 30 days or enlarges text in a narrow window
- **THEN** dates scroll inside the timeline, the page stays within the window, and each date button exposes its full English date and day-opening action to assistive technology.
