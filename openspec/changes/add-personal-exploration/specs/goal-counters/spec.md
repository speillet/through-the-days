# goal-counters

## Purpose

Track independent personal goals through explicit self-reports, retained periods and correction history, with labelled units and permission-aware displays.

Sources: README_THROUGH_THE_DAYS.md §§17, 19–20; D-038 and D-039.

## ADDED Requirements

### Requirement: Independent goal modes

The system SHALL support independently configured avoid, reduce and build goals with titles, start context, targets, reasons, colours, optional reminders and per-surface visibility. Reduce counts reported occurrences; build counts distinct reported activity dates in a labelled rolling local-day window. Neither mode creates an abstinence streak.

#### Scenario: Two goals

- **WHEN** the person creates goals with different start dates and settings
- **THEN** each retains its own progress, dates and display choices.

#### Scenario: Reduce and build

- **WHEN** the person reports two occurrences and two activities on the same date
- **THEN** reduce adds the reported occurrence amounts and build counts one activity date within its configured window.

### Requirement: Explicit lapses and retained history

A lapse SHALL require explicit confirmation, affect only its selected avoid goal, and retain previous periods and attained milestone thresholds. Undo and dated corrections SHALL recompute displays from retained history and keep a content-free audit of previous timing, amount and state.

#### Scenario: Lapse on one goal

- **WHEN** the person confirms a lapse for one of two goals
- **THEN** only that goal starts a new period and previous periods and milestones remain in its journey.

#### Scenario: Correct mistaken lapse

- **WHEN** the person undoes an accidental lapse or corrects its historical date
- **THEN** progress is recomputed, the event remains auditable and the other goal is unchanged.

### Requirement: Content cannot reset counters

The system SHALL change goal events only through explicit goal actions. Journal text, keyword matches, tags, urges, commitments and AI interpretations SHALL never infer a lapse or reset a counter. Background flushes SHALL never confirm an event or save an unconfirmed creation draft.

#### Scenario: Journal countdown request

- **WHEN** journal writing mentioning a lapse, urge, intrusive thought or countdown request is saved and analysed locally
- **THEN** every goal and period remains unchanged.

#### Scenario: Urge or reminder

- **WHEN** the person logs an urge or commitment, or dismisses an optional in-app reminder
- **THEN** no lapse or activity is invented and no avoid period resets.

### Requirement: Transparent time and visibility

Avoid displays SHALL state completed 24-hour intervals by default (D-038), or explicitly chosen local calendar days in the goal’s stored time zone. Reports SHALL obey independent Goals, Today, Calendar, Book and export permissions. Export permission gates the data projection; file and screenshot export tools remain outside this milestone.

#### Scenario: DST boundary

- **WHEN** 23.5 hours pass across a spring daylight-saving transition and a local date boundary
- **THEN** the elapsed convention shows zero completed intervals and the calendar convention shows one local day.

#### Scenario: Hidden counter

- **WHEN** Calendar, Book and export visibility are off
- **THEN** those projections omit the goal while separately permitted surfaces may show it.

#### Scenario: Historical date

- **WHEN** a permitted Calendar date or Book entry date is opened
- **THEN** its compact summary uses the end of that date in the goal’s zone, capped at now, and future dates have no forecast.

### Requirement: Stable history and recovery

The system SHALL retain independent goal revisions, event retry identities and deletion tombstones through encrypted recovery. Retried creations/events SHALL return current state without undoing corrections or resurrecting deleted goals. Failed validation or stale edits SHALL not replace acknowledged data.

#### Scenario: Lost reply after undo

- **WHEN** a previously recorded event is retried after it was undone
- **THEN** its current undone record is returned without creating another event or period.

#### Scenario: Goal-only recovery

- **WHEN** a journal containing only goals is replaced from a supported backup
- **THEN** normal safety recovery preserves its settings, events and audit for subsequent restoration.

### Requirement: Explicit clock corrections

The system SHALL refuse invalid, nonexistent or repeated local clock times. Once event history exists, its mode, time zone and day convention SHALL remain fixed; start corrections SHALL not exclude retained events. Milestones can be added without removing previously retained thresholds.

#### Scenario: Repeated clock time

- **WHEN** the person chooses a clock time that occurs twice during an autumn transition
- **THEN** nothing is saved and they can choose an unambiguous time.

### Requirement: Conditional imported-content independence

After the separate conversation-import milestone is delivered, repeated imports SHALL leave goal events and periods unchanged. This dependency remains proposed and unverified by local phase 4.

#### Scenario: Countdown import

- **WHEN** a supported conversation mentioning a countdown is imported repeatedly
- **THEN** no goal period or event changes.

### Requirement: Gentle goal display

The system SHALL apply global Gentle view over per-goal display choices, hiding pinned summaries, numeric progress/history panels and event/reminder prompts while retaining goal titles, authored reasons and explicit configuration. Toggling Gentle view SHALL preserve events, reminder state and per-surface choices.

#### Scenario: Temporarily hide tracking

- **WHEN** Gentle view is enabled for a goal pinned to Today, Calendar and Book View
- **THEN** those summaries and the Goals progress, history and reminder prompts disappear while authored reasons and configuration remain accessible.

#### Scenario: Restore previous goal choices

- **WHEN** Gentle view is turned off again
- **THEN** previously permitted displays and pending reminders return without recording an event, dismissing a reminder or changing any goal revision or visibility choice.
