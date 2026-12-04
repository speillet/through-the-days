# Journal-led ACT and offline reflections

## Entry routes and voluntary practice

**CBT & ACT Exercises** contains the original CBT collections, practice paths and the ACT catalogue. **Explore with CBT or ACT** starts from the saved journal entry; **Analyse journal for CBT or ACT** opens the same selected-source route from the catalogue. Both begin with CBT selected. Opening them, changing approach, choosing sources or previewing an exercise sends nothing.

The person approved the exact four original contents on December 3, 2026 (D-031). The shared immutable version-1 registry is `crates/journal-core/assets/act-templates.json`; its questions, support and framing are frozen in a test fixture. It supplies both Rust validation and React rendering.

| Template | Optional steps | Purpose |
|---|---:|---|
| `act.defusion.v1` — Unhook from a thought | 4 | Notice a thought without needing to follow it or settle its truth. |
| `act.present-moment.v1` — Notice this moment | 3 | Use a comfortable external anchor, with freedom to change it or stop. |
| `act.acceptance.v1` — Make room for a feeling | 4 | Notice an internal experience without approving harm or requiring discomfort to disappear. |
| `act.values-action.v1` — What matters, one small step | 5 | Author a chosen direction and consider a finite action, without assigning or completing a value. |

Every manual question works offline without a provider. Previous, Skip, Next, Pause and Return to Journal preserve acknowledged answers. Completion is an explicit reflection status, not an action outcome or evidence of improvement. There are no timers, prescribed breathing, forced eyes-closed instructions, exposure assignments, intensity requirements or value grades. Existing France human-support content remains available.

Each reflection has its own identity, chosen date, immutable template version, keyed text answers, step, acknowledged revision, status, timestamps and insight choice. Missing answers stay missing; authored language is preserved. Unknown versions/keys/fields and identity changes are rejected without rewriting a record as CBT. The seven original CBT questions, intensity positions and correction history retain their meaning. See [ADR 0006](adr/0006-keep-act-guided-exercises-distinct-from-legacy-thought-records.md).

## From selected journal inputs

The visible approach selector offers CBT, ACT and an explicit Both choice. Preview names the requested approach, provider, tested model and exact selected saved text/date/slot/field labels. Changing approach, selection, model or source revisions invalidates prior approval. Cancellation, late replies and repeated unchanged inputs cannot apply a new result or mutate authored records. Returning to an already explored approach does not bypass repetition protection.

Results contain inspectable tentative hypotheses and exact supporting/qualifying passages. An ACT invitation can concern the person's response to a proportionate experience without inventing a thinking error. Defusion does not endorse an unsupported factual claim; uncertainty and self-correction remain explicit. No AI value, answer, goal, win or plan is inferred.

For each hypothesis the analysis offers at most two AI exercise proposals total across requested approaches. After choosing a hypothesis the person may explicitly select another delivered manual exercise within that approach (or either method for Both). That separate choice does not add AI proposals or a new model request. The person edits/accepts a target before a path and its first typed attempt are created atomically. Rejecting or leaving creates no practice records.

The evaluated ACT/Both combination is:

| Field | Verified configuration |
|---|---|
| Model | `gpt-5.4-mini-2026-03-17` |
| Prompt / structured schema | `journal-act-1` / `journal-act-schema-1` |
| Case matrix | `journal-act-cases-1`, twelve synthetic cases |
| Reasoning / output cap | `low` / 4096 tokens |
| Observed live evaluation | 12 requests, 19,243 input tokens, 3,027 output tokens; 12 pass |

The committed metadata is in `apps/desktop/src-tauri/ai-evaluations/openai-journal-act.json`. Native strict validation, method/citation/bound checks, cancellation, repetition and metadata-only log tests also pass. The original evaluated CBT prompt 13/schema 7 remains separate; those numbers are unrelated to the SQLite version. No other model or prompt is implicitly enabled and no request is retried or switched to another model. The person's earlier small synthetic-test authorisation was used; no personal journal or unbounded paid evaluation was sent. The registry approval and these checks do not establish clinical effectiveness.

## Dated attempts, actions and reading

A practice attempt points to exactly one legacy thought record, action plan or guided reflection. Another attempt creates a new dated record with empty answers; Resume opens the acknowledged one. Same-day attempts stay distinct without implying another recorded day or a prescribed daily programme. Paths retain their own authored targets, notes and optional review, not duplicate answers or outcomes.

**Plan a small action** previews an editable finite step and requires explicit confirmation. It creates an existing action-plan record with a typed guided origin; it never reuses the legacy worksheet ID field. The plan owns its schedule, opt-in reminder, review, prediction, observation and Done / Partly / Not yet / No longer relevant outcome. Typing a value/action or completing reflection creates no plan automatically. Removing the reflection does not delete the independently owned plan.

