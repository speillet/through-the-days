# Terminal journal acceptance

This is the manual acceptance of `diary` (task 8.1 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md)). It is run once in Terminal.app and once in iTerm2. Results are recorded in [development status](development-status.md); they are kept as found, with their limits, and not rounded up to a pass.

The automated part already runs the real development binary on a pseudo-terminal (`apps/terminal/tests/acceptance.rs`, `tests/backup.rs`, `tests/hangup.rs`):
- shrinking the window below 80×24 and enlarging it, with the text being typed kept;
- `NO_COLOR`;
- accents, a joined emoji and committed Japanese text;
- a 1,500-line paste;
- refusal in both directions between separate processes;
- closing the terminal while writing;
- the backup at quit with a typed passphrase.

What it cannot check is what a person sees and types in a real terminal app. That is listed below.

## Safety

- Use only development builds and the synthetic journal made below. Never point `diary` or the desktop app at your real journal for these checks, and do not install a release `diary`.
- The Keychain checks use the development item `com.throughthedays.app.dev.backup` only, created and removed with the commands given. Never touch `com.throughthedays.app.backup`, the release item.
- Content is fictional; anything you type during the checks stays in the temporary folder.

## Setup

1. In a checkout that holds the terminal journal (this branch, or main once it is merged), run `make terminal-acceptance`, or `make terminal-acceptance REMEMBER=1` for the Keychain checks (section E). The first run builds `diary` and can take a few minutes. It copies the development `diary` into a new temporary folder and prints the command to start it on a new synthetic journal there, for example:

   ```sh
   TTD_DATA_DIR="/var/folders/…/diary-acceptance.AbCd12/journal/data" "/var/folders/…/diary-acceptance.AbCd12/diary"
   ```

   The journal holds:
   - today's Morning, in French, with a quotation, a list and the joined emoji 👩‍💻;
   - yesterday's Evening, in Japanese;
   - a long entry three days ago;
   - writing five days ago that the terminal shows read-only;
   - check-in answers and this week's notes.

   Backups go to the `Backups` folder beside it.
2. Keep that command; each section below starts `diary` with it unless it says otherwise.
3. When you are done, delete the `diary-acceptance.…` folder.

## Checks

For each check, note the result in Terminal.app and in iTerm2: as expected, or what happened instead.

### A. Window size

| # | Steps | Expected |
|---|---|---|
| A1 | Start `diary` in a window of at least 80×24. | Today's date, Morning and Evening, the French entry with its quotation and list, the footer of keys. |
| A2 | Press Enter, type a few words, then shrink the window below 80 columns or 24 rows. | Only "Enlarge this window to at least 80 × 24…" and "Your writing is kept. Control-Q quits."; no journal text. |
| A3 | Enlarge the window again. | The editor comes back with the words typed, caret at their end. |
| A4 | Resize while reading a long entry (← three times, Morning). | The text rewraps; nothing is lost or drawn over. Control-L redraws if anything looks wrong. |

### B. Themes and colour

| # | Steps | Expected |
|---|---|---|
| B1 | Use a light profile, then a dark profile. | Headings, the selected slot, the focused question, hints and errors are all readable in both. |
| B2 | Quit, then start with `NO_COLOR=1` before the command. | No colour at all; the selected slot and the chosen score are in reverse video, the focused question is underlined, errors are bold. |

### C. Typing

