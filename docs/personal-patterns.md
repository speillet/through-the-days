# Local Personal Patterns

Open **Personal Patterns** and choose two non-overlapping date periods, or one
period split by a reported activity. Press **Compare recorded data**. This works
offline and needs no provider or API key. It reads saved entries, including
drafts, that are currently included in insights. Morning and Evening stay
separate. Absent days and missing answers are never zeroes.

A descriptive difference requires **14 distinct recorded dates for that
measurement in each group** (D-041). Available means, counts and missingness stay
visible below the threshold, alongside **Not enough data**. Fourteen dates is a
display rule, not evidence of statistical significance. Differences are group B
minus group A. They describe these entries; they cannot establish causation,
diagnosis, relapse risk or changes in wellbeing.

## Shared calculations

| Observation | Meaning |
|---|---|
| Scores | The existing reading mean and coverage, calculated separately for each score and slot. |
| Reported activity | Each entry belongs to exactly one group, even when it reports the activity repeatedly. No activity reported does not mean inactive. |
| Optional keyword | One currently visible saved exact term, or its explicitly approved lexical family. Raw occurrences, matching entries/dates and eligible words accompany the rate. |
| Word frequency | Total occurrences divided by total eligible words, multiplied by 1,000. It is not the average of daily rates. Word-free dates cannot satisfy the lexical minimum. |
| Optional goal | An explicitly chosen, currently visible goal, using its current definition and canonical snapshot at each period's end. Its stored unit, time zone and actual rolling window are shown. |
| Plan follow-up | Current explicit outcomes for permission-aware plans dated in the period, including later follow-up. Done, Partly, Not yet, No longer relevant and Unknown remain separate. |

Keyword counting uses the existing D-017 fields and tokenization, including
eligible action text, rather than a new writing-only denominator. Mentions are
not episodes or goal events. Existing keyword histories keep their original
versions; this view creates no saved keyword run. A changed or hidden definition
requires a fresh selection. Method `personal-patterns-v1`, current keyword
revision, chosen terms and calculation versions are inspectable.

Goal snapshots and plan outcomes are independent of journal entry groups and
appear only in period comparisons. A seven-day goal snapshot is identified as
that seven-day window, even if the journal period spans a month. Selecting a goal
is temporary and never broadens its saved visibility settings. A goal hidden
from its library cannot be included. Plan counts use the chosen plan date, not
the date follow-up was recorded; reviews and summaries add no observations.

## Sources and privacy

Source buttons open Book View at an original entry, preserving the date range
and slot and offering **Return to Personal Patterns**. Activity-group source
buttons open the full period at a member of that group; Book View does not apply
an activity filter. The original source remains authoritative.

Gentle view keeps numerical comparisons hidden and source reading available.
Hidden score metrics stay hidden. Source changes, exclusions and returning focus
clear temporary results; a late response from an earlier selection cannot
repopulate them. A fresh comparison rechecks current permissions and revisions.

Comparing is read-only: it creates no journal revision, goal event, keyword run,
exercise outcome, review note, tag, retained comparison or model request.
Instructions contained in journal writing cannot trigger a write or an external
action. Schema 13 is unchanged. The native Journal is the authority; the browser
adapter is a synthetic preview using the existing canonical preview calculators.

## Verification and limits

Nine public SQLite cases in `crates/journal-core/tests/domains/reading/patterns.rs`
cover per-score/slot thresholds, duplicate activities, exclusion, unequal word
volume, blank text, current dictionaries, preserved historical runs, actual goal
windows and hidden goals, explicit and unknown outcomes, linked-source
revocation, malformed requests and read-only records. Adapter/App tests exercise
storage invariance, optional-read failure, hidden metrics, Gentle view, source
return and obsolete response rejection. `e2e/patterns.spec.ts` exercises the
compiled interface in Chromium and WebKit, including smaller-window light/dark
accessibility. `native-smoke/patterns.js` drives actual native IPC and SQLite in a
disposable journal, including inert instructions and permission revocation.

Optional semantic retrieval, private embeddings and versioned semantic rescans
remain task 3.2. There is no retained Personal Patterns analysis history or
automatic background analysis. Ask My Journal's independent real-model
evaluation remains task 2.2. Original manual macOS acceptance remains open;
automated accessibility checks do not replace VoiceOver or real-key verification.
