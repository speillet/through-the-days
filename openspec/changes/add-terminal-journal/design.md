# Terminal journal design

## Context

See proposal.md for the requested scope. The facts below come from main 7367505.

**journal-core:**
- `crates/journal-core` has no Tauri dependency. `Journal::open` opens plain SQLite (D-004): WAL, `secure_delete`, a busy timeout, revision checks and `BEGIN IMMEDIATE` for read-then-write operations.
- A missing file becomes a new, empty journal. Older schemas return `MigrationRequired`, and newer reader versions are refused (ADR 0005).
- `Entry::draft` hard-codes Europe/Paris. The desktop interface uses the preference time zone instead.

**Desktop shell:**
- `apps/desktop/src-tauri/src/single_instance.rs` holds every build's exclusive `journal-owner.lock` for the process's lifetime.
- `paths.rs` resolves the data folder. Release builds use `~/Library/Application Support/com.throughthedays.app`; debug builds use `TTD_DATA_DIR` or the `.dev` folder.
- `paths.rs` also settles interrupted restores and removes stale temporary files.
- `keychain.rs` reads the backup passphrase from its own Keychain item.
- These modules do not import Tauri, but they are private to the desktop crate.

**Daily backup:**
- journal-core already has `Journal::backup_if_due` and `BackupPlan`.
- The desktop applies the same due rule in `state/backup.rs`, with its own retry pause.

**Markdown:**
- Markdown exists only as the desktop's export, in `apps/desktop/src/features/editor/markdown.ts`.
- Documents use 11 node types and 5 marks (`model.rs`). Links are excluded, and the nesting depth is at most 32.

**Confirmed constraints:** D-032 to D-037.

Everything under Decisions is an engineering proposal, to verify during implementation.

## Requirement ownership references

- **`terminal-journal`** owns the terminal behavior. Sources are D-032 to D-037, applied over the journal-entries, daily-check-in, reading and backup rules.
- **`desktop-shell`** keeps the single ownership requirement (D-034).
- **`journal-editor`** keeps document fidelity, and the terminal surface is constrained by D-036. The Markdown export contract of issue #19 and of later fixes is unchanged.

Existing requirements that this change does not modify remain in force. Update the main specs' Source sections during verified delivery.

## Goals / Non-Goals

**Goals:**
- One journal authority and one ownership rule for both front ends.
- No desktop behavior change from the extraction.
- No journal text outside the terminal's full-screen view.
- Exact document preservation, or a visible read-only state.
- Every refusal leaves the data folder unchanged.

**Non-Goals:**
- Inter-process communication with a running app, or live sharing.
- A terminal settings, restore or migration path.
- A second Markdown dialect for the desktop.
- Terminal support outside macOS.
- VoiceOver parity with the desktop app.

## Decisions

### A Tauri-free host crate moved out of the desktop shell

Create `crates/journal-host`. It receives the following code by pure moves:
- **`paths`**: data-folder resolution and the restore marker. It adds `APP_IDENTIFIER` and a platform data folder computed without Tauri.
- **`ownership`**: `lock_data_folder` and the lock file name.
- **`keychain`**: the secret store and the backup passphrase item with its development variant. The AI items stay in the desktop.

Test doubles sit behind a `test-support` feature. The desktop keeps one-line re-exports, so its call sites and tests stay unchanged.

New tests:
- `APP_IDENTIFIER` equals the `tauri.conf.json` identifier;
- the lock holds across two processes.

Alternatives considered:
- **Reuse `AppState` wholesale.** Rejected. It is shaped for the web interface (JSON inputs, command errors, several locks and generations). It carries migration, restore and erasure, which the terminal must not offer. Depending on the Tauri crate would also link WebKit and the built frontend.
- **Duplicate the folder rules in the terminal.** Rejected, because two copies would drift.

This trade-off is recorded in [ADR 0007](../../../docs/adr/0007-add-a-terminal-front-end-that-owns-the-data-folder-exclusively.md).

**Delivered in the first slice (tasks 1.1–1.2).**
- `crates/journal-host` has three modules:
  - `paths`: moved whole, plus `APP_IDENTIFIER` and `platform_data_dir()`, resolved with `dirs` 7 as Tauri resolves it;
  - `ownership`;
  - `keychain`: the store and `BACKUP_PASSPHRASE`.
