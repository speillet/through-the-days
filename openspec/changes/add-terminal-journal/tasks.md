# Tasks for the terminal journal

Status: D-032 to D-037 confirm the scope on 3 December 2026. Tasks 1.1–1.2 (the shared host boundary, without desktop behavior change) and 2.1–2.3 (a read-only `diary` with refusals in both directions, Make targets and CI) are delivered, with the evidence in docs/development-status.md. Tasks 3.1–3.2 (the light Markdown dialect and its shared fixture), 4.1–4.3 (writing, depths, Gentle view and completion), 5.1 (the complete check-in), 6.1 (recent entries, the calendar, search and the weekly review with its notes) and 7.1 (the backup at quit and Back up now) are delivered too. For task 8.1, the synthetic acceptance journal, the automated checks of the real binary and the manual protocol ([docs/terminal-acceptance.md](../../../docs/terminal-acceptance.md)) are ready. Every manual check has a result in Terminal.app (docs/development-status.md); none has been run in iTerm2 yet, so tasks 8.1 and 8.2 remain unchecked. Use only development builds and synthetic journals until the person explicitly approves installing a release `diary` for their own journal.

## 1. Shared host boundary, without desktop behavior change

- [x] 1.1 Move data-folder resolution, the restore marker, ownership locking and the backup Keychain item into `crates/journal-host`, with re-exports in the desktop shell.
  - Verify that every existing Rust, Vitest and end-to-end suite passes without test edits.
  - Verify that the moved tests pass in the new crate.
  - Add a test that `APP_IDENTIFIER` equals the `tauri.conf.json` identifier.
  - Add a two-process lock test.
- [x] 1.2 Add `BackupPlan::is_due`, `BackupPlan::record_success` and `Entry::draft_in` to journal-core, and use them from `Journal::backup_if_due` and the desktop daily backup.
  - Verify the unchanged desktop backup tests.
  - Add unit tests for the due rule across midnight in the preference time zone.
  - Add a test that `draft_in` records Pacific/Auckland.

## 2. A read-only `diary` with refusals in both directions

- [x] 2.1 Create the terminal crate and its launch path: ownership before any read, refusal before raw mode, alternate screen, panic hook, and only `--help` and `--version` arguments.
  - Verify with integration tests on temporary folders:
    - a missing folder or journal creates nothing;
    - a held lock gives a refusal and leaves the folder byte-identical;
    - a restore marker gives a refusal;
    - older, newer and damaged journals are refused and stay unchanged;
    - a non-interactive terminal is refused.
  - Verify that the desktop's refusal message names both programs.
- [x] 2.2 Deliver date and slot navigation with the read-only document reader, the control-character sanitiser, quit, and the 80×24 and `NO_COLOR` displays.
  - Verify with `TestBackend` view tests at 80×24 and 120×40, and that quitting leaves no journal text on the normal screen.
- [x] 2.3 Add the Make targets (`terminal`, `terminal-dev`, `install-terminal`) and a macOS CI job running clippy and tests for the host and terminal crates.
  - Verify the CI job on the PR.
  - Verify that `make terminal-dev` uses the `.dev` folder or `TTD_DATA_DIR`.
  - Document development use in README.md.

## 3. Markdown round trip

- [x] 3.1 Implement the terminal's light Markdown dialect (`render`, `parse`, `editable_text`) in the terminal crate.
  - Verify with unit tests for every allowed node and mark, escapes, literal links and HTML, empty paragraphs and breaks, documents that must stay read-only, and the nesting-limit refusal.
  - Add property tests showing that any typed text becomes a valid document that reopens for editing unchanged, and that arbitrary text never panics.
- [x] 3.2 Share a fixture of canonical texts and their documents between the terminal and the desktop.
  - Verify that cargo tests read every text back exactly and that journal-core saves every document.
  - Verify with a Vitest test that the desktop editor opens every document exactly (`canEditExactly`), covering backtick code lines, heading breaks, consecutive breaks, lists starting at 0 and every mark.

## 4. Writing in the terminal

- [x] 4.1 Run the text-area spike (CJK and emoji widths, a 50,000-word entry, remapped undo and redo), then record the chosen widget in design.md and verify the spike results in the PR.
- [x] 4.2 Deliver writing with draft creation on first input, autosave of acknowledged revisions, save states, conflict reload, saving pending writing when the terminal closes, and read-only writing whose depth and completion still save with the document unchanged.
  - Verify with integration tests:
    - write, autosave and reopen;
    - opening without typing creates nothing;
    - a failed save keeps the text;
    - after another save of the entry, a read-only document is byte-identical. This slice saves depth and completion; task 5.1 repeats the check for check-in saves;
    - closing the terminal while writing saves the text and releases the data folder.
  - Verify a desktop reopen of the same entry through the public journal API.
- [x] 4.3 Apply writing depths, Gentle view and the explicit completion action.
  - Verify with fixture tests against the desktop's TypeScript rules, and with view tests for Gentle view and the missing-answer completion message.

## 5. Complete check-in

- [x] 5.1 Deliver mood and energy as 0–10 or unanswered, emotion search over the shared catalogue with Clear and the person's own word, the stage order by slot, actions, small wins, pride, progress and reflection answers, also on entries whose writing is read-only in the terminal.
  - Verify with unit and view tests:
    - unanswered is never saved as 0;
    - searching saves nothing;
    - Morning and Evening order matches the desktop;
    - answers save independently and reopen in the desktop format;
    - a check-in save keeps read-only writing byte-identical.

## 6. Reading

- [x] 6.1 Deliver recent entries, the month calendar with Morning and Evening markers, local search over the D-017 fields, and the weekly review with editable notes saved as acknowledged revisions.
  - Verify with tests for:
    - a match found only in a reflection answer;
    - calendar month preservation;
    - neutral empty days;
    - notes saved, and kept on screen after a failed save.

## 7. Backup

- [x] 7.1 Deliver the due backup at quit and Back up now.
  - The passphrase comes from the session, the Keychain item when remembered, or hidden input typed twice, and is never written to Keychain.
  - Success is recorded only after verification and registration; failures leave the plan unchanged.
  - Verify with fake-Keychain integration tests:
    - `verify_backup` passes;
    - the plan is updated once and the desktop due rule then reports not due;
    - a missing folder and an unreadable plan leave the plan bytes unchanged;
    - development builds use the development item.

## 8. Integrated acceptance and specification reconciliation

- [ ] 8.1 Record manual acceptance with development builds and synthetic journals only:
  - Terminal.app and iTerm2;
  - 80×24 and resizing;
  - light and dark themes, and `NO_COLOR`;
  - French dead keys, joined emoji, Japanese input, a long paste;
  - each Keychain dialog answer, and SSH;
  - refusal in both directions;
  - closing the window mid-edit;
  - a VoiceOver smoke check.
  - Record the actual results and limits in docs/development-status.md.
- [ ] 8.2 Reconcile the final behavior with D-032 to D-037, README, roadmap, acceptance coverage and the decision register.
  - Sync only verified deltas into main specs.
  - Run `npm run spec:validate` and the archived-change check, and report the commands and results in the PR.

## Workflow follow-up

- Archive only after the terminal behavior and its acceptance evidence are delivered. Keep unfinished acceptance explicit.
- Installing a release `diary` that opens the person's real journal is a separate step, done only with their explicit approval.
