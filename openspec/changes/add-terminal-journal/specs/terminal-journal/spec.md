# Terminal journal

## Purpose

Let the person write, check in, reread and back up the same journal from a full-screen terminal interface, one program at a time, without AI and without exposing journal text outside that interface.

Sources:
- README_THROUGH_THE_DAYS.md §§3–4, 6–8.5, 10.3 and 14.
- D-002, D-004, D-007, D-010, D-011, D-016, D-017 and D-028, applied to the journal data the terminal reads and writes.
- D-032 to D-037.

Ownership boundaries:
- `desktop-shell` owns the exclusive data-folder lock.
- `journal-editor` owns document fidelity.
- `journal-entries`, `daily-check-in` and the reading capabilities own the meaning of the data shown here.

## ADDED Requirements

### Requirement: Terminal front end for the same journal

The system SHALL offer `diary`, a full-screen macOS terminal interface with English copy. It SHALL read and write the same journal, preferences and backup plan as the desktop app through the shared journal authority. This version SHALL make no AI request and offer no AI action.

#### Scenario: Same entry in both programs

- **WHEN** the person writes a Morning entry in `diary`, quits, then opens the desktop app on that date
- **THEN** Today shows the same writing, check-in answers and saved revision, with no duplicate entry.

#### Scenario: Journal text in another language

- **WHEN** the person writes French text with accents, emoji and a quotation in `diary`
- **THEN** both programs show the same characters, words and language after saving and reopening.

#### Scenario: AI keys are present

- **WHEN** Claude or OpenAI keys are saved for the desktop app and the person uses `diary`
- **THEN** `diary` offers no AI action and sends no journal content or request to any provider.

### Requirement: Exclusive ownership at launch

`diary` SHALL claim the data folder's exclusive ownership (`desktop-shell`) before reading preferences, the backup plan or the journal. It SHALL keep that ownership until it has closed the journal. When another program holds the folder, it SHALL refuse without showing or changing journal content.

#### Scenario: Desktop app is open

- **WHEN** the desktop app is open and the person runs `diary`
- **THEN** `diary` says the journal is already open in Through the Days or `diary`, asks the person to quit the other program, and exits without changing any file in the data folder.

#### Scenario: Ownership released on quit

- **WHEN** the person quits `diary` after saving
- **THEN** the journal is closed before ownership is released, and the desktop app can then open the journal normally.

### Requirement: Refusal instead of repair

`diary` SHALL open only an existing, readable journal at the current schema. It SHALL refuse with an English explanation that points to the desktop app when:
- the folder or journal is missing;
- a restore is unfinished;
- the journal needs an upgrade, was written by a newer reader, or cannot be read.

In each case it SHALL create, upgrade, restore, settle and remove nothing.

#### Scenario: No journal yet

- **WHEN** the data folder or the journal file does not exist
- **THEN** `diary` says to open Through the Days first, and no folder, journal, lock, plan or other file is created.

#### Scenario: Journal needs an upgrade or is newer

- **WHEN** the journal uses an older supported schema, or a newer reader version than this `diary` supports
- **THEN** `diary` refuses, names the desktop app as the place to continue, and leaves the journal byte-for-byte unchanged.

#### Scenario: Unfinished restore

- **WHEN** an interrupted restore left its in-progress marker in the data folder
- **THEN** `diary` refuses, leaves the marker and every journal file untouched, and points to the desktop app to finish or undo the restore.

#### Scenario: Not an interactive terminal

- **WHEN** `diary` is started without an interactive terminal, for example with redirected output or a dumb terminal
- **THEN** it refuses before reading the journal and prints only that message.

### Requirement: Writing first in the terminal

`diary` SHALL open today's journal date in the time zone from the preferences, with Morning and Evening slots and writing before the optional check-in. A new entry SHALL exist only after the person's first input, and it SHALL record that time zone. Edits SHALL be saved automatically as acknowledged revisions, and the save state SHALL be shown. Stored titles SHALL be shown but not edited.

#### Scenario: First input creates the draft

- **WHEN** the preference time zone is Pacific/Auckland and the person types the first character in an empty Evening slot
- **THEN** one Evening draft is created for the journal date shown in that zone, and its creation time zone is Pacific/Auckland.

#### Scenario: Opening without typing

- **WHEN** the person opens `diary`, moves between dates and slots without typing, then quits
- **THEN** no entry is created.

