# Product decisions and open questions

Confirmed choices refine the original README v0.6 and remain in force in the consolidated v0.7. Draft recommendations remain distinct from confirmed decisions. All entries below originate in the specification interview on 22 November 2026.

## Confirmed decisions

| ID | Decision | Consequence |
|---|---|---|
| D-001 | Personal use on the owner's Mac first; wider distribution is a separate milestone. | The MVP needs a launchable Mac app, not accounts or a hosted service. |
| D-002 | Default to the current civil date; allow explicit correction, including the previous date after midnight. Preserve historical journal dates across time-zone changes. | Date and slot are explicit entry properties. See ADR 0001. |
| D-003 | Retain deleted entries in local trash for 30 days, with restoration and explicit permanent deletion. | Deletion is a lifecycle transition; recovery must respect the two-slot constraint. |
| D-004 | Use macOS session/disk protections for the MVP; the application does not encrypt its live SQLite database or provide a separate vault password. | Describe protection accurately; FileVault availability is not guaranteed by the application. |
| D-005 | Include encrypted local backup and tested restore before real personal use. | Advance backup/restore from phase 6 into the first usable milestone. See ADR 0002. |
| D-006 | Encrypt backups with a dedicated portable passphrase, optionally remembered in macOS Keychain. | A clean Mac can restore a backup with that passphrase; the live journal still has no application vault password. |
| D-007 | Back up daily while the app is open; catch up at the next launch when it was closed. | The MVP needs no background service. Catch-up records the current recoverable state, not invented snapshots for missed days. |
| D-008 | Every in-app LLM assistant must be supportive without being a yes-man: challenge evidenced errors and unsupported conclusions with kindness, calibrated uncertainty, and self-correction. | One shared policy applies to CBT, journal questions, generated interpretations, and every provider adapter (D-018); acceptance checks must test dialogue stance, not just output structure. |
| D-009 | Keep the 30 latest validated encrypted backups, in a folder chosen in the app. | Prune only after a replacement succeeds; independently retained copies and the 30-day trash policy remain separate. A registered backup whose recorded time lies before 1970 or after 9999 is not a validated backup: it is neither listed nor deleted and does not hold back pruning ([issue #23](https://github.com/speillet/through-the-days/issues/23)). |
| D-010 | Include recorded scores from saved drafts as well as completed entries in descriptive statistics. Confirmed 23 November 2026. | Show per-metric observation counts and distinct recorded days; missing values are never zero. |
| D-011 | Keep separate Morning/Evening calendar markers, explicit neutral numeric values and independently chosen emotion labels. Confirmed 23 November 2026. | A score of 5 on either axis has no strong quadrant colour; labels never overwrite scores. |
| D-012 | Book View shows one entry per page, with scrolling for long text, adjustable text size and a preserved reading position. Confirmed 23 November 2026. | Render each document once in full, preserve text selection, and retain the entry/position across navigation and resize. |
| D-013 | Confirm the manual seven-step thought record: situation; emotions and optional intensity 0–10; automatic thought; supporting facts; qualifying facts/exceptions; a believable balanced thought; feelings afterwards and an optional small step. Confirmed 25 November 2026. | Use the English questions in the CBT design. Skip, Pause and Return to Journal stay available; unchanged emotions are not failure. This order supersedes the abbreviated fictional walkthrough. |
| D-014 | Worksheets and action plans use a 30-day restorable trash period, followed by permanent deletion. Keep timestamped correction history until permanent deletion. Confirmed 25 November 2026. | Deleting a worksheet never deletes its source journal entry. Exclude trashed records from active derived views; independently retained encrypted backups remain separate. |
| D-015 | CBT review reminders are off by default. An explicitly enabled reminder appears once inside the app at the first check-in after its chosen due time; Skip dismisses it without an outcome or repetition. Confirmed 25 November 2026. | Use at most one internal reminder per plan, with no macOS notifications in this slice. A reminder never confirms an action on the person's behalf. |
| D-016 | Keep stored display preferences that cannot be read unchanged: a backup copies them exactly as stored, and a restore brings them back unchanged. Confirmed 25 November 2026. | The app shows the defaults and offers Reset display settings meanwhile; display preferences never stop a backup, a safety backup or a pre-migration backup. |
| D-017 | Journal search covers the whole saved entry: title, writing, the six reflection answers (intention, proud of, difficulty, next step, what helped, learned), action and small-win text, and the person's own emotion word. Confirmed 25 November 2026 ([issue #54](https://github.com/speillet/through-the-days/issues/54)). | Results do not show which field matched. Insight reports read only wins included in insights, as their win filters do. |
| D-018 | AI assistance uses remote providers with the person's own API key, kept only in macOS Keychain: Claude first, then OpenAI, then OpenRouter. There is no local model adapter. For each provider the person chooses a tested model in Settings, with a default (Claude Opus 5.5 for Claude). Confirmed 29 November 2026. | Replaces the roadmap's local Ollama adapter; every AI request leaves the Mac and needs its own consent, and nothing uses AI without a saved key. See [ADR 0004](adr/0004-use-remote-ai-providers-with-the-persons-own-key.md) and add-ai-providers-and-corrections. |
| D-019 | Writing corrections fix spelling, grammar and punctuation only, on request, in Today's writing, Weekly Review notes and CBT worksheet answers. Every request shows exactly what will be sent and needs its own consent; the person accepts or rejects each correction; accepted corrections leave the text the person's own, with no AI mark. Confirmed 29 November 2026. | Corrected text keeps its language; only technical request metadata is kept; titles, reflection answers, actions and wins are not offered corrections. |
| D-020 | Each AI request carries one field; the send preview shows the length of what will be sent; the app sets no spending cap of its own, since requests are billed to the person's key. Confirmed 29 November 2026. | Resolves O-005's context and cost limits; the person controls spending through their provider account. D-023–D-024 introduce a narrow multi-source exception for journal-led CBT analysis only; corrections and one-answer CBT help retain this original boundary. |
| D-021 | AI request records are kept device-locally outside the journal and are neither backed up nor restored; a refused request is reported as refused and never retried on another model. Confirmed 29 November 2026. | No journal schema change for AI: the metadata-only records live in `ai-requests.jsonl` in the data folder, and erasing app data removes them. A refusal leaves the text unchanged with an English message; only tested models ever produce corrections, so no server-side refusal fallback is used. |
| D-022 | France is the country for CBT acute-distress support resources. Confirmed 29 November 2026. The user authorises small synthetic OpenAI API tests using small models. | CBT displays verified French human-support resources; the country is named explicitly. This does not settle crisis interpretation on the mechanical writing-corrections surface. |
| D-023 | CBT should start from the person's journal inputs: one Morning/Evening entry or selected inputs on several days, analysed for possible recurring thinking cycles that can inform chosen exercises and continued practice. Clarified 30 November 2026. | Adds the journal-led CBT flow in add-journal-led-cbt-practice. The current one-answer assistant and blank worksheets do not already deliver this goal; reuse their exercise and persistence capabilities. Hypotheses remain corrigible interpretations, not established diagnoses. |
| D-024 | Journal-led CBT analysis is on request, from the current entry or a chosen period, with source selection and an exact preview before each send. Confirmed 30 November 2026 in response to the activation question. | No background therapeutic scan or automatic upload. Explicitly selected multiple saved text fields can be sent together on this surface; this does not widen any other assistant's context or replace fresh per-request consent. |
| D-025 | CBT follow-up uses a flexible path with dated attempts and optional next review, rather than a programme prescribing an initial duration and stages. Confirmed 30 November 2026 in response to the follow-up question. | Preserve separate earlier predictions, observations and lessons across days; allow pause, exercise changes and another attempt without mandatory cadence, invented outcomes or automatic completion. Implemented storage and technical bounds are documented engineering choices, separate from this product decision. |

| D-026 | The check-in should feel more inviting, using dial-like feeling/energy selection and an energy colour progression from red at low energy to green at full/high energy. Requested 1 December 2026. | Presentation follows the existing independent nullable 0–10 scores and emotion vocabulary (D-010/D-011). Geometry and family-wheel navigation are engineering choices; colour adds no health/performance grade or automatic answer. |

## Inherited requirements

The README already fixes the offline-first Tauri 2 + React/TypeScript + Rust + SQLite architecture, English-only first-party copy, multilingual user text, two entry slots per date, skippable reflection, independent mood and energy, optional pride, and no automatic uploads. The first usable journal precedes reading views, CBT, goals, ChatGPT analytics, and Hugo exports.

## Engineering proposals

These engineering choices make acceptance cases precise; they are not additional user-approved product choices. The automated suites cover the first five choices. See [actual evidence and remaining acceptance](acceptance-coverage.md#milestone-1-evidence); milestone 1 is not yet archived.

- Autosave acknowledges a revision only after the complete entry aggregate commits. Recovery promises the last acknowledged revision; unsaved edits remain visibly pending and are retained for retry after a failure. Proposed with [issue #7](https://github.com/speillet/through-the-days/issues/7): a view whose input is not saved yet stays open, with a notice, when another view, date, slot or week is chosen, and a close, quit, restore or erasure refused for input that is out of sight opens it instead of asking to wait for Saved.
- Autosave never silently marks an entry complete. Writing-only drafts remain readable. An explicit completion action validates the README predicate; edits that invalidate it return the entry to draft without discarding content.
- Capture the creation time zone as context while preserving the chosen journal date. An entry open across midnight stays attached to its chosen date; a Today view with no open entry moves on to the new date.
- A trash restore into an occupied date/slot reports a conflict without overwriting either record. Permanent deletion removes the entry's retained live-store data; independent backup snapshots can retain an earlier copy.
- Tiptap holds a single canonical document; Markdown is derived for review and copying. Chart libraries are selected in milestone 2.

Implementation choices adopted in milestone 1, also engineering proposals rather than product decisions:

- Each entry is stored as one validated aggregate ([ADR 0003](adr/0003-store-each-entry-as-one-validated-aggregate.md)).
- The backup plan (folder, last success, Keychain choice) is device-local and outside the journal, so a restore never changes backup settings.
- Before a restore replaces a journal that has entries, weekly notes or milestones, the app makes a safety backup when a folder and passphrase are available. Entries in the trash count; a generated weekly summary alone does not, as it is rebuilt from entries. If the current journal cannot be read, restoring without that safety backup needs explicit confirmation. A journal that cannot be opened at launch can be restored from a backup; the unreadable file is kept aside, never deleted.
- Daily backups are attempted at launch, every 10 minutes and when the window regains focus while the app is open. After a failed automatic attempt they pause for an hour unless the folder or passphrase changes; Back up now always runs.
- Gentle view hides score panels, suggested durations and the completion control. Drafts remain complete records of what was written, and leaving Gentle view restores every control.
- Interface text size can be set to 100, 115, 130 or 150%, independently of layout spacing.
- Journal dates run from 1 January 0001, the first date a date field accepts, to 31 December 9999, the last with a four-digit year. Day, week, month and range steps stop at those limits, and a typed date outside them is ignored. A view that fails is replaced by a recoverable message while navigation and save protection remain. Known limit: a range that ends in year 1 can still start in year 0000, in the Trends and Today timelines and in The Path So Far, whose Earlier range checks only a preset range's end date. Those days can be opened in Today, and the journal accepts entries saved there.
- Development builds use a separate com.throughthedays.app.dev data folder and Keychain item.
- The installed app runs as one copy: launching it again brings the open window forward, and the new launch exits before it opens the journal. Development builds are not limited, because the single-instance guard is keyed to the app identifier they share with the installed app; their separate data folder keeps them away from the real journal.
- Supported window close and application Quit wait for acknowledged saves. A missing renderer reply, timeout, event failure or timer failure keeps the app open and permits retry rather than approving exit.
- Known limit: quits started by macOS itself (Dock, app switcher, logout or shutdown) skip the flush-before-quit request. Acknowledged revisions are durable, and the interface saves pending input when the window loses focus.

## Backup policy details

O-001 is resolved by D-006; daily frequency and catch-up are resolved by D-007. Backup retention is resolved by D-009. The [backup contract](backup-format.md) specifies native destination selection, validated publication, safe passphrase changes and recovery. Existing backups retain their original passphrase; a changed credential applies to future snapshots. The 30 latest validated backups are a count, independent of the 30 days confirmed for trash.

If the backup credential is unavailable, request it and show that backup is pending; journal writing remains usable. Never report a successful daily backup until one has completed.

## Deferred interview branches

| ID | Question | Trigger |
|---|---|---|
| O-002 | Resolved by D-010: include saved scored drafts, state each metric's observation count and date coverage. | Resolved for milestone 2. |
| O-003 | Resolved by D-011: separate slots, neutral numeric markers and independent emotion labels. | Resolved for milestone 2. |
| O-004 | Resolved by D-012: one complete entry per page with scrolling, text selection, text size and stable position. | Resolved for milestone 2. |
| O-005 | Partly resolved by D-018 (no local model; tested models chosen in Settings) and D-020 (one field per request, no app spending cap). D-022 settles France for CBT resources. Still open: whether a correction request on text that indicates an acute crisis also shows crisis-support guidance. | Before CBT suggestions. |
| O-006 | Should an avoid-mode counter default to completed 24-hour intervals or local calendar days? | Before goal-counter design. |
| O-007 | Which operating systems, architectures, signing identity, and distribution channel must the public release support? | Before milestone 6 distribution work. |
| O-008 | Which ChatGPT export versions and bounded import sizes are supported? | Before implementing import. |
| O-009 | Resolved by D-009 and the [backup format](backup-format.md): a folder chosen in the app, the 30 latest validated backups, and new passphrases applying to future backups only. | Resolved in milestone 1. |
| O-010 | Specify retrieval offsets/normalisation, bounded context, and minimum evidence for descriptive patterns. | Before P2 source-backed insights. |
| O-011 | Specify private JSON schema versions, conflict-resolution UX, selected-content boundaries, and destination/protection defaults. | Before private portability. |
| O-012 | Review wording and bounded steps for the extended offline exercise library. | After the original manual exercises work, before P2 templates ship. |

Decisions about backup retention must explain its interaction with trash and permanent deletion. Thirty-day trash retention does not imply erasing older encrypted backups, and ordinary deletion does not guarantee forensic erasure.

## Appendix incorporation

The user requested incorporation of useful appendix ideas on 22 November 2026. The [assessment](appendix-integration.md) identifies retained refinements and deferred P2 work. This authorises updating the plans, not claiming features or clinical benefit are delivered. D-001–D-007 and per-request remote consent remain unchanged.

- Perceived progress is optional and independent; depth changes preserve the same entry.
- Experiments extend existing action plans; small-win promotion is explicit and counted once.
- Weekly reviews and long-range views reuse source queries and metric definitions.
- Looking Back, Ask My Journal, Personal Patterns, extended templates and private portability remain in their specified later milestones.
- Design the retrieval offset/normalisation and minimum-evidence rules before P2 insights; review extended template wording before delivery.
- Specify private JSON version/conflict handling before portability. Source fingerprints do not authorise retaining deleted text.