- The desktop crate root imports `journal_host::paths`.
- `single_instance` re-exports the lock; its file-name constant is re-exported for tests only.
- The desktop `keychain` module re-exports the shared store and keeps the AI provider items.
- The restore interruption hooks and `FakeKeychain` are behind the `test-support` feature, which only the desktop's dev-dependency enables. Release and debug builds therefore keep the no-op interruption point.
- A desktop test checks that Tauri's mock-app data folder for `APP_IDENTIFIER` equals `platform_data_dir()`.
- The macOS CI job now lints and tests `journal-host` with the desktop crate.

### journal-core additions, without changing behavior

- **`BackupPlan::is_due(date)` and `BackupPlan::record_success(date, info)`** are used by `Journal::backup_if_due`, the desktop's daily backup and the terminal. Both programs therefore share one due rule and one success record.
- **`Entry::draft_in(date, slot, time_zone, depth)`** creates terminal drafts with the preference time zone. `Entry::draft` keeps its current behavior for existing tests.

### Terminal crate and libraries

`apps/terminal` is the `through-the-days-terminal` package, with binary `diary`.

**Libraries:**
- ratatui with the crossterm backend.
- A text-area widget with Unicode soft wrapping and undo. The writing slice's spike chose `ratatui-textarea` 0.9.5 (see "Delivered in the writing slice" below). The original `tui-textarea` has no soft wrap, and `tui-textarea-2` was the other candidate.

**Structure:**
- `App::update(event, now) -> Vec<Effect>` is a pure state machine, so views and tests stay independent of the real terminal.
- The session declares the journal before the ownership handle, so the journal closes first.
- `main` returns normally instead of calling `process::exit`.

**Launch order** (every refusal comes before the terminal switches to raw mode):
1. Without an interactive terminal, refuse before looking at the journal.
2. Resolve the folder. If it is missing, refuse.
3. If the restore marker exists, refuse.
4. If no journal file exists, or it is empty, refuse; `diary` never creates one.
5. Claim ownership. If it would block, refuse.
6. Check the restore marker again, since the previous owner may have started a restore.
7. If the file holds no journal (`schema_version` is `None`), refuse.
8. `Journal::open`. Refuse when an upgrade is needed, the journal is newer or it is damaged; journal-core detects these read-only.
9. Unreadable preferences: use the defaults and never write them (D-016).
10. Unreadable backup plan (with the backup slice): no backups this session, and the plan is never written.

Steps 2 to 4 only look at the data folder, so refusing a missing journal or an unfinished restore creates nothing, not even the lock file. Everything that reads the journal comes after the claim. The terminal does not purge expired trash: the desktop does at its launch, and the read-only slice writes nothing.

Alternative considered: run the desktop's settle-and-clean step in the terminal. Rejected for this scope. It turns a read-mostly front end into a recovery tool; the desktop remains the recovery path.

**Delivered in the second slice (tasks 2.1–2.3):**
- **Structure:** a library (`through_the_days_terminal`) with the `diary` binary. Launch, the state machine and the views are tested without a terminal.
- **Libraries:** ratatui 0.30 with only its crossterm backend and layout cache; signal-hook for SIGTERM, SIGHUP and SIGINT.
- **Reading view:**
  - the date with Today, and the Morning and Evening slots, marked when saved;
  - the title, and the writing wrapped with hanging indentation for lists and quotations;
  - the check-in summary: scores unless Gentle view or the scores preference hides them, the chosen emotion and the person's own word;
  - Draft or Complete, unless Gentle view is on;
  - a neutral note for an empty slot, the small-window request below 80×24, and the keys list.
- **Unexpected failures:** a panic restores the terminal and reports only its source location.
- **SQLite read companions:** reading a write-ahead-log journal adds an empty `-wal` file and its `-shm` index, through the same read-only inspection the desktop uses. The journal database stays byte-identical, and the tests assert this.

**Autosave:**
- Saves start after about 700 ms of quiet, or on slot, date or view changes, and on quit.
- Saved is shown only after acknowledgement. A failure keeps the input.
- A conflict, an occupied slot or a missing entry offers a reload without discarding the typed text.
- Drafts are created on first input only.
- Writing comes first, then the check-in (D-028).
- Ports of the desktop's check-in stage order and Gentle-view visibility rules live in one terminal module. Fixture tests check them against the TypeScript rules.

