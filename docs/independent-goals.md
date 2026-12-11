# Independent goals

Goals & Counters is a local phase-4 capability. Create a private title and choose
Avoid, Reduce or Build. A goal defaults to showing only on its own page; Today,
Calendar, Book View and export permission are separate choices and can all be off.
Manage hidden goals exposes their titles and editing without showing progress.

Avoid shows the current period and a retained overall journey. Its default unit
is completed 24-hour intervals (D-038). Local calendar days are an explicit
alternative counting date boundaries in the stored goal time zone. Across a
23.5-hour spring transition these conventions can show zero and one respectively.
A display preference change cannot reinterpret a goal’s zone or recorded events.
Repeated/nonexistent clock times are refused; choose an unambiguous time.

Reduce sums explicit reported occurrences against a maximum target; Build counts
distinct reported activity dates against a minimum target. Both state the bounds
of their rolling local-day window. Several activity reports on one date count as
one date. Older reports remain in history. Neither mode creates an abstinence
streak or assumes an unreported day proves absence.

Record a lapse opens a confirmation specific to one Avoid goal. Urges and
commitments are separate records and never reset a period. Past reports are
supported; future events are refused. Correct or undo an event from its history;
its former timing, amount and state remain in a content-free audit. Mode, zone
and day convention stay fixed once events exist. Keep existing milestone
thresholds when adding new ones; start corrections cannot exclude retained events.
A reminder is optional, one-off and in-app on the Goals page. Dismissing it
creates no outcome. Edited forms block supported leave/quit until saved or
cancelled; background flushing never confirms a record.

Today and Book View use quiet permitted summaries. Calendar has a compact summary
for its selected date, keeping its cells uncluttered. Historical summaries use
the end of that date in the goal’s zone, capped at now; future dates have no
forecast. All use one permission-aware authority and contain no event notes or
personal reason. Explicit export permission gates the export data projection;
file/screenshot export tools remain phase 6. OS screenshots cannot be blocked by
this setting. A hidden number is not secretly included in a surface projection.

Gentle view temporarily hides pinned summaries, numeric progress/history panels,
event prompts and reminders. Goal titles, authored reasons and explicit editing
remain available. Turning it off restores earlier visibility choices and pending
reminders; it neither records an event nor dismisses a reminder.

## Authority and recovery

The Goals domain owns definitions, events, calculations and audit behind a narrow
port. It has no journal-source or provider dependency. Writing, tags, keyword
analysis and AI interpretation cannot infer goal events. Goal mutations use their
own refresh event rather than invalidating journal keyword passages.

Schema 10 adds per-goal optimistic revisions and a content-free creation-ID
ledger. Creation/event retries return current state without undoing corrections.
Permanent deletion removes the goal, its events and audit; its UUID remains to
refuse delayed resurrection. Older independent backups retain their old contents.
Protected migration takes the normal verified encrypted pre-upgrade backup.
Canonical recovery validates histories and restores the ledger. Goal-only and
ledger-only journals require native safety recovery. Backup envelope version 1
is unchanged. ADR 0010 records these boundaries.

## Verification and remaining scope

Synthetic public-core tests cover independence, confirmation, correction/undo,
retry/deletion identities, DST, strict clocks, targets, surface/export permissions,
reminders and encrypted schema-9 migration/recovery. The preview adapter checks
matching reports. Component and compiled Chromium/WebKit journeys exercise
explicit saves, history, target modes and independent pinned visibility; native
smoke creates a goal, records an urge and recovers it after restart. Native state
tests cover goal-only safety recovery. The normal shared UI, workspace Rust,
Clippy and OpenSpec checks apply before merge.

No real journal, personal Keychain item or paid model call is used. Physical
VoiceOver/keyboard, OS-disabled networking and earlier native acceptance remain
open. Supported conversation import is phase 5: its repeated countdown-import
non-mutation scenario remains unchecked rather than being claimed as tested here.
Semantic topics remain a separate milestone (D-039).
