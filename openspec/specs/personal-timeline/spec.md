# personal-timeline Specification

## Purpose

Explore a long-range chronology of recorded experiences and chosen milestones while reusing the journal's existing date navigation and metric semantics.

Sources: Appendix INT-06 (§8), TEST-03/11/12/16; existing mini timeline remains in progress-insights.

## Requirements

Additional sources: D-030–D-031; ACT guided answers and immutable templates are owned by act-practices, journal interpretation by cbt-journal-analysis, flexible attempts by cbt-practice-paths and finite actions by cbt-worksheets.

### Requirement: Long-range source navigation

The Path So Far SHALL offer 7/30/90-day, one-year, and custom ranges with accessible zoom/pan, source filters, dated selections, and links back to the existing day and Book views.

#### Scenario: Open a dated source

- **WHEN** the person opens a day or Book entry from a filtered timeline
- **THEN** the correct journal date and slot open and returning preserves the prior range and filters.

#### Scenario: Mini timeline remains distinct

- **WHEN** the person uses the editor's existing 7/14/30-day mini timeline
- **THEN** it remains a view of the same saved observations, not a second chronology store.

#### Scenario: Independent custom range

- **WHEN** the person changes or pans a custom timeline range and later opens My Journal
- **THEN** the timeline keeps its own date bounds without replacing My Journal's date filters.

#### Scenario: One-year pages

- **WHEN** the person pages a one-year range with Earlier range or Later range, including across 29 February
- **THEN** each page covers the 365 dates ending on its end date, and consecutive pages neither repeat nor skip a date.

#### Scenario: Keyboard zoom from a custom range

- **WHEN** the person activates Zoom out for a 22-day custom range, then Zoom in
- **THEN** the range widens to 30 days and narrows to 7 days, preserving its end date and visible source links.

#### Scenario: Range at the journal date limits

- **WHEN** Earlier range or Later range would move a preset range's end date, or either date of a custom range, before 1 January 0001 or after 31 December 9999, or a typed From or To date lies outside those dates
- **THEN** that control is unavailable or the typed date is ignored, and the timeline keeps its current range.

#### Scenario: End today followed past midnight

- **WHEN** the person activates End today on a 7-, 30- or 90-day or one-year range and the clock then passes midnight while the app stays open
- **THEN** the range ends on the new date, and Add milestone proposes that date.

### Requirement: Optional available layers

The timeline SHALL offer hideable layers for check-ins, wins, milestones and CBT/ACT exercises/plans, respect insight permissions and identify unavailable later layers honestly. The exercise layer SHALL start hidden, identify each method/template and use chosen dates and saved outcomes without duplicate path counts. Journal filters SHALL retain their existing scope.

#### Scenario: Excluded entry or win

- **WHEN** an entry or an individual win is excluded from insights
- **THEN** it is absent from the relevant timeline layers, source cards and win-filter decisions, while original Calendar and Book reading retain the person's records.

#### Scenario: Later capability not delivered

- **WHEN** goal or experiment functionality is not yet implemented
- **THEN** the timeline remains useful with existing journal layers and does not imply those features work.

#### Scenario: Enable the CBT layer

- **WHEN** the person enables CBT worksheets and action plans
- **THEN** eligible dated records and their explicit current outcomes appear independently of journal action and win counts, while the initial unchecked layer reveals no CBT excerpts.

#### Scenario: CBT source navigation

- **WHEN** a person opens a worksheet or plan from the timeline and returns through the sidebar
- **THEN** the correct saved record opens, its return to exercises shows the matching collection, and the timeline retains its date range, journal filters and layer choices.

#### Scenario: Linked CBT source removed

- **WHEN** a worksheet, plan or linked parent is trashed, permanently deleted or excluded from insights
- **THEN** affected CBT evidence disappears from the timeline without deleting separate authored records; a linked parent outside the displayed range has the same effect.

#### Scenario: Late response after removal

- **WHEN** a source changes during a delayed CBT refresh and an earlier reply later arrives
- **THEN** the previous excerpts are hidden while refreshing and the late reply cannot restore removed or excluded evidence.

#### Scenario: Independent layer filter scope

- **WHEN** journal text, slot, score or win filters are selected with CBT or private milestones enabled
- **THEN** those filters apply to journal layers while CBT and milestones use the displayed date bounds and their own inclusion rules, and the interface states this scope.

#### Scenario: Gentle CBT sources

- **WHEN** Gentle view hides numeric tracking
- **THEN** authorised qualitative CBT sources, their neutral outcomes and their source links remain available without intensity or effort scores.

#### Scenario: ACT layer explicitly shown

- **WHEN** a person enables the exercise layer containing delivered ACT records
- **THEN** eligible dated ACT reflections and independent plans appear with method/template labels and appropriate authored excerpts, without assuming that an ACT first answer is a CBT situation or revealing hidden layer content beforehand.

#### Scenario: ACT source and return context

- **WHEN** a person opens an ACT source from the timeline and later returns
- **THEN** the exact supported guided record/template opens with its own acknowledged answers and the timeline retains its date range, journal filters and layer choices.

#### Scenario: Removed ACT origin during delayed refresh

- **WHEN** a linked guided exercise, plan or parent is removed or excluded while evidence refreshes
- **THEN** affected ACT cards disappear, late replies cannot restore their excerpts, and independent authored records remain under their own lifecycle.

#### Scenario: Same-day ACT attempts

- **WHEN** two distinct ACT attempts share one chosen date and one belongs to a practice path
- **THEN** both authorised records remain separately identifiable without claiming two recorded days, an extra path observation or a wellbeing/values score.
### Requirement: Honest independent measures

Timeline measures SHALL reuse the progress-insights inclusion rules, preserve separate scales/slot observations and missing-data gaps, and avoid a single improvement gauge or ranked best/worst periods.

#### Scenario: Win on a difficult day

- **WHEN** a saved day contains low mood, high optional progress, and an approved win
- **THEN** those records coexist without a failed-day label or an inferred mental-health improvement.

#### Scenario: Two entries and an empty week

- **WHEN** a range contains two check-ins on one day and a week with no entries
- **THEN** the view shows one recorded date with its observations and a gap for the unrecorded week.

### Requirement: User-owned milestones

The system SHALL allow editable, removable private dated milestones without deriving them from a model or implying a clinical outcome.

#### Scenario: Milestone without a title

- **WHEN** the person saves a milestone whose title is empty or blank
- **THEN** the dialog asks for a title and nothing is saved.

#### Scenario: Milestone removed

- **WHEN** the person deletes a manual milestone
- **THEN** it no longer appears in timeline layers or derived insight results.

#### Scenario: Deleted milestone text leaves the live journal files

- **WHEN** the person deletes a manual milestone
- **THEN** the live journal files in the application data folder no longer contain its title or notes once the deletion completes, without waiting for the application to quit.

#### Scenario: Restore private milestones

- **WHEN** a validated encrypted journal backup containing private milestones is restored
- **THEN** their identifiers, dates, titles, notes and revisions are preserved with the journal.

#### Scenario: Milestone protected before a restore

- **WHEN** a restore would replace a journal whose only record is a private milestone, and a backup folder and the session passphrase are available
- **THEN** a safety backup that brings the milestone back is published first, as for a journal with entries.