**Delivered in the writing slice (tasks 4.1–4.3):**
- **Text-area spike.** `ratatui-textarea` 0.9.5 was chosen over `tui-textarea-2`. It is maintained in the ratatui organisation, builds on ratatui-core without a second terminal backend, wraps by words and then by graphemes (`WrapMode::WordOrGlyph`), and keeps an undo history. Findings:
  - CJK text, emoji and accented letters wrap within the width.
  - Up and Down move by drawn row.
  - Undo and redo work per edit, with a history raised from 50 to 10,000 edits.
  - The widget measures each character on its own, so it counts a joined emoji such as 👩‍💻 as two glyphs, while ratatui draws one. `Writing::caret` measures the caret again over the drawn graphemes, from the start of its row. After a row that fills the editor, the caret waits at the start of the next row, where the next character goes. The caret still steps through a joined emoji one character at a time, and Backspace removes one of its characters at a time; manual acceptance (task 8.1) records how this feels.
  - For the same reason the widget counts an emoji written with a variation selector, such as ❤️ (U+2764 U+FE0F), as one cell where terminals draw two, and it cuts every row at the editor's edge, hiding the last characters of such a row. `diary` therefore uses the widget to edit and lay out the rows, and draws the rows itself, as ratatui measures them, from the widget's layout (`screen_to_data`). When a row on screen would still reach past the edge, the text is wrapped short of it, giving up at most half the width; that width stays while the editor is open at that size, so rows do not move back and forth.
  - A 50,000-word entry in a release build, with 500 paragraphs or as one paragraph:
    - about 5 ms per key including a redraw, at worst 10 ms;
    - opening (reading back and the first draw) about 30 ms;
    - reading the text into a document before a save 2–8 ms.
- **Keys.** `writing.rs` maps keys itself rather than through the widget's Emacs-style shortcuts, so Control-C and Control-Q still quit.
  - Control-Z undoes and Control-Y redoes. Control-Shift-Z also redoes, but only in terminals that report Shift with Control (CSI u); Terminal.app, and iTerm2 as it ships, send it as Control-Z, so there it undoes.
  - Word moves and deletions follow what terminals send: Option or Control with ←, →, Backspace or Delete, Control-W, and Escape followed by b or f, which many macOS terminals send for Option-← and Option-→. Other Option letters type their letter, so a French keyboard keeps its characters. Control-H, which some terminals send for Backspace, deletes a character.
  - Control-L draws the whole screen again. In reading mode, Control and Option combinations, such as a habitual Control-D, do nothing.
  - Pastes arrive whole through bracketed paste; line endings become line breaks, and other control characters are left out.
- **Writing.** Enter opens the slot's writing in the editor and Escape saves and closes it. A failed save keeps the editor open with the text.
  - The draft is created when the first non-empty text is saved, with `Entry::draft_in`, the preference time zone (the default zone when the stored one cannot be used), and the depth chosen before writing or the default depth.
  - Text is saved 700 ms after the last edit, on Escape, on Control-S, and on quit. Text that did not change is never written again, so opening and closing the editor leaves the entry and its revision as they were. Saving parses the text and skips the save when the document is unchanged.
  - Ending the session in any other way also saves pending writing before the journal closes and the data folder is released: a termination, hang-up or interrupt signal, a terminal that went away (a failed draw or read), or a panic. Terminal events are read on their own thread, because crossterm can keep rereading a terminal that hung up without ever returning. `tests/hangup.rs` closes a pseudo-terminal while writing, with and without the hang-up signal.
  - The save state follows the desktop's saver: Saved for a saved entry, Saving… while typed text waits, and Couldn't save, with its reason, from a failed save until a save succeeds. Typing again after a failure retries once the person pauses.
  - After a conflict, an occupied slot or a missing entry, only Control-S tries again, and Control-R loads the saved version. Control-Q after a failure asks once more before quitting without the text; any key or paste in between asks again. Below 80×24, the request for a larger window shows that warning and any save failure.
  - A failed depth or completion change has its own notice. After a conflict, the saved version is read again, since nothing typed is at stake.
  - Midnight follows the desktop's Today view. An entry open, saved or being typed, stays on its date. A view with no entry open moves on to the new date with the same slot, keeping an empty editor open. An empty slot chosen on a date left over from before midnight opens on today, where a new entry belongs.