#### Scenario: Save failure keeps the text

- **WHEN** a save fails because the disk is full, or reports a conflict
- **THEN** the typed text stays on screen as unsaved, Saved is not shown, and the person can retry; for a conflict, they can choose to reload the saved version.

#### Scenario: Entry open across midnight

- **WHEN** an entry is open while the journal date changes
- **THEN** it stays attached to its chosen date, and a view without an open entry moves to the new date.

### Requirement: Light Markdown writing

`diary` SHALL let the person write paragraphs, headings, bulleted and numbered lists, quotations, code, horizontal rules and emphasis in light Markdown. It SHALL save them as the entry's one authoritative document (`journal-editor`). When the document cannot round-trip exactly, the writing SHALL be read-only in the terminal with an explanation, and the check-in SHALL remain editable.

#### Scenario: Formatted writing reaches the desktop

- **WHEN** the person types a bulleted line `- finish the report`, a quotation `> Small steps count` and `**two calls**`, then opens the entry in the desktop app
- **THEN** the desktop shows a bulleted list item, a quotation and bold text, and its Markdown view shows the same structure.

#### Scenario: Characters typed as text

- **WHEN** the person types text such as `Café & co <3`, a link in square brackets or HTML other than underline and line breaks
- **THEN** it is saved and shown as the characters typed, without creating a link or hidden markup.

#### Scenario: Writing the terminal cannot reproduce

- **WHEN** an entry written in the desktop app holds formatting the terminal cannot reproduce exactly
- **THEN** its writing is shown read-only with a note to edit it in the desktop app; check-in answers can still be changed and saved, and the writing document stays exactly as it was.

#### Scenario: Nesting beyond the limit

- **WHEN** the person nests lists or quotations deeper than the journal allows
- **THEN** the change is not saved, an English message explains why, and the typed text stays on screen for correction.

### Requirement: Complete check-in in the terminal

`diary` SHALL offer the desktop's optional check-in for the entry's slot, writing depth and Gentle view:
- mood and energy from 0 to 10, or unanswered;
- one emotion from the shared catalogue, found by search, or the person's own word;
- intention or actions, small wins, pride and progress;
- what helped, what was learned, a difficulty and the next step.

Unanswered SHALL never be saved as 0.

#### Scenario: Unanswered stays unanswered

- **WHEN** the person clears a recorded mood and leaves energy unanswered
- **THEN** both are saved as no answer, never as 0, and the desktop shows them unanswered.

#### Scenario: Emotion search

- **WHEN** the person types part of an emotion word in the emotion search
- **THEN** matching catalogue words appear with their family. Searching alone saves nothing; choosing a word saves that emotion; Clear removes the choice and keeps scores and the person's own word.

#### Scenario: Morning and Evening questions

- **WHEN** the person opens the check-in of a Morning entry, then of an Evening entry
- **THEN** the Morning offers today's intention and the Evening offers what they did, each followed by small wins, progress, what helped and difficulties, in the desktop's order.

#### Scenario: Gentle view

- **WHEN** Gentle view is on in the preferences
- **THEN** score questions, suggested durations and the completion control are hidden while writing and the other answers stay available, and nothing already recorded is removed.

#### Scenario: Completing an entry

- **WHEN** the person marks an entry complete without writing or without mood and energy
- **THEN** it stays a draft and an English message says what is missing; with writing, mood and energy, it is saved as complete.

### Requirement: Reading in the terminal

`diary` SHALL show, read-only:
- the saved entries of any chosen date;
- recent entries;
- a month calendar marking Morning and Evening entries;
- local search across the same saved fields as the desktop (D-017).

It SHALL also show the weekly review of a chosen week, with editable weekly notes saved as acknowledged revisions. Missing days SHALL be shown neutrally.

#### Scenario: Search covers the whole entry

- **WHEN** the person searches a word that appears only in an entry's difficulty answer
- **THEN** that entry is listed and can be opened, without the list saying which field matched.

#### Scenario: Calendar to a day

- **WHEN** the person moves to the previous month in the calendar and opens a marked day
- **THEN** that date's Morning and Evening entries are shown, and returning keeps the browsed month.

#### Scenario: Weekly notes

- **WHEN** the person edits the notes of a week in `diary` and quits
- **THEN** the desktop's Weekly Review shows the same notes, and a failed save keeps the typed notes on screen.