| # | Steps | Expected |
|---|---|---|
| C1 | With the French keyboard, in the editor, type é, è, à, ç, then dead keys: ^ then e (ê), ¨ then i (ï). | Each character appears once, as typed, caret after it. |
| C2 | Type ` « Petit à petit » ` with the French quotation marks. | Saved and shown as typed. |
| C3 | Insert 👩‍💻 and 👍🏽 from the Character Viewer (Control-Command-Space). | Each shows as one emoji; the caret is right after it; Backspace may remove it in parts (known limit). |
| C4 | Switch to the Japanese input method (Romaji), type `kouenwosanposita`, convert and confirm. | The candidate window appears next to the caret; 公園を散歩した is inserted once. |
| C5 | Copy a few pages of text from another app and paste them into the editor. | The whole text arrives at once, with its line breaks, and is saved. |
| C6 | Press Option with letters in the editor (for example Option-e on a US layout, Option-( on French). | Characters are typed; no shortcut fires. |
| C7 | Escape, then reopen the entry in the desktop app (section F's command, with `diary` closed). | The same characters, words and line breaks. |

### D. Reading and the check-in

| # | Steps | Expected |
|---|---|---|
| D1 | `i`, answer a few questions, Escape. | Answers are saved and shown under their questions. |
| D2 | `r`, then Tab through Recent, Calendar, Search and Week; search `散歩`, then `fatigue`. | Each view reads as on screen; the Japanese and the difficulty answer are found. |
| D3 | ← to five days ago, Evening. | "This writing has formatting diary cannot reproduce exactly…"; Enter does nothing. |

### E. Backup and Keychain (`make terminal-acceptance REMEMBER=1`)

Create the development Keychain item first, with a fictional passphrase:

```sh
security add-generic-password -s com.throughthedays.app.dev.backup -a backup-passphrase -w 'synthetic acceptance passphrase'
```

| # | Steps | Expected |
|---|---|---|
| E1 | Press `b`. | macOS asks whether `diary` may use the item (the dialog may open behind the window); `diary` shows "Waiting for macOS Keychain…". |
| E2 | Answer **Deny**. | `diary` says Keychain did not give the passphrase and shows the two hidden fields; type it twice: one • per character, then "Backup saved." |
| E3 | Quit, start again, `b`, answer **Allow**. | "Backup saved." without typing; a second `b` in the same session asks nothing. |
| E4 | Quit, start again, `b`, answer **Always Allow**. | "Backup saved."; the next start asks nothing (until `diary` is rebuilt, which asks again: known limit). |
| E5 | Start again, `b`, and leave the dialog unanswered; press Escape in `diary`. | The two hidden fields appear; the backup works with the typed passphrase. |
| E6 | With a new synthetic journal whose backup is due, press `q`. | The backup is made before `diary` closes; the line after it says "Today’s backup was saved." |
| E7 | Over SSH: enable Remote Login, `ssh localhost`, start `diary` with the same command, press `b`. | Keychain cannot be used; the passphrase is asked for, and the backup is made. |
| E8 | In Terminal.app, turn on Terminal › Secure Keyboard Entry while typing the passphrase. | Typing still works; other apps cannot read the keys. |

Remove the item afterwards:

```sh
security delete-generic-password -s com.throughthedays.app.dev.backup -a backup-passphrase
```

### F. One program at a time

Start the development desktop app on the same synthetic folder: `TTD_DATA_DIR="<the data folder>" npm run dev`.

| # | Steps | Expected |
|---|---|---|
| F1 | With the desktop app open, start `diary`. | "Your journal is already open in Through the Days or diary. Quit the other program, then run diary again."; nothing changes. |
| F2 | Quit the desktop app, start `diary`, then start the desktop app. | The desktop app says "This journal is already open in Through the Days or diary. Quit the other program, then try again." |
| F3 | Quit `diary`, then retry in the desktop app. | The desktop app opens the journal, with what was written in `diary`. |

### G. Closing and privacy

| # | Steps | Expected |
|---|---|---|
| G1 | Type in the editor and close the window at once (red button or Command-W, confirming). | Starting `diary` again shows the text saved; no backup was made (the backup plan's date is unchanged). |
| G2 | Quit with `q`, then scroll back in the window. | Only what was there before, "diary closed your journal." and the backup line; no journal text. In iTerm2, note what Instant Replay keeps. |

### H. VoiceOver

| # | Steps | Expected |
|---|---|---|
| H1 | Turn on VoiceOver (Command-F5), read the screen, open the editor and type. | Note what VoiceOver reads and whether it follows the caret. The desktop app remains the accessible interface; limits here are expected and recorded, not fixed. |

## Recording

Copy the tables' results into development status, under the terminal acceptance section, with the macOS, Terminal.app and iTerm2 versions and the keyboard layouts used. Task 8.1 is checked only once every row has a recorded result; rows that cannot be run, such as SSH without Remote Login, are recorded as not run, with the reason.
