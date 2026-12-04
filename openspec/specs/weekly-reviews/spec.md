# weekly-reviews Specification

## Purpose

Review a recorded week using transparent counts and source links, retaining the person's notes separately from optional generated summaries.

Sources: README_THROUGH_THE_DAYS.md §§8.4, 18.6; appendix INT-05 (§7), TEST-04/07/18.

## Requirements

Additional sources: D-030–D-031; ACT guided answers and immutable templates are owned by act-practices, journal interpretation by cbt-journal-analysis, flexible attempts by cbt-practice-paths and finite actions by cbt-worksheets.

### Requirement: Local weekly reflection

Weekly Review SHALL be user-initiated, use Monday–Sunday ISO weeks in the configured time zone, and remain usable with AI disabled; optional reminders SHALL require opt-in.

#### Scenario: Three entries on two dates

- **WHEN** three in-scope saved entries fall on two journal dates in the selected week
- **THEN** days with entries is 2, not 3, and the exact week boundaries and inclusion rule are shown.

#### Scenario: Empty or sparse week

- **WHEN** the week has no entries or only one or two recorded days
- **THEN** the view reports actual coverage and avoids a bad-week label or broad trend claims.

#### Scenario: AI disabled

- **WHEN** the person opens a weekly review offline without AI
- **THEN** deterministic counts, source navigation, and manual reflection remain usable.

#### Scenario: New week while writing notes

- **WHEN** no week is chosen and the clock passes midnight while the person writes the shown week's notes, or before those notes are saved
- **THEN** a new day in the same week keeps the review in place, and a new week waits until the notes are saved and no longer being edited, so they keep their text, focus and week.

#### Scenario: This week followed into a new week

- **WHEN** the person activates This week and the clock later passes into the next week while the app stays open
- **THEN** the review follows today into the new week, as when no week was chosen.

#### Scenario: This week while earlier notes are saving

- **WHEN** the review keeps an earlier week after midnight because its notes are still being saved, and the person activates This week
- **THEN** the review shows the current week once those notes are saved to their own week; while their save still fails, it keeps the earlier week and says so.

#### Scenario: Leaving a week whose notes are not saved

- **WHEN** the person chooses Previous week, Next week, This week or another view while the shown week's notes are still being saved, their save has failed, or they wait for Keep my text or Load saved text
- **THEN** the review keeps that week with its notes and their state, says so in English, and moves on as soon as they are acknowledged; a refused close, quit, restore or erasure opens that week with its notes.

#### Scenario: Week that ends in year 10000

- **WHEN** the person reviews the week of Monday 27 December 9999, which ends on Sunday 2 January 10000
- **THEN** its counts, sources and notes load and save as in any other week.

#### Scenario: Source load failure

- **WHEN** weekly counts load but the source list fails or is still loading
- **THEN** the view shows its loading state or a recoverable error with retry instead of claiming that the week is empty; authored notes remain usable.

#### Scenario: First or last journal week

- **WHEN** moving one week from the selected date would pass 1 January 0001 or 31 December 9999
- **THEN** Previous week or Next week is unavailable and the review keeps its selected date.

#### Scenario: Week read fails with authored notes present

- **WHEN** a refresh cannot read the week while its notes are being edited or awaiting a successful save
- **THEN** the read error appears without replacing the existing notes field, text, caret or save/retry controls; a refused quit opens that same authored draft while stale derived evidence remains hidden.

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
### Requirement: Authorship and source freshness

Weekly Review SHALL separate user notes from optional labelled deterministic local summaries, retain source dates/versions, and mark derived material stale after source changes while preserving user notes. Any later AI summary remains subject to the shared llm-assistance policy.

#### Scenario: Source edited

- **WHEN** an entry used by a review changes
- **THEN** the review offers recalculation and does not present stale quotations as current evidence.

#### Scenario: Source removed or hidden

- **WHEN** a source is deleted or excluded from insights
- **THEN** its text is removed from generated excerpts and results immediately, while authored review notes are preserved.

#### Scenario: Regenerate a review

- **WHEN** the person regenerates a review after editing their own notes
- **THEN** generated sections can change while those notes remain unchanged.

#### Scenario: Notes edited during generation

- **WHEN** the person edits notes while a local summary is being generated
- **THEN** the newer text remains editable and saves on the acknowledged notes revision without a permanent conflict, including after navigation.

#### Scenario: Summary generation fails during editing

- **WHEN** local summary generation fails while the person edits notes
- **THEN** the error is reported separately and current and subsequent authored notes can still be saved.

#### Scenario: Summary keeps the notes revision

- **WHEN** a local summary is generated or regenerated for a week whose notes are saved
- **THEN** the notes and their revision are unchanged, so a notes save based on the revision read before generation succeeds, and only the source fingerprint marks the summary stale.

#### Scenario: Failed weekly write

- **WHEN** the journal reports an error for a notes save or a local summary
- **THEN** nothing from that request is stored, and the notes can be saved again on their current revision.

#### Scenario: Reply lost after a weekly write

- **WHEN** a notes save or a local summary is stored but the interface receives a failure instead of its reply
- **THEN** the app does not treat that write as a change made elsewhere: the notes, including text typed or deleted since, reach Saved after at most one retry or with the next autosave, are not shown as Saved before then, and closing, quitting, restore and erasure then no longer wait for them.

#### Scenario: Notes changed elsewhere

- **WHEN** a notes save is refused because the stored notes changed since Weekly Review last saved or loaded them
- **THEN** the app reads the week again instead of resending: when the stored notes equal the text being saved, or the text of an earlier save that reported an error and so may have been stored with its reply lost, it adopts their revision and saves any newer text on it; when only the revision changed, it sends the text again once; otherwise it keeps the person's text unsaved and offers "Keep my text", which saves it over the stored notes, or "Load saved text", which replaces it with them.

#### Scenario: Restore authored weekly notes

- **WHEN** a validated encrypted journal backup is restored into a clean destination
- **THEN** authored weekly notes retain their week, text and revision independently of disposable generated summaries.

#### Scenario: Notes protected before a restore

- **WHEN** a restore would replace a journal whose only record is a week with authored notes, and a backup folder and the session passphrase are available
- **THEN** a safety backup that brings the notes back is published first, as for a journal with entries; a week holding only a generated summary does not call for one.
