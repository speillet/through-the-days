# Through the Days

*Every day you make it through becomes another page.*

A personal journal for macOS, designed to help you remember your days, notice your efforts, and reflect at your own pace. Your writing stays at the centre; check-ins, scores, and guided exercises are optional.

> **Status: development preview.** The offline journal, reading views and CBT/ACT development flows are implemented. Automated checks pass; original native acceptance and milestone closure are still in progress. There is no notarised release yet, so you build the app yourself (see [Build and run](#build-and-run)). See the [verified development status](docs/development-status.md) for the current branch and remaining work.

## What you can do now

- **Write your way.** Keep a Morning or Evening entry for any date. Writing comes first, with optional check-in answers below it. Choose a quick check-in or the daily journal; one entry is enough.
- **Name how you feel.** Below your writing, use compact 0–10 mood and energy strips and a compact four-quadrant cloud with 72 coloured geometric emotions: the familiar 36-word overview, 18-word family exploration and local search. Pride and perceived progress from 1 to 10 remain optional.
- **Notice what you did.** Note activities, small wins, what helped, what you learned, a difficulty, and a next small step. Every question is optional.
- **Keep your own words.** Entries save as you type, with a clear *Saving…*, *Saved*, or *Couldn't save*. You can view any entry as Markdown.
- **Keep things simple.** Gentle view hides scores, goal counters, keyword statistics and tracking prompts without deleting anything. Missing days stay neutral. Text size is adjustable.
- **Revisit your days.** Browse the calendar, search saved writing, or read one full entry at a time in Book View. Explore trends, write weekly notes, and add private milestones to your timeline.
- **Keep chosen memories.** Looking Back finds dated passages locally, with original-language quotations and links to your writing. **Find by reviewed topic** also retrieves associations you previously accepted in saved analyses, without another AI request. Explicitly pin a literal passage with your own title, then rename, hide or remove its card. Changed or excluded sources stop displaying their old quotations. See [reviewed-topic retrieval](docs/reviewed-topic-retrieval.md).
- **Ask from selected writing.** Ask My Journal reuses local passage search, with explicit sources and optional source-linked answers. AI sending remains disabled until its independent small-model evaluation passes; saved source reading works offline. See [current limits](docs/ask-my-journal.md).
- **Compare recorded patterns.** Personal Patterns compares periods or reported activities locally, keeping Morning and Evening separate and missing data visible. Optional keywords, chosen goal snapshots and plan follow-up reuse their existing definitions. See [methods and limits](docs/personal-patterns.md).
- **Organise your journal.** Add manual tags to an entry or date from Today or Book View. Keep aliases and favourites, rename or merge tags, and use the Tag filter to reopen associated sources.
- **Explore your words locally.** In Keywords & Tags, analyse a word or phrase over chosen dates, inspect exact source passages, or approve your own related forms. Counts, coverage and versions stay separate; optional tag suggestions need your approval.
- **Follow your own goals.** Track elapsed time, reported occurrences or activity days in Goals & Counters. Record lapses explicitly, undo mistakes without losing history, and choose where each goal appears.
- **Reflect and return later.** Use a seven-step CBT thought record, Coping estimate, Positive evidence journal or one of four offline ACT reflections: noticing thoughts, attention to the present, making room for feelings and personally chosen values/actions. Preview the offline exercise library, pause and resume, or explicitly plan a behavioural experiment/small action and record what happened later. Optionally analyse selected journal text with CBT, ACT or Both, inspect a tentative interpretation and follow a chosen target through separate dated attempts. Every AI send needs an exact preview and consent.
- **Recover from mistakes.** Deleted entries stay in Trash for 30 days. Encrypted backups run daily while the app is open, into a folder you choose, and can be restored on another Mac with your backup passphrase.

## How to use it

1. Open **Today**, then choose Morning or Evening. Use the date controls if you are writing about another day, for example just after midnight.
2. Write freely in the area above the check-in. Autosave keeps your draft; press ⌘S to save straight away. Mood, energy, and some writing are needed only if you mark an entry complete.
3. Use any check-in questions below your writing that you find useful, or skip them. **Search emotions** finds all 72 words; a family heading opens its 18 choices. Browsing saves no answer. **Write directly** returns focus to your writing.
4. Before relying on the app, open **Settings → Backups**, choose a backup folder, and set a backup passphrase. Keep the passphrase somewhere safe: backups cannot be restored without it.
5. Use **Calendar** or **My Journal** to find an entry, then open it in **Book View**. Long entries scroll within their page. **Weekly Review** keeps your notes separate from optional local summaries.
6. Explore **The Path So Far** by date range, with optional private milestones. Clear an entry's **Include in insights and timelines** checkbox to omit it from analyses while keeping the original available to read.
7. Open **CBT & ACT Exercises** for manual offline reflection. **Explore with CBT or ACT** on a saved journal entry opens source selection and an approach choice; nothing is sent until you approve the exact preview. A practice path keeps separate dated attempts and optional review without prescribing a daily programme.
8. Use **Looking Back** to search words in a chosen period. **Pin this moment** keeps a local source-linked card only after you confirm its title. **Read original source** opens the entry in Book View. See [Looking Back](docs/looking-back.md) for source permissions and limits.
9. **Ask My Journal** finds passages first, then accepts a separate question. When enabled, preview the exact input before **Send once**. Receiving an answer does not save it; **Save selected answer** keeps only the choices you explicitly retain.

The interface is in **English**. Your journal can be written in **any language**, without automatic translation.

## Coming later

- **Explore:** broader semantic comparisons and private ChatGPT analytics.

The ChatGPT import appears in the sidebar as *Not available yet*. Local comparisons work offline; Ask My Journal model activation awaits its own evaluation.

A [terminal journal](openspec/changes/add-terminal-journal/proposal.md), `diary`, lets you write, check in, reread and back up the same journal from a full-screen terminal window, with no AI, while the desktop app is closed. It is a development preview: every part of its first version is implemented and tested automatically, and its manual acceptance in Terminal.app and iTerm2 is still to be recorded.

## Privacy and AI

The app works locally and offline. It has no app account and sends no journal content automatically. Optional AI requests send only the saved fields you preview and approve. The live journal is stored in `~/Library/Application Support/com.throughthedays.app` and relies on your macOS account and disk protections; the app does not encrypt it. Backups are encrypted with your backup passphrase. The current schema 14 requires a protected upgrade from earlier journals, retaining prior reader barriers, source-linked memories, saved journal answers and the protected extended CBT library. Older apps need their pre-upgrade backup to return to their format. See [emotion discovery and compatibility](docs/emotion-vocabulary.md), the [backup format](docs/backup-format.md) and the [privacy and storage requirements](docs/technical-design.md#103-data-location-and-security).

Optional OpenAI reflection is available for one CBT answer or explicitly selected journal writing/reflection fields, with your own API key in macOS Keychain and an evaluated small model chosen in Settings. Journal analysis has a separately evaluated ACT/Both configuration. Suggestions remain separate from your answers and are temporary unless you explicitly save one; values remain your own words. Weekly Review separates exercises and action-plan outcomes from journal actions and wins; The Path So Far offers an optional CBT and ACT layer. ChatGPT imports remain pending. These are self-reflection tools, not a replacement for professional care. See the [CBT preview](docs/cbt-development.md), [journal-led practice and its limits](docs/cbt-journal-practice.md) and [ACT reflections and follow-up](docs/act-practices.md) and [the offline CBT library](docs/cbt-exercise-library.md).

You can review spelling, grammar and punctuation in Today's writing, Weekly Review notes and seven-stage thought-record answers. The preview names the provider, model and exact text. Claude, OpenAI and OpenRouter each require a separate key and passing correction checks. For OpenRouter, the preview also names the model provider that receives the field. No correction model is enabled yet. You can open local human-support resources at any time. See [Weekly Review](docs/weekly-note-corrections.md) and [thought records](docs/worksheet-answer-corrections.md).

## Build and run

You need macOS 13 or later, the Xcode Command Line Tools, Node.js 22.20 or later, and [rustup](https://rustup.rs) (the pinned Rust toolchain installs itself).

```sh
make setup
make run
```

`make run` builds and opens the release app at `target/release/bundle/macos/Through the Days.app`. Use `make build` to compile without opening it, or `make open` to open an existing build. Quit the running app with ⌘Q before opening a newly built version so that the new binary can start. `make help` lists the shortcuts. These commands use the `make` supplied with the Xcode Command Line Tools; no additional task runner is needed.

For a debug build with a separate development journal:

```sh
make run PROFILE=debug   # Build and open.
make open PROFILE=debug  # Open an existing debug build without recompiling.
```

`make dev` (or `npm run dev`) starts the app with live reloading. Debug and live-reloading builds keep their data in a separate `com.throughthedays.app.dev` folder, so they never open your real journal. Release builds use the regular journal folder. `make build` and `make run` use ad-hoc signing unless you supply `APPLE_SIGNING_IDENTITY`.

The original npm commands remain available:

```sh
npm ci
npm run build:mac
open -n "target/release/bundle/macos/Through the Days.app"
```

Before pushing interface changes, run `make check` (or `npm run verify:ui`): it checks TypeScript and runs the interface/browser suites with the CI settings and a fresh test server. Install the two test browsers once with `npx playwright install webkit chromium`. `npm ci` installs the managed pre-push check when no custom hook is configured; it verifies the clean commit being pushed rather than unsaved local edits. See [CI checks and failure diagnosis](docs/ci-reliability.md) for scope, existing hooks and reports.

### Terminal journal (development preview)

`diary`, the [planned terminal journal](openspec/changes/add-terminal-journal/proposal.md), currently reads entries, edits their writing and check-in, rereads the journal and backs it up. To try it on the development journal, quit the desktop app, then run:

```sh
make terminal-dev
```

It needs a terminal window of at least 80 × 24. ←/→ change the day, `t` returns to today, Tab switches between Morning and Evening, `?` lists the keys and `q` quits.

Enter opens the writing of the slot shown, in light Markdown: `- ` for lists, `> ` for quotations, `**bold**` and `*italic*`. Your text is saved after a short pause, when you press Escape, which returns to reading, and when you quit or close the window. Control-Z undoes and Control-Y redoes, and Control-L draws the screen again. `d` changes the writing depth, and `c` marks the entry complete once it has writing, mood and energy. Writing with formatting the terminal cannot reproduce exactly stays read-only; edit it in the app.

`i` opens the check-in of the slot shown: mood and energy, a word for the feeling, then the Morning or Evening questions, small wins and reflections. Every question is optional. Tab moves to the next question and Page Down, or Control-N, to the next step; Escape saves and returns to reading. A score takes a digit or ← and →, and Delete clears it.

`r` opens the reading views, and `/` goes straight to search: recent entries, the month calendar with its Morning and Evening markers, search over titles, writing, check-in answers, activities, small wins and your own emotion words, and the week with its notes. Tab moves between the views, Enter opens the entry or day shown, and Escape returns to the day. In the week, Enter on Your notes edits them; they are saved like writing.

When you quit with `q` and today's backup is due, `diary` makes it in the folder chosen in Through the Days, with the passphrase remembered in macOS Keychain or, if it is not remembered, one you type twice; that passphrase is kept for the session only and never stored. `b` backs up now. macOS may ask whether `diary` can use the Keychain item, again after each rebuild; over SSH, the passphrase is asked for instead. Closing the window without quitting makes no backup, and Through the Days then makes it when it next opens.

A development build reads `TTD_DATA_DIR` when it is set, or the `com.throughthedays.app.dev` folder, never your journal. It refuses while Through the Days has that journal open, and it never creates, upgrades or restores a journal. `make install-terminal` installs a release `diary` in `~/.local/bin`, which opens your real journal; it is not needed for trying it out.

`npm run check`, `npm test`, `npm run test:e2e`, and `npm run test:rust` remain available separately; [the specification workflow](docs/specification-workflow.md) explains how changes are planned and verified.

## Learn more

| You want to… | Read |
|---|---|
| Understand the full product and feature requirements | [Detailed product reference](README_THROUGH_THE_DAYS.md) |
| See what comes next | [Development roadmap](docs/roadmap.md) |
| Understand the architecture, storage, and data contracts | [Technical design](docs/technical-design.md) |
| Understand backups and recovery | [Backup format](docs/backup-format.md) |
| Develop or contribute to the project | [OpenSpec workflow and tooling](docs/specification-workflow.md) |

See also the [license](LICENSE).

Semantic topic review has an independently evaluated small-model configuration.
Connect OpenAI, choose the tested model and preview selected journal fields before
each request. Local keywords, tags, goals and journal use work offline.
See [semantic topics](docs/semantic-topics.md).