#### Scenario: Days without entries

- **WHEN** a chosen week or month has days without entries
- **THEN** those days are shown as empty, with no streak, penalty or missing-day warning.

### Requirement: Daily backup at quit

When the person quits `diary` and today's daily backup is due, `diary` SHALL make an encrypted backup in the chosen folder with the backup passphrase. It SHALL record success in the shared backup plan only after the backup is verified and registered. Back up now SHALL be available at any time. A failure SHALL be reported with its cause and SHALL leave the plan unchanged.

#### Scenario: Due backup at quit

- **WHEN** the last successful backup is not today's journal date, a folder is chosen and the passphrase is available, and the person quits
- **THEN** one validated backup is published and recorded, and the desktop app then treats today's backup as done.

#### Scenario: Passphrase not remembered

- **WHEN** the backup plan does not remember the passphrase
- **THEN** `diary` asks for it with hidden input, uses it only for this session, and never writes it to Keychain or any file.

#### Scenario: No backup folder

- **WHEN** no backup folder has been chosen in the desktop app
- **THEN** `diary` says that backups are set up in Through the Days, quits without a backup, and leaves the backup plan unchanged.

#### Scenario: Window closed without quitting

- **WHEN** the terminal window or session closes while `diary` is open
- **THEN** pending input is saved when possible and no backup is attempted.

#### Scenario: Backup fails

- **WHEN** the backup folder is unavailable during the backup
- **THEN** `diary` reports that cause, keeps the journal and earlier backups intact, leaves the plan unchanged, and still lets the person quit.

### Requirement: Terminal privacy

`diary` SHALL show journal content only inside its full-screen view. It SHALL NOT place journal text, answers or the passphrase in any of the following:
- the scrollback;
- standard output or error;
- command-line arguments;
- temporary files, logs or diagnostics;
- the clipboard;
- crash messages.

#### Scenario: Quit leaves no journal text behind

- **WHEN** the person quits `diary`
- **THEN** the terminal returns to its earlier content, and its scrollback holds no journal text or answers; at most a short status without content is shown.

#### Scenario: Unexpected failure

- **WHEN** `diary` fails unexpectedly while an entry is open
- **THEN** the terminal is restored to normal use, and the message quotes no journal text.

#### Scenario: Command-line text

- **WHEN** the person runs `diary` with anything other than `--help` or `--version`
- **THEN** it refuses without opening the journal, so no journal text needs to be typed on the command line.

#### Scenario: Control characters in saved text

- **WHEN** saved journal text contains terminal control characters
- **THEN** they are shown as inert placeholders and cannot change the terminal's state.

### Requirement: Development isolation

Development builds of `diary` SHALL use only `TTD_DATA_DIR` when it is set, or the development data folder, together with the development Keychain item. They SHALL never use the installed app's journal. Release builds SHALL ignore `TTD_DATA_DIR`.

#### Scenario: Development build without an override

- **WHEN** a development build of `diary` starts without `TTD_DATA_DIR`
- **THEN** it uses the com.throughthedays.app.dev data folder and the development backup Keychain item, and never reads or locks the installed journal's folder.

#### Scenario: Release build with an override

- **WHEN** a release build starts with `TTD_DATA_DIR` set
- **THEN** it uses the installed app's data folder and ignores the override, as the desktop release build does.

### Requirement: Terminal display and input

`diary` SHALL be fully usable from the keyboard:
- at 80×24 characters or larger;
- in light and dark terminal themes;
- without relying on colour alone, and with `NO_COLOR` honoured;
- with text typed through dead keys, emoji and input methods.

Shortcuts SHALL not depend on Option, which types characters on many layouts.

#### Scenario: Small window

- **WHEN** the terminal window is smaller than 80×24
- **THEN** `diary` asks for a larger window and keeps pending input; it continues once the window is enlarged.

#### Scenario: Accents and emoji

- **WHEN** the person types `é`, `ê` and `ç` with French dead keys, pastes a long paragraph, or enters joined emoji
- **THEN** the text appears and is saved exactly as entered, with the caret at the end of the input.

#### Scenario: No colour

- **WHEN** `NO_COLOR` is set or the terminal has no colour
- **THEN** selection, focus, unanswered states and errors remain distinguishable by text, bold, underline or reverse video.