- **Read-only writing.** Writing that the dialect cannot reproduce exactly stays read-only with a note to edit it in Through the Days. Writing that holds a control character other than a line break or tab stays read-only too: the editor would hide that character instead of showing a placeholder. Depth and completion changes still save, carrying the document unchanged.
- **Rules.** `rules.rs` ports the desktop's `visibilityFor`, writing depths and durations, status labels and completion explanation. `tests/fixtures/rules.json` is checked by `tests/rules.rs` and by the desktop's `terminal-rules.test.ts`.
  - `d` cycles the depth: a saved entry is saved with it, and an empty slot keeps it for its draft.
  - `c` marks the entry complete, or back to draft. A refusal names what is missing and saves nothing. Its note on hidden scores points to Through the Days, since `diary` has no settings (D-035); the fixture checks the desktop's own wording.
  - Gentle view offers no `c` and no durations. The status stays, as on the desktop's completion control; the reading view of the second slice hid it.
  - Unreadable display preferences are reported in the notice area, so the status line keeps the depth, the status and the save state.
- **Structure.** `App` takes the journal through an `Entries` and `Store` trait pair, so unit tests use an in-memory journal that checks revisions as journal-core does.

**Delivered in the check-in slice (task 5.1):**
- **Opening.** `i` opens the check-in of the slot shown, below the writing in reading order and after it in the stage order (D-028). The stages are the desktop's `checkInStages`, ported to `rules::check_in_stages`:
  - Morning looks ahead: today's intention, a small step and activities already done.
  - Evening looks back: what was done, and the next step after the difficulty. An Evening entry that has an intention, for example after a move, keeps that stage, decided when the check-in opens.
  - Quick Check-in asks only for mood and energy, with no steps. With scores hidden it has no questions, so `i` explains this and points to `d`, where the desktop shows no check-in.
  - While scores are hidden (Gentle view or the scores preference), no score is asked and the progress stage goes; recorded scores stay.
- **Moving.** Tab and Shift-Tab move through a stage's questions and on to the next or previous stage. Page Down and Page Up, or Control-N and Control-P, move a whole stage, since many Mac keyboards have no page keys. ↑ and ↓ also move outside multi-line text. After the last stage, Enter saves the answers and starts writing. Moving records nothing.
- **Answers.** Each answer is saved as its own value, as on the desktop:
  - **Scores.** A digit gives the score, 1 then 0 gives 10, ← and → step through the scale, and Home and End go to its ends. From no answer, → starts at the lowest value and ← at the highest. Delete or Backspace clears the score, which is saved as no answer, never as 0. The selected value is shown in words and in reverse video. After energy, the desktop's note says which feeling area the two scores sit with, or that 5 is neutral.
  - **Emotion.** The search lists every word of the shared catalogue that contains the typed text, ignoring case and surrounding spaces, with its family. An empty search lists the whole catalogue in its order, where the desktop shows a wheel. ↑ and ↓ move through the results, the highlighted word's description is shown, and Enter chooses it. The search itself saves nothing and stays while the person moves through the stage. The chosen word gets its own field, where Enter or Delete clears it and keeps the scores and the person's own word. "Another emotion" is always shown.
  - **Written answers** (intention, small step, pride, what helped, what was learned, difficulty, next step) are text fields where Enter starts a new line.
  - **Activities.** ← and → move among the preset activities, and Space or Enter adds or removes one; removing a category removes all its activities, as on the desktop. An activity in the person's own words is listed, and Enter or Delete removes it.
  - **Small wins** are added in their add field, edited in place, kept out of insights with Space or Enter, and removed. A win typed in an add field is part of the entry from its first character, as the desktop's `useTypedItem`. Enter, or leaving the field, keeps it and empties the field; emptying the field removes it. A win emptied while edited keeps its last words, with the desktop's message, until it is removed. "Nothing to add today" is offered while there is no win. "Add as a small win" adds the pride answer once.
  - After a removal, the add field takes the keyboard, so that a second Enter never removes the next item.
  - An answer holding a control character other than a line break or a tab is shown inert and can only change in Through the Days, as with writing.