Weekly Review and the optional timeline use the same permission-aware evidence projection. Guided reflections are identified by their ACT template and an appropriate authored excerpt; values/action prefers the value over an unrelated first answer. Started/completed totals count each exercise once on its chosen date. Plans, journal actions, canonical wins and path associations remain distinct. Gentle view hides numerical totals while keeping authorised qualitative sources and neutral outcomes. The timeline layer starts hidden, retains its date/filter context and opens the exact guided record.

Source edits hide stale interpretations; exclusion/trash and transitive origins outside the viewed dates affect derived evidence. Permanent source deletion or explicit generated-data removal scrubs affected generated material in current and historical paths while preserving separately authored values, answers and notes. Refreshes cannot restore excluded excerpts or steal pending notes/focus. Metadata-only retry bookkeeping stores opaque UUIDs rather than private request text.

## Persistence, deletion and recovery

Schema 7 follows the delivered schema-6 emotion barrier. Supported schemas 1–6 require the existing verified encrypted pre-upgrade backup before the live upgrade commits. Backup envelope version 1 and vocabulary version 2 stay unchanged. Guided active records, histories, trash, typed attempts, action origins and operation identities participate in validated recovery and whole-journal erasure. Guided-only, guided-trash-only and path-only journals trigger safety protection; opaque deleted-operation IDs alone are not authored content.

Changed retry targets/dates/templates/retained analysis conflict instead of acknowledging a different operation. Identical retries return the same acknowledged identities, including after later authored edits. Content-free creation IDs remain after path deletion/expiry so a late retry cannot recreate the path or new exercises; deleted guided IDs/actions have equivalent protections. Authored content/history use 30-day restorable trash, and permanent deletion clears their live-store text while independently owned records remain. Whole-data erasure clears bookkeeping too. Published encrypted backups have their separate managed retention and can contain earlier content.

The actual schema-5 and schema-6 readers refuse schema 7 before data writes. Database bytes and WAL content remain unchanged; SQLite read-only inspection can create empty WAL/shared-memory coordination files. A separate checkpointed copy is refused with all files byte-identical. Downgrade recovery preserves the newer journal aside and uses the compatible older build's verified pre-upgrade backup. A new-build restore retains schema 7 and does not fabricate later ACT answers or convert them into older records.

Reproduce the isolated reader checks with `python3 tools/verify-emotion-reader.py --profile act` (previous reader 6) or `--profile emotion` (previous reader 5). They build the actual frozen older core and current core offline with locked dependencies, use synthetic SQLite fixtures, and remove temporary journals/ciphertext afterward. See [the backup contract](backup-format.md).

## Software verification and remaining acceptance

Public core/native and interface tests cover the four registries, multilingual/sparse answers, legacy preservation, lost acknowledgements, unchanged/changed retries, deletion/purge, explicit actions, transitive privacy, protected migration and malformed recovery. The final compiled browser suite passes 218 cases, including 28 ACT journeys, after the creation/preview fixes; a six-case keyboard/visual rerun inspects actual light, dark, 720×560/150% and forced-colour viewports with no horizontal overflow. All 689 interface tests pass, as do 346 Rust cases (four live-only evaluations are deliberately ignored), TypeScript, formatting and strict workspace Clippy.

Native debug smoke uses an explicit fixture flag together with a temporary data folder and script. Both provider transports and all secret stores are in memory; release builds contain none of this fixture. Actual evaluation gates, prompt/output validation, consent, native acceptance, journal persistence and encryption remain in the exercised path. No real Keychain, network or paid request is used by this smoke fixture. Its malformed/missing launch guards fail closed.

The debug macOS bundle builds and passes ad-hoc signing/strict codesign verification; a release-mode compile check also passes with the debug fixture excluded. All fourteen isolated native launches pass: the ten earlier journal/CBT scenarios plus journal-led ACT acceptance, keyless restart, all four manual templates with encrypted recovery and final offline reopen. Those scenarios preserve six guided records, exact histories, two distinct reflection attempts and one independently linked plan; a wrong passphrase leaves the acknowledged journal intact. Native testing first exposed a fixture-only Bearer-header mismatch, reproduced by a regression through the actual public connection/request builders and corrected before the passing smoke. The earlier browser-only opaque-ID fix has six red-before/green-after public regressions and is included in the final 689 interface cases and 218 compiled journeys. Original physical keyboard, VoiceOver, Keychain/file dialogs, exFAT, OS-offline and other native milestone acceptance stay open. ACT software delivery does not close those tasks or claim treatment effectiveness. The later P2 library references this one canonical values/action template; its remaining content review stays under O-012.


Final PR review added seven public interface regressions for creation acknowledgements and pending action previews. A manual reflection retries its original draft identity until acknowledged; a later independently confirmed reflection receives a new identity. Reopening an action preview preserves edited text and its operation. Confirmation protects that text while reflection saves are pending, and an unchanged retry keeps its original source revision even if reflection answers are edited after a lost response. All seven regressions reproduce the earlier failure; the full interface run then passes 689 cases and the rebuilt signed bundle passes all fourteen native launches again.
