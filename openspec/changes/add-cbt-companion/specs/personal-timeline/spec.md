# personal-timeline

## MODIFIED Requirements

### Requirement: Optional available layers

The timeline SHALL offer hideable layers for check-ins, approved wins, manual milestones and CBT worksheets/action plans, respect insight permissions in every available layer, and identify unavailable later layers without invented data. The CBT layer SHALL start hidden and use chosen record dates and current saved outcomes; journal filters SHALL retain their scope on journal layers.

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