- **Saving.** The first change creates the draft with `Entry::draft_in`, the preference time zone and the depth shown; a change that changes nothing creates nothing. Answers are saved after the same quiet moment as writing, on Escape (which closes the check-in), on Control-S and on quit, through the same save state, failures and Control-R reload. Answers changed back to what is saved are not written again. A check-in save carries the entry's stored document, so writing that is read-only in the terminal stays byte-identical. At midnight, an empty check-in moves on to the new date like an empty editor.
- **Reading.** Below the writing, the reading view now shows every answer under its question, in the order of the stages: the score and emotion summary, the intention and small step, activities, small wins, pride, the pride and progress scores unless hidden, what helped and was learned, the difficulty and the Evening's next step.
- **Display.** The steps are listed under a "Check-in" title with the current one in reverse video, then the stage's questions, scrolled so that the focused one is on screen. The focused question is marked with › and an underline, and its keys are explained under it. The footer lists the check-in's keys. To make room for `i check-in`, the reading footer no longer lists `d depth`, which the keys list (?) still gives; the keys list drops its blank lines so that it still fits 80 × 24.
- **Structure.** The writing editor's text field moved to `editor.rs`, shared by the writing and the check-in's text answers, and its save state to `autosave.rs`. `checkin.rs` holds the check-in's state and keys, and `checkin_view.rs` draws it. `rules.rs` ports the stages, the four score scales, the activity categories and `quadrantFor`; `tests/fixtures/rules.json` holds their results, which the desktop's `terminal-rules.test.ts` checks against its own.

**Delivered in the reading slice (task 6.1):**
- **Opening.** `r` opens the reading views from the day view, on the one shown last, and `/` opens search; Escape returns to the day view. They are four tabs, Recent, Calendar, Search and Week, that Tab and Shift-Tab move through; the tabs take the slot row and the header shows the view's title. Their state stays while the day view is shown: the calendar keeps its browsed month and focused day, search its words and results, and the week its week and its notes. Opening them from a date other than the day view's date when they were left, by Escape or by opening an entry or a day, starts the calendar and the week from that date; returning to them without choosing another date keeps the browsed month and week. Each view reads the journal again when it is shown, so markers and lists follow saves.
- **Recent entries.** The latest 100 saved entries in the order of the desktop's My Journal (newest journal date first, Morning before Evening), two rows each: the date, the slot and Draft or Completed, then the title or the first words of the writing, or "A saved check-in, ready to revisit." A longer journal says the list is cut and points to the calendar and search. ↑ and ↓ (also k and j, Page Up and Page Down, Home and End) move the highlight, and Enter opens the entry's date and slot. journal-core gains `Journal::recent(limit)`, with the order of `list`.
- **Calendar.** A Monday-first month grid with the desktop's M and E markers, one per saved slot, blank cells for the days of neighbouring months, the focused day in reverse video and today underlined, so that colour is never alone, and the desktop's legend without its sentence about colours, which the markers do not use. Under it, the focused date and its entries, each with the desktop's values (scores unless hidden, "(neutral)" at 5, then the person's own word or the emotion's label), wrapped rather than cut, and first words, or "No saved entry on this date." ← and → move a day, ↑ and ↓ a week, Page Down and Page Up or Control-N and Control-P a month, keeping the day of the month and clamping it in a shorter month, Home and End go to the first and last day, t to today, and Enter opens the day on its first entry's slot, or on Morning. Months stop at January 0001 and December 9999. A focus that followed today moves on at midnight, and a chosen day stays, as the desktop's calendar does. The month's entries come from the new `Journal::entries_between(from, to)`.
- **Search.** The words are typed straight into the field, with the desktop's explanation of what search reads (D-017) under it. The search runs through `Journal::search` after a quiet moment of 300 ms, on the session's tick, and Enter before that moment runs it instead of opening an entry. Results are listed like recent entries, newest first, with "No entries match these words." when none; the rows never say which field matched. Punctuation or an emoji beside a word is ignored, as on the desktop, and searching saves nothing. Every character goes into the field, so q, ? and / are typed there; Control-Q quits, Escape returns and Tab moves on.
- **Week.** The weekly review of a chosen week: the Monday–Sunday ISO week of the day view's date, or t for this week; ← and → (also Page Down and Page Up, Control-N and Control-P) move a week while its Monday is a journal date, and the week of 27 December 9999, which ends in the year 10000, reads its entries up to 31 December. It shows the desktop's meta sentence shortened to one row (the ISO week and the inclusion rule), which keeps the notes' label on the first screen at 80 × 24 for a week with one entry a day at most; the coverage sentence, one line per measure chosen for timelines (the `timeline_metrics` preference) with its mean, observations and recorded days, and the wins and actions sentence, or, while scores are hidden, the desktop's one-sentence explanation (Gentle view's as the desktop words it, the scores preference's adapted to point to Through the Days); means show one decimal at most, halves rounded up, as the desktop's number format does; then the seven days, each with its entries included in insights (the slot and each visible measure, — for a score not given, or Recorded while scores are hidden) or "No entry", with nothing counted, missed or owed, and "No recorded entries in this week. Your notes are still yours to write." for an empty week; then the notes. The local summary and the CBT and ACT section stay in the desktop. ↑ and ↓ move between the days and the notes, Enter on a day opens it, except the last week's Saturday and Sunday, in the year 10000, and Enter on the notes edits them. A week whose read fails shows the failure and no notes: the notes of the week left are never shown or saved under another week.
- **Weekly notes.** The notes use the writing's editor and autosave: they are saved 700 ms after the last edit, on Escape, which stops editing, on Control-S, when the week is left (Tab, ← and →, t, Enter on a day, Escape to the day view) and on quit, through `Journal::save_weekly_notes` on the revision read; notes typed back to what is stored are not written. A failed save keeps the text and the week: the view stays until a save succeeds, and Control-Q asks once more, as for writing. After a conflict, when the desktop saved the week meanwhile, Control-S keeps the typed text over the stored notes, adopting their revision, and Control-R loads them, as the desktop's "Keep my text" and "Load saved text"; while the week cannot be read, Control-R keeps the typed notes and the conflict. The editor's placeholder is the desktop's: "What would you like to remember about this week?" The status row shows Notes with Saving…, Saved or Couldn't save. At midnight, a week that followed today moves on to a new week once its notes are saved and no longer being edited, and a chosen week stays.
- **Display.** Each view has its footer. The day view's footer lists `r reread` in place of `c complete`, which the keys list (?) still gives, and the keys list is contextual: the reading views have their own, which fits 80 × 24, and it closes when a field takes the keyboard. Counts (saved entries, matches) are shown on the status row unless Gentle view hides them, as the desktop hides My Journal's count.
- **Structure.** `reading.rs` holds the views' state and keys (`Reading`, `Recent`, `Search`, `Week`), `calendar.rs` the month grid, and `reading_view.rs` draws them. `Entries` gains `entries_between`, `recent`, `search` and `weekly_review`, and `Store` gains `save_weekly_notes`. A test-only `fixture.rs` holds the in-memory journal that the unit tests share, checking revisions and notes as journal-core does.

