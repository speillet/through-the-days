# ACT weekly evidence delta

## MODIFIED Requirements

### Requirement: Distinct reviewed evidence

The review SHALL count approved canonical wins, reported actions and started/completed exercises separately, preserve explicit action outcomes, and link each highlight to its dated source. ACT guided exercises SHALL be labelled by method/template, counted once on their chosen dates and kept distinct from legacy thought records and plans. Existing week, permission, freshness and Gentle-view rules SHALL apply.

#### Scenario: Exercises not delivered

- **WHEN** the person opens a review before CBT exercises are available
- **THEN** the app states that exercises are unavailable and not counted rather than displaying zero as an observed result.

#### Scenario: Separate exercise counts

- **WHEN** a week contains two started worksheets of which one is completed, one reported action and one approved win
- **THEN** the review shows those four measures separately without counting an authored review as a worksheet or an entry.

#### Scenario: Not yet is unknown progress

- **WHEN** an experiment is marked Not yet or has no follow-up
- **THEN** the review preserves that status without a failure score or treating a missing outcome as unsuccessful.

#### Scenario: No duplicate wins

- **WHEN** one canonical win links to an entry's pride reflection
- **THEN** the weekly count includes one win, not the reflection plus a duplicate item.

#### Scenario: Exercise source removed

- **WHEN** a worksheet or experiment is deleted or excluded from insight use
- **THEN** it disappears from weekly evidence and generated material is invalidated while authored weekly notes remain unchanged.

#### Scenario: Chosen-date worksheet counts

- **WHEN** a worksheet dated in the selected week is completed or corrected in a later week
- **THEN** the original chosen-date week reflects its current saved status, the original recording/completion times remain available, and the later week does not count it as a new worksheet.

#### Scenario: Linked source outside the week

- **WHEN** a worksheet or plan in this week links to an entry or worksheet outside it that is trashed, permanently deleted or excluded from insights
- **THEN** dependent CBT evidence disappears from this week and its summary becomes stale without deleting independent authored plans or weekly notes.

#### Scenario: Delayed refresh after exclusion

- **WHEN** a source changes while a weekly refresh is delayed
- **THEN** old CBT excerpts and generated summary text are hidden while the refreshed query is pending, late replies cannot restore them, and weekly notes keep their text and focus.

#### Scenario: Gentle CBT reflection

- **WHEN** Gentle view or hidden-score settings conceal numeric tracking
- **THEN** worksheet and plan totals are hidden while qualitative authorised sources and explicit neutral outcomes remain available.

#### Scenario: ACT and CBT reflections in one week

- **WHEN** a selected week contains a legacy thought record, a completed ACT reflection and one unreviewed committed-action plan
- **THEN** the review identifies their respective kinds, counts each exercise once, preserves the unknown plan outcome and adds no journal action, canonical win or extra count for a path association.

#### Scenario: ACT value is not a situation or goal

- **WHEN** a values/action reflection contributes permitted weekly evidence
- **THEN** its source is labelled with its ACT template and an appropriate authored excerpt, not an assumed first-answer situation, inferred goal completion or value-alignment score.

#### Scenario: ACT correction in a later week

- **WHEN** an ACT reflection assigned to an earlier week is completed or corrected later
- **THEN** the original chosen-date week reflects its current saved status, correction/completion times remain available and the later week gains no invented exercise or recorded day.

#### Scenario: ACT origin excluded outside the week

- **WHEN** a linked guided origin, plan or journal source outside the visible dates is trashed, deleted or excluded from insights
- **THEN** dependent ACT evidence disappears under the existing permission/freshness rules while independently authored values, answers and weekly notes remain in their own records.

#### Scenario: Gentle ACT evidence

- **WHEN** Gentle view hides numerical tracking
- **THEN** ACT totals follow the existing hidden-exercise-total behavior while authorised qualitative ACT sources and explicit plan outcomes remain available without a new numeric grade.
