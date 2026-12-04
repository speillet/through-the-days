# ACT timeline evidence delta

## MODIFIED Requirements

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