**Delivered in the backup slice (task 7.1):**
- **When.** Quitting with q or Control-Q, once writing, answers and notes are saved or left on purpose, makes today's backup when `BackupPlan::is_due` holds for today's journal date in the preference time zone, a folder is chosen and the plan was readable (D-037). b makes a backup now from the day view, whatever the schedule says. A termination, hang-up or interrupt signal, a closed window or a failed terminal saves pending input and makes no backup.
- **Plan.** The plan is read once the data folder is owned. A plan that cannot be read means no backup in this session: b and quitting say so in the desktop's words, adapted ("Backup settings on this Mac could not be read, so diary makes no backup. Open Through the Days to choose your backup folder and passphrase again; earlier backups are not affected."), and the plan is never written. Without a folder, b and quitting say "Backups are not set up yet. Choose a backup folder and a passphrase in Through the Days." and write nothing; a missing plan stays missing.
- **Passphrase.** In order: the passphrase already used in this session; the Keychain item (`journal_host::keychain::BACKUP_PASSPHRASE`, the `.dev` item in development builds), read on a worker thread only when the plan remembers it and a backup is about to be made, with the desktop's "Waiting for macOS Keychain…" while macOS may ask, Escape to enter it instead, and a note when Keychain cannot give it, as over SSH; otherwise two hidden fields, "Backup passphrase" and "Confirm passphrase", checked as the desktop checks them ("Use at least 12 characters.", then "The two passphrases don’t match."). The fields show one • per character, never the characters; Control-U clears a field, and a paste goes into the focused field without its line breaks. The typed passphrase is kept in zeroized memory, reserved up front so typing never moves it, for the session only, and is never written to Keychain or a file (O-013).
- **Backup.** The snapshot is taken on the main thread (`Journal::backup_snapshot`), and `BackupSnapshot::publish` encrypts, verifies, publishes and registers it on a worker, while the screen shows "Backing up your journal…" without a spinner. On success the plan records it (`record_success`, then `store`) and diary quits, or, for b, returns with "Backup saved."; a plan that cannot be stored is said, as the next launch of Through the Days then backs up again. A failure shows "Backup failed", journal-core's cause and the desktop's "Earlier backups are not affected.", and leaves the plan unchanged; Enter tries again, Escape returns to the journal, and Control-Q quits without the backup. The backup itself cannot be stopped halfway, though Control-Q quits without waiting; the unfinished temporary file is removed by the next backup and nothing is recorded.
- **Returning.** The backup is drawn over the journal, which stays as it was: Escape returns to it, with writing left unsaved after a failed save still in the editor.
- **After closing.** Below "diary closed your journal.", one line says what happened to today's backup: "Today’s backup was saved.", with the desktop's retention warning when older backups were kept; that backups are not set up, or the settings unreadable; that it was not made, or failed with its cause, and that Through the Days makes it when it next opens (D-007). The line names no folder and quotes no journal text or passphrase.
- **Structure.** `backup.rs` holds the session's backups: the plan, its path, the Keychain store, the session passphrase and the backup under way, with its stages (Keychain, passphrase, publishing, failed). `backup_view.rs` draws it. `Store` gains `start_backup`, which takes the snapshot and returns the worker's outcome on a channel; the test fixture answers at once, or never while held. `terminal::run` returns the closing note to `main`, which prints it through `report`.

