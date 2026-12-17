# Extended offline CBT library

The independent P2 library follows D-043's review of [the exact contents](../openspec/changes/archive/2026-12-17-expand-cbt-exercise-library/templates.md). It adds voluntary reflection tools, not a diagnosis, clinical-effectiveness claim or required daily programme. It does not close the original journal/CBT physical native acceptance.

## Use the library

Open **CBT & ACT Exercises → Exercise library**, choose **Preview**, read the questions and select a date. Previewing saves nothing and contacts no provider. All answers are optional; Skip, Pause and Return to Journal remain available. Completing a reflection records only that reflection's state, without reporting an action, improvement, value achievement or small win.

| Catalogue choice | Existing authority and result |
| --- | --- |
| Behavioural experiment | The existing activation action plan: chosen step, prediction, optional scheduling/review, later observation, outcome and learning. No parallel experiment record. |
| Coping estimate | `cbt.coping-estimate.v1`: five optional questions about a concern, observations/uncertainty, support, a manageable response and what to remember. |
| Positive evidence journal | `cbt.positive-evidence.v1`: four optional questions about a general judgement, a specific observation, its limits/meaning and a fair description. No positivity quota or second daily journal. |
| Values-to-action reflection | The exact canonical `act.values-action.v1`, still titled **What matters, one small step**, with its already approved ACT framing and questions. |

The two new records appear under **Saved CBT reflections**; canonical values/action stays under **ACT reflections**. Reading excerpts and dated path attempts identify the actual therapy/template. A link from Weekly Review returns to the original saved answers and then the correct collection.

You can choose either CBT reflection when starting a manual practice path or adding a later dated attempt. Each attempt is independent and can use a different exercise. Any finite action is explicitly reviewed and confirmed before becoming an ordinary plan. Its outcomes and optional review remain separate from reflection completion. The original seven-answer thought record, activation/problem-solving plans and four ACT contents remain available.

Manual selection adds choices without expanding the seven-choice vocabulary evaluated for AI journal suggestions. Native and synthetic model-output validators refuse these new kinds as generated suggestions. The existing limit of two optional suggestions and the person's final choice stay in effect. No paid model request is needed for this library.

## Ownership and recovery

Guided records own answers, immutable template/date/source identity, acknowledged revisions/history, status and insight permission. Existing practice links own dated attempts; existing action plans own predictions/outcomes. No new CRUD IPC or generic form engine is introduced. CBT guided records are explicitly distinguished from ACT; having a template does not determine the therapy approach.

Source permissions, freshness and deletion reuse the existing transitive projection and generated-material scrubbing boundaries. Independent authored answers remain accessible when derived evidence is unavailable. Guided Trash retains the existing thirty-day rule. A permanent deletion does not silently delete an independently owned action plan. Future unknown versions are refused; supported version-1 definitions are checked against frozen reviewed fixtures, and later wording requires a new reviewed version rather than changing old meanings.

Schema 14 is the minimum-reader barrier. Supported live schemas 1–13 need a verified encrypted pre-upgrade backup before mutation. The only SQL shape change expands the bounded practice-operation exercise CHECK; all payloads and operation identities are preserved. Ordinary restoration upgrades older supported images through the same steps; it does not downgrade the live journal. Keep the newer journal aside and use the compatible previous build with its pre-upgrade backup for old-reader recovery. The age envelope and backup version remain 1, and emotion vocabulary remains 2. See [ADR 0016](adr/0016-reuse-guided-records-for-the-reviewed-cbt-library.md).

## Verification

Public SQLite, typed preview, App and compiled browser checks pass. The full Rust workspace passes 656 cases with six live-only evaluations ignored; final focused guided (14 cases, including the additional source-permission case) and shared-vocabulary (one case) suites also pass. Strict workspace Clippy, formatting and TypeScript pass. The signed debug macOS bundle builds successfully. Twenty-one existing native scenarios pass; the two new isolated native scenarios pass both forms, dated attempts, plan retry, encrypted safety recovery and restart. The first native-script run checked Pause before its asynchronous acknowledgement and included an unsupported manual-request field; the corrected script waits for acknowledgement and uses the existing bounded IPC shape without weakening production validation. A separate backup folder is configured for this synthetic journal.

Five App catalogue cases, eighteen typed guided-preview cases and five reading/template cases cover the new and shared boundaries. Six new compiled Chromium/WebKit cases pass, including Gentle view, keyboard focus, canonical ACT reuse and accessibility. The managed push guard checks the complete interface/browser suites on the clean published commit. CI also runs the shared `practice-models` tests with journal-core, so the manual-versus-model vocabulary boundary stays enforced.

The genuine schema-13 layout is frozen from main e0d7a46 and populated with synthetic legacy entries, authored histories, Trash, practice operations and an existing ACT values record. The protected-upgrade test verifies exact logical rows, schema-13 encrypted backup and current-build restoration. `python3 tools/verify-emotion-reader.py --profile cbt-library` builds the real previous reader from that main commit and the current reader in separate temporary workspaces. It passes refusal without changing database bytes/WAL content, byte-identical refusal of a checkpointed copy, old-compatible recovery preserving every table, and current-build recovery retaining schema 14 without fabricated answers. Read-only SQLite inspection can create empty WAL/shared-memory coordination files.

The first new public-Journal test fails on the previous implementation because the reviewed CBT IDs are unsupported. The first App journey fails because the library does not exist. The delivered tests exercise original-language partial answers, all optional questions, restart, original versions, unknown-template refusal, canonical ACT reuse, one experiment plan, correctly labelled reading/return, typed dates, AI vocabulary/limits and the unchanged legacy worksheet. The shared browser fixture fails any attempted remote request; the library journeys run with the browser offline and cover keyboard focus, Gentle view and accessibility. Separate native scripts exercise actual IPC/SQLite, both CBT forms, dated attempts, explicit plan retry, Trash, registered encryption/safety backup and restart in a temporary development folder.

Original physical keyboard, VoiceOver, Keychain-prompt and hardware-offline acceptance remain open under their owning changes. These checks use only fictional journals and public synthetic passphrases; no personal journal or paid API request is used.

The first clean-commit browser run lost its compiled preview during a concurrent dependency reinstall: traces show HTTP 404 responses and missing preview files while the server remained alive. Compiled E2E output now uses an OS temporary directory keyed by checkout and port, outside `node_modules`, with explicit clearing limited to that generated build directory. No assertion, timeout or retry limit is relaxed.