### Light Markdown in the terminal crate

The dialect lives in `apps/terminal/src/markdown.rs`, since only the terminal edits text; journal-core still validates every saved document. It is a small, line-based grammar of the terminal's own, documented at the top of the module, rather than CommonMark:
- **Blocks:** blank lines separate blocks, and each further blank line is an empty paragraph.
- **Breaks:** in a paragraph, a new line is a line break, and `<br>` is a break within a line.
- **Headings, rules, quotations and code:** `#`–`######`, `---`, `>` and backtick fences.
- **Lists:** items start with `- ` or `N. `, later lines are indented under the item's text, and the items of one list follow each other without a blank line.
- **Marks:** `**`, `*`, `~~`, `<u>…</u>` and backtick code. Bold, italic and strike start before text and end after it, and end at each line break.
- **Escapes:** a backslash before punctuation or a space keeps the character. Links and other HTML are text.

**Functions:**
- **`render(document)`** writes this dialect with minimal escaping: inline markup characters, and line starts that would open a block.
- **`parse(text)`** produces only the journal's nodes and marks:
  - a list item always starts with a paragraph;
  - code excludes other marks;
  - white space is never at the edge of bold, italic or strike, and a paragraph of white space alone is empty;
  - nesting deeper than 32 levels, counted as the desktop counts them, is refused with an English message.
- **`editable_text(document)`** returns the text only when `parse(render(document))` equals the document in a normal form. That form ignores default or null attributes, marks on line breaks, mark order and how text is split between nodes, exactly what the desktop's `canEditExactly` ignores. Otherwise the writing is read-only (D-036).

**Evidence:**
- Unit tests for each construct, the escapes and the documents that must stay read-only.
- A property test: any typed text from a wide vocabulary of markup fragments becomes a valid document that reopens for editing as the same document. It ran over more than 100,000 generated texts, and its regressions are kept in `apps/terminal/proptest-regressions`.
- A second property test: any text at all parses without panicking.
- The shared fixture `apps/terminal/tests/fixtures/markdown.json` holds 15 canonical texts and their documents:
  - Cargo checks each text reads back exactly and journal-core saves each document.
  - The desktop's `terminal-markdown.test.ts` checks its editor opens each document exactly.

This replaces the earlier proposal to reproduce the desktop's TipTap export byte for byte in journal-core and parse it with pulldown-cmark. The specs only need the document to stay the authority and the desktop to open it exactly. A byte-exact copy of TipTap's serializer, which has about 450 lines of mark-boundary rules, would have had to follow every TipTap upgrade, while CommonMark's lazy and loose rules make an exact round trip harder to guarantee. The terminal text therefore differs from the desktop's View Markdown in small ways: a line break is a plain new line, and the escapes are fewer.

Alternatives considered:
- **Write all text as plain paragraphs.** Rejected by D-036.
- **Parse in TypeScript through a sidecar.** Rejected: it needs a JavaScript runtime and complicates privacy.
- **Make the whole entry read-only when the writing cannot round-trip.** Instead, keep the check-in editable and save the stored document unchanged, since that document is never edited.

[ADR 0008](../../../docs/adr/0008-edit-terminal-writing-as-markdown-only-through-an-exact-round-trip.md) records this trade-off.

### Backup at quit

- On quit, if `is_due` holds for today's journal date in the preference time zone, a folder is chosen and the plan was readable, `diary` makes the backup. Back up now is available at any time.
- **Passphrase sources, in order:**
  1. the passphrase already typed in this session;
  2. the Keychain item, read on a worker thread, when `plan.remember` is set;
  3. hidden input typed twice and checked by the existing passphrase rule.
- A typed passphrase is kept zeroized for the session only. Nothing is written to Keychain (O-013).
- **Running the backup:**
  1. Take the snapshot on the main thread.
  2. Publish it on a worker, so the person keeps seeing progress.
  3. On success, call `record_success` and store the plan. A failure leaves the plan unchanged.
- On SIGHUP or SIGTERM, save pending input, then exit without a backup.

### Privacy and display

- Journal content appears only on the alternate screen. Nothing is written to stdout or stderr during the session; diagnostics are kept as operation and code pairs and printed after exit.
- A panic hook restores the terminal and prints no payload. Rust's string-slicing panic messages can quote text.
- Clippy denies `print_stdout`, `print_stderr` and `dbg_macro` outside one reporting module.
- Arguments are limited to `--help` and `--version`.
- No temporary files, external editor, clipboard writes (no OSC 52), or mouse capture. The window title is fixed.
- Control characters are rendered as placeholders.
- Display:
  - only the terminal's 16 ANSI colours and its default;
  - `NO_COLOR` falls back to bold, underline and reverse;
  - no spinners;
  - a minimum of 80×24;
  - no Option shortcuts.

## Testing interfaces

- **Unit:**
  - domain ports, checked against TypeScript fixtures;
  - the autosave state machine;
  - emotion search over `journal_core::emotions::emotion_vocabulary`;
  - `draft_in` with Pacific/Auckland;
  - the control-character sanitiser.
- **Views:** ratatui `TestBackend` at 80×24 and 120×40, covering:
  - writing above the check-in;
  - Gentle view;
  - the read-only note;
  - each refusal;
  - `NO_COLOR`.
- **Integration** (`CARGO_BIN_EXE_diary` with temporary `TTD_DATA_DIR` folders and synthetic content):
  - a missing journal creates nothing;
  - a held lock gives a refusal and leaves the folder unchanged;
  - a restore marker gives a refusal;
  - old, newer and damaged journals are refused and stay byte-identical;
  - write, autosave and reopen;
  - weekly notes are saved;
  - a backup with a fake Keychain passes verification and updates the plan;
  - a missing folder or an unreadable plan leaves the plan bytes unchanged;
  - the desktop refuses while the terminal holds the lock.
- **Manual acceptance** uses only development builds and synthetic journals, never a real journal. It is recorded in tasks.md.

## Risks / Trade-offs

- **Entries written in the desktop with formatting the terminal cannot reproduce become read-only in the terminal.** → Measure the share on a synthetic corpus, and widen the exact dialect where it is lossless.
- **A Tiptap upgrade changes what the desktop editor accepts.** → The shared fixture's Vitest check fails before such a change ships.
- **Terminal emulators measure some emoji differently.** → Redraw on resize and on Ctrl-L, and test Terminal.app and iTerm2.
- **The text-area library is a young fork.** → Keep the widget behind one module, with a named fallback.
- **macOS asks to allow each new ad-hoc-signed `diary` binary to read the backup Keychain item.** → Document it, and sign the installed binary with a stable identifier. Over SSH the read fails and the passphrase is asked for.
- **Version skew between the installed app and `diary`.** → Build both from one commit with the Make targets. `diary` refuses unreadable journals and shows its version in Help.
- **Terminal-side recording** (scrollback logs, instant replay, tmux history or session restoration) is outside the app's control. → The alternate screen limits it; document what remains and recommend Secure Keyboard Entry for the passphrase.
- **VoiceOver support in full-screen terminal interfaces is limited.** → The desktop app remains the accessible path. Keep the real cursor at the caret so input methods and VoiceOver follow it.

## Migration Plan

There is no journal schema or data migration. The extraction is behavior-preserving and verified by the unchanged desktop suites.

Rollback:
- remove `diary` and its Make and CI targets;
- the desktop app and journals are unaffected.

A future schema change needs no terminal step beyond building `diary` from the same commit, because older or newer journals are refused rather than altered.

## Open Questions

- O-013: whether a later version may offer to remember a passphrase typed in the terminal. The first scope never writes to Keychain.
