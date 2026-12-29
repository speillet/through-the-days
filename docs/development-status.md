# Development status

## OpenRouter writing corrections on December 29, 2026

Phase 3a task 4.2 adds a separate OpenRouter connection for the three mechanical correction fields. The preview names the model provider that OpenRouter can forward the text to. Only matching first-party routes with current passing evidence are eligible. The user can manage a key while the route list is empty. The direct Claude and OpenAI connections retain their independent choices.

The native desktop suite passed 226 automated tests, including 109 AI tests, with eight billed evaluations skipped. Both preservation tests passed again after adding concurrent OpenRouter requests. Formatting, strict workspace Clippy, TypeScript, 168 focused interface tests and 16 WebKit and Chromium cases passed. The rebuilt, locally signed debug bundle passed 24 isolated scenarios, including OpenAI and OpenRouter corrections for all three fields, with synthetic replies.

No production correction run was recorded. Live tasks 3.4, 4.3 and 4.4 and the original physical Mac checks remain open. See the [provider checklist](../openspec/changes/add-ai-providers-and-corrections/tasks.md) and [acceptance coverage](acceptance-coverage.md#openrouter-correction-provider-december-29-2026).

## OpenAI writing corrections on December 26, 2026

Phase 3a task 4.1 adds Settings, native commands and provider choice for the three existing correction fields. The OpenAI correction selection survives restart independently of worksheet suggestions. Each request uses the displayed text, provider and model. Cancellation, key removal or model changes discard pending results. Refusals leave the text alone. The shared correction cases now have a separate OpenAI runner and configuration record.

All 102 automated native AI cases passed with seven billed evaluations skipped. Synthetic interface and browser checks cover provider choice, exact previews, late responses and review. Both production correction run lists are empty. No model was activated and no personal material was sent. Live corrections (3.4 and 4.3), OpenRouter (4.2) and the original physical Mac checks remain open. See the [provider checklist](../openspec/changes/add-ai-providers-and-corrections/tasks.md).

## Native OpenAI correction foundation on December 19, 2026

This working continuation starts from merged main `07e1cb8` (PR #204) on `feat/openai-writing-corrections`. At the user's request it is being published as a draft PR. Only the native foundation of phase 3a task 4.1 is implemented: a separate correction-model admission list and a Responses envelope that reuses corrections-1's exact instructions, source formatting, strict schema and mechanical/Unicode validator. OpenAI retains its existing Keychain, request coordinator, generation and metadata-only records. Claude's payload and current delivered interfaces are unchanged.

A failing public Ai regression demonstrates that CBT-only evidence could reach the correction transport; the independent admission check rejects it before content transmission. A second failing regression demonstrates the previous Claude envelope cannot parse the OpenAI response; the adapter makes exact multilingual scope, UTF-16 offsets and metadata-only completion pass. A third public test covers refusal, incomplete output, unwanted tool output, extra interpretation, rate limiting and key rejection without retries/fallback. Standards and spec reviews find no actionable issues. The full locked Rust workspace passes 665 tests with six independent live-only evaluations ignored. Formatting, strict workspace Clippy, TypeScript, 43 existing focused interface/contract cases, strict active/main OpenSpec validation (40 items) and archived-task validation (9 items) pass. No assertion, deadline or retry is relaxed. The unused provisional status getter found by strict Clippy was removed before publication.

Task 4.1 remains unchecked and the broader change stays active at 9/13. Renderer/IPC integration, correction model selection, independent evaluation assets and the live runner remain unfinished. The production OpenAI correction-model list is empty; no model is activated, no paid request is made and no personal records are used. Existing main specs already require independent surface evaluations; they gain no new delivered interface claim from this native foundation. Proposed complete behavior stays in the active delta/design, and original manual Mac acceptance stays open.

## Thought-record answer corrections on December 18, 2026

This continuation starts from merged main `fbc924b` (PR #203) and resumes phase 3a task 3.3. Each of D-013's seven **Your answer** fields now reuses the requested mechanical correction flow with fresh exact consent. The draft remains the only worksheet save authority; other answers, intensities, optional next steps, retained prompts and source journal are outside the request. Guided CBT/ACT reflections remain distinct. The extracted plain-text target/keyboard history also serves Weekly Review without a dependency from Practice to Reading.

Fifteen App cases pass, including all seven stages, completed-record provenance, failed stage saves, late replies and both explicit conflict choices. A failing same-visible-text conflict regression proves that an explicit loaded replacement must reset local undo independently of ordinary save revisions. All 95 synthetic native AI cases pass; the full locked Rust workspace passes 662 cases with six independent live-only evaluations ignored. TypeScript, strict Clippy and the 95-case focused interface set pass. Four new journeys pass in both compiled WebKit and Chromium, alongside the existing weekly-note cases. The managed clean-commit push guard passes 21 hook cases, all 854 interface cases and 316 compiled browser cases without retries. The rebuilt debug bundle signs/verifies and all 23 isolated native scenarios pass, including answer undo/redo and the unevaluated-model gate before and after restart. Separate standards and spec reviews report no actionable findings. No assertions, deadlines or retries were relaxed. Task 3.3 is complete (9/13 tasks); only verified writing-corrections behavior is synchronised into main specs, and the broader change stays active.

No prompt, exercise content, model evaluation or schema changes. The correction gate remains closed until its independent live evaluation passes; no paid request or personal records are used. See [field scope and evidence](worksheet-answer-corrections.md). The broader provider/corrections change stays active; original physical Mac acceptance and phases 5–6 remain open.

## Weekly-note corrections on December 18, 2026

This continuation starts from merged main `b836583` (PR #202) and resumes phase 3a task 3.2. Weekly Review now reuses the correction consent/review through a narrow text-target interface, with a separate plain-notes adapter and the existing ordered notes saves, optimistic revisions and conflict choices. One accepted batch is one local undo step; another week or loaded external version cannot reuse that history. A notes conflict or week/view change disposes correction work and ignores late replies. D-044 resolves O-005: corrections remain purely mechanical, with the existing France human-support disclosure available locally on request, including without a provider.

Eight new App cases and the existing rich-editor/notes/reading/privacy/architecture cases pass; the 63-case focused run includes the original midnight-focus regression. The first notes test fails before integration, and the native test fails before correcting the previous fixed `todayWriting` metadata label. All 94 synthetic native AI cases then pass with six independent live-only evaluations ignored. TypeScript, strict workspace Clippy and six new compiled WebKit/Chromium cases pass, including accessibility, multiline language fidelity, saved notes, unchanged journal sources and batch undo/redo. The full locked Rust workspace passes 661 cases with six live-only evaluations ignored. The debug bundle builds/signs/verifies and all 23 isolated native scenarios pass, including the additional notes undo/redo, requested local support, unevaluated-model gate and fresh history after restart. Managed clean-commit verification passes 21 hook cases, all 839 interface cases and 308 compiled browser cases without retries, after correcting explicit support tab stops and multilingual fixture labels. A native diagnostic isolated a reading probe that re-queried a textarea label after its default text changed; the same captured field is now checked without changing assertions or deadlines.

Task 3.2 is complete and the provider/corrections change now has 8/13 completed tasks. Only the verified writing-corrections requirements are synchronised into main specs; the broader llm-assistance proposal and five unfinished provider/correction tasks stay active. No model, prompt, schema or exercise content changes. The committed correction-model evaluation remains empty, so native correction actions stay gated; Ask My Journal still needs its separate live evaluation. No paid request or personal records are used. [Usage and evidence](weekly-note-corrections.md) records limits; [roadmap status](roadmap.md#status-on-december-18-2026) separates delivered software, manual acceptance and phases 5–6.

## Reflection domain models on December 18, 2026

This continuation starts from merged main `8b6c482` (PR #201) and continues the user-authorised DDD maintenance. Thought records and guided reflections now own their state, validation and acknowledged-update policies in separate storage-free Practice model modules. Their shared status and immutable reviewed catalogue are independent of either record and SQLite. Journal retains source checks, identity/deletion ledgers, transactional writes, histories, links and recovery. The legacy seven-answer worksheet and versioned keyed guided answers remain distinct. [Domain ownership](domain-boundaries.md#thought-records-and-guided-reflections) records the dependency boundaries.

All 39 existing public worksheet/path/guided/compatibility cases pass before extraction. A new public characterization also passes on the original implementation, covering admission error precedence, failed-source rollback, exact lost replies and permanent-deletion identity reservation; the extracted implementation passes all 40 cases. The new ownership guard fails before extraction and the fourteen-case architecture suite passes afterwards. The eight moved public declarations retain exact field order and serde attributes. The full locked Rust workspace passes 660 cases with six live-only evaluations ignored. After the final Clippy condition simplification, all 40 focused public cases pass again; strict workspace Clippy and formatting pass. The managed clean-commit push guard passes TypeScript, 21 hook cases, 831 interface cases and 302 compiled WebKit/Chromium cases. The final debug macOS bundle builds and its ad-hoc signature verifies; all 23 isolated native scenarios pass against that rebuilt bundle, including real IPC/SQLite, histories, source permission, Trash, registered encryption/safety recovery and restart. No assertions, deadlines or retries were relaxed.

This is a technical change with `skip_specs: true`: product behavior, schema 14, reviewed content, prompts, command names and TypeScript contracts remain unchanged. The independent [technical change](../openspec/changes/archive/2026-12-18-decouple-reflection-domain-models/tasks.md) completes 6/6 tasks and is archived on December 18. Strict active/main and archived OpenSpec validation pass. Original physical native acceptance and the independent Ask My Journal live evaluation remain with their owning changes. No personal journal or paid model request is used.

## Practice domain models on December 18, 2026

This continuation starts from merged main `5a5ed67` (PR #200). The user authorises continued implementation or a DDD refactor. The independent Ask My Journal live evaluation and import/portability decisions remain with their existing changes; this slice removes a concrete Practice coupling instead of changing product scope.

Action-plan and practice-path fields, validation and acknowledged-update policies now live in `domains/practice/model/`. Their civil-time policy is independent of either aggregate: paths no longer ask the action-plan aggregate to interpret a review time. Journal keeps source lookup, revision admission, transactions, histories, links, retry identities and recovery. Public exports and all nine record/enum declarations retain exact serde attributes/field order. Source layout guidance and two architecture guards protect the separation. The orchestration files shrink from 571→326 and 958→777 lines; [domain ownership](domain-boundaries.md#practice-aggregate-models) records the real dependency change rather than treating line count as the goal.

All 38 existing public Practice characterization cases pass before and after extraction. A new public Journal regression preserves conflict/source-error precedence over invalid schedule input and verifies rejected writes leave records/history unchanged. The full Rust workspace passes 659 cases with six live-only evaluations ignored; strict workspace Clippy, formatting and TypeScript pass. The clean-commit push guard passes 21 hook cases, 830 interface cases and 302 compiled WebKit/Chromium cases. The signed debug macOS bundle builds. All 23 isolated native scenarios pass against that build, including real IPC/SQLite, typed attempts, explicit plan outcomes, source permissions, Trash, registered encryption/safety recovery and restart. The independent [technical change](../openspec/changes/archive/2026-12-18-decouple-practice-domain-models/tasks.md) completes 6/6 tasks and is archived on December 18.

This is source-only maintenance with `skip_specs: true`: product behavior, schema 14, backup envelope, reviewed content, prompts, command names and TypeScript contracts remain unchanged. No main product specification needs rewriting for the internal layout. Physical native acceptance and model-activation gates remain open under their owning changes. No personal journal or paid model request is used.

## Extended offline CBT library on December 17, 2026

This continuation starts from merged main `e0d7a46` (PR #199). D-043 confirms the remaining O-012 contents: **Coping estimate**, **Positive evidence journal** and the existing behavioural-experiment presentation. **CBT & ACT Exercises → Exercise library** previews every optional question without creating a record or contacting a model. The two new versioned CBT records reuse the guided authority, histories, Trash, flexible dated attempts and explicit plan ownership. Values-to-action opens the unchanged canonical `act.values-action.v1`; the original seven-answer worksheet and manual plans remain available. Reading excerpts and source return identify the actual CBT template.

Schema 14 is the protected minimum-reader barrier. The frozen schema-13 fixture proves exact row preservation, verified encrypted pre-upgrade backup and restoration through the same upgrade. The actual previous reader refuses the new live journal without changing database bytes/WAL content and restores its compatible old backup separately. No new CRUD IPC, duplicate plan store, automatic outcome or journal-completion change is introduced. New manual choices do not expand the evaluated AI suggestion vocabulary; CI now includes its shared `practice-models` test.

The full Rust workspace passes 656 cases with six live-only evaluations ignored; final focused guided (14 cases) and shared-vocabulary (one case) suites include the two additional boundaries. Strict workspace Clippy, formatting and TypeScript pass. Five App library, eighteen guided-preview, five reading and six new compiled browser cases pass. The signed debug macOS bundle builds; twenty-one existing and two new isolated native scenarios pass across the full and corrected focused runs. The clean-commit push guard checks the complete interface/browser suites before publication. [Library use and evidence](cbt-exercise-library.md) records limits and the smoke-script corrections.

The independent library change completes 5/5 tasks, synchronizes its verified main spec and is archived on December 17. Original physical native acceptance remains with its owning changes. Ask My Journal still awaits its independent live model evaluation; no paid API request or personal journal is used in this continuation.

## Reviewed-topic retrieval on December 15, 2026

The continuation starts from merged main `8fc1a48` (PR #169). D-042 adds
**Looking Back → Find by reviewed topic**: select saved topic/date/slot and
retrieve only associations explicitly accepted in current saved analyses.
Unreviewed/rejected interpretations contribute no result. One original span
appears once while supporting run/method/review versions remain separate. This
works offline with no provider connection, new model request or embedding store.

Six public temporary-SQLite cases and adapter/App/privacy journeys verify
nonliteral multilingual evidence, selected-analysis coverage, current permissions,
independent run deletion, late responses and Book return. The full Rust workspace
passes 654 cases with six live-only evaluations ignored; strict workspace Clippy,
formatting and TypeScript pass. Fourteen new compiled Chromium/WebKit cases and
the existing four semantic cases pass, including Gentle view and smaller-window
light/dark accessibility. The debug app builds and its signature verifies. The
existing twenty native scenarios pass; the additional native recall scenario
passes actual IPC/SQLite and interface checks with the provider disconnected
before recall. Its initial synthetic-marker mismatch was corrected in the smoke
script without changing the guarded simulator or production rules. The managed
push guard verifies the full UI/browser suites on the clean published commit.

Schema 13 is unchanged. No query/result, source copy, keyword run, journal edit,
goal event or review choice is created by recall. Source/review changes invalidate
temporary results. Main personal-memory specs add local reviewed-topic retrieval;
personal-patterns reconciles consumption of existing versioned semantic runs.
Source-backed-insights now completes 9/10 tasks and stays active: Ask My Journal's
independent live evaluation remains task 2.2. Embeddings and semantic score
comparisons remain separate extensions; original manual Mac acceptance stays open.
See [methods and evidence](reviewed-topic-retrieval.md) and ADR 0015.

The earlier summary incorrectly described the semantic-topic evaluation as
pending. Its eight synthetic live cases already passed on December 12, 2026,
for the exact recorded configuration. That evaluation enables semantic topics
with a connected provider; it does not approve Ask My Journal. No paid request
or personal journal was used in this continuation.

## Local Personal Patterns on December 14, 2026

This continuation starts from merged main `9ec7938` (PR #168). Personal Patterns
now compares two non-overlapping date periods or reported activity groups,
keeping Morning and Evening separate. D-041 requires fourteen distinct recorded
dates for each measurement in both groups before showing a descriptive
difference. Missing values remain missing. Optional keywords, explicitly chosen
goal snapshots and current plan outcomes reuse their owners' calculations and
permissions. Comparisons are temporary and read-only; schema 13 is unchanged.

Nine public SQLite cases and adapter/App journeys cover sparse observations,
unequal word volume, missing outcomes, actual goal windows, exclusions, hidden
metrics, Gentle view and obsolete responses. The complete Rust workspace passes
648 cases with six live-only evaluations ignored; strict workspace Clippy and
formatting pass. Fourteen new compiled Chromium/WebKit cases pass, including
light/dark smaller-window accessibility. The debug app builds, its ad-hoc
signature verifies and all twenty isolated native launches pass. Native
comparison coverage includes inert instructions, unchanged originals/no saved
keyword run and source revocation without a provider. The managed push guard
checks the complete interface/browser suites on the clean published commit.

The first hosted run exposed an existing CBT reminder test that spent its
one-second query budget on whole-App startup. Its initial and reopened renders
now await immediate startup reads/React commits with async `act`, matching the
existing reminder reliability test. Assertions still verify one offer, Skip
without an outcome and no second offer after reopening; no timeout, retry or
production behavior changes. The focused reminder suites pass, and the managed
guard verifies the corrected clean commit before publishing.

The `add-source-backed-insights` change now completes 8/10 tasks. Main specs
reconcile only deterministic patterns and current-method/display privacy;
semantic retrieval and versioned semantic rescanning remain task 3.2. The
independent eight-case real-model question evaluation remains task 2.2, so remote
Ask My Journal sending is still disabled. No paid request or personal journal
was used. See [Personal Patterns](personal-patterns.md) and ADR 0014.

### Current application inventory

| Area | Actual state | Remaining acceptance or scope |
|---|---|---|
| Offline journal and protection | Writing, check-ins, 72 emotions, Trash, encrypted backup/recovery implemented | Original manual Mac, VoiceOver, external-drive and sleep/midnight acceptance |
| Reading and reviews | Calendar, Book, Trends, Weekly Review, timeline implemented | Original manual native acceptance |
| CBT and ACT | Manual exercises, journal-led consent/analysis, dated flexible attempts and plan outcomes implemented | Manual acceptance; expanded CBT library remains a separate proposal |
| Local exploration | Tags, exact/approved-family keywords, goals, Looking Back, Personal Patterns and accepted-topic recall implemented | Embeddings and semantic score comparisons remain separate extensions |
| AI exploration | Evaluated CBT/ACT configurations and the independently evaluated semantic-topic configuration available; bounded question software implemented | Ask My Journal's independent live evaluation remains pending and its sending gate stays closed. Semantic topics passed eight synthetic live cases on December 12; native/manual acceptance remains open. |
| Terminal | `diary` development preview implemented and automatically tested | Terminal.app/iTerm2 manual evidence, including separate open PR #159 |
| Imports and distribution | Specifications prepared | ChatGPT import/analytics, approved exports and public distribution not delivered |

The sections below are dated historical snapshots, not the current inventory.

## Gated Ask My Journal on December 14, 2026

The continuation starts from merged main 9e3f95c (PR #167). It adds explicit
journal-only passage selection, a separate question, exact per-request consent,
bounded source-backed interpretations, individual rejection/hiding and optional
source-free saved answers. Original journal, exercise, goal and review records
remain independent. Changed permitted scopes invalidate old interpretations and
quotes. Gentle view keeps chosen titles and source reading while hiding counts.

Schema 13 adds independent answer and content-free retry/deletion identities.
Seven public core question cases verify multilingual evidence, unsupported
output, review-summary exclusion, retention/feedback/restart, scope invalidation,
encrypted recovery, malformed replacement refusal and frozen-schema-12 protected
upgrade. Native state verifies ledger-only safety recovery. The full locked Rust
workspace passes 639 cases, with six live-only evaluations ignored. Strict
workspace Clippy, formatting and TypeScript pass. Four focused native question
cases pass after final lint edits. The debug app builds and its ad-hoc signature
verifies. All nineteen isolated native launches pass, including actual question
consent, single-use sending, explicit save, feedback, retry/deletion, SQLite
restart, source navigation and permission revocation.

App and synthetic adapter tests verify consent, selection, temporary versus
retained answers, individual feedback, stale late replies and focused human
support. Fourteen new compiled Chromium/WebKit cases cover offline fallback,
retention/reload, source return, exclusions, Gentle view and smaller-window
light/dark accessibility. The managed push guard performs the complete final
interface/browser verification on the published clean commit.

The independent eight-case real-model evaluation remains pending: neither the
process environment nor the development Keychain exposes a credential. The
committed result file approves no run, so remote questions remain disabled even
with a connected provider. No paid request or personal journal is used. Local
search and saved-source reading remain available. Task 2.2 stays unchecked;
source-backed-insights completes 6/10 tasks and stays active. Main specs reconcile
four journal-questions requirements describing conditional gated behavior;
individual feedback moves to that owner rather than local memory retrieval.
Personal Patterns and original manual native acceptance remain open. Strict
OpenSpec passes 39 items and all six archived changes. See
[Ask My Journal](ask-my-journal.md) and ADR 0013.


## Local Looking Back on December 13, 2026

The continuation starts from merged main 1ff8421 (PR #166). D-040 selects local
Looking Back before questions and comparisons. The feature adds journal-only
literal retrieval with exact original-language quotations, coverage, dated source
navigation and explicit source-linked pins with person-chosen titles. Cards can
be renamed, hidden, shown or removed without changing the source. Changed,
excluded or deleted sources publish no old quotations. Gentle view hides optional
coverage counts while keeping chosen memories and source reading.

The shared reading search remains the only local retrieval implementation.
MemoryPort, native commands and the browser preview remain thin boundaries;
source validation and persistence belong to journal-core. Schema 12 introduces
independent cards and retry/deletion identities. Frozen schema-11 migration,
canonical encrypted recovery, corrupted metadata isolation and card/identity-only
native safety protection pass synthetic verification.

The locked Rust workspace passes 625 cases, with five live-only evaluations
ignored. Two additional field/byte-budget cases pass in the final 12-case memory
suite, for 627 distinct verified Rust cases. Strict workspace Clippy and formatting
pass. Ten new compiled Chromium/WebKit cases cover explicit retention/reload,
title/visibility/removal, excluded-source fallback and light/dark accessibility.
The debug bundle builds; its local ad-hoc signature verifies. All seventeen
isolated native smoke launches pass, including actual memory IPC, restart,
source navigation and revocation without a provider. The managed push guard
performs the final full interface verification on the published commit.

Four verified personal-memory requirements are reconciled into main specs;
add-source-backed-insights completes 3/10 tasks and stays active. Questions,
generated-interpretation feedback and Personal Patterns remain unchecked.
Strict OpenSpec passes 38 items and all six archived changes. Original manual
VoiceOver, physical keys, native dialogs/Keychain, OS-disabled networking, exFAT
and sleep-across-midnight acceptance stays open. No personal journal or paid API
request is used. See [Looking Back](looking-back.md) and ADR 0012.

## Gated semantic-topic continuation on December 12, 2026

The continuation starts from merged main `f41621b` (Gentle correction PR #165).
The branch `feat/semantic-topic-exploration` adds bounded source selection for a
saved keyword, exact preview and per-request consent, native OpenAI protocol,
original passage-ID validation, separate relation/confidence/review labels and
optional source-free retained runs. A small renderer session owns invalidation
and cancellation separately from presentation. Semantic associations never become
literal matches or reported goal events.

Schema 11 introduces semantic metadata and content-free retry/deletion identities.
Frozen schema-10 migration, encrypted canonical recovery, corrupt-metadata writing
isolation and native ledger-only safety protection have synthetic test coverage.
The new component journeys and compiled Chromium/WebKit review/Gentle/source
invalidation cases pass. Rust verification covers 614 cases (five live-only cases
ignored), with strict workspace Clippy. The debug bundle builds and verifies its
ad-hoc signature; all 15 isolated native smoke launches pass, including semantic
consent, explicit retention/review, source revocation and deletion through actual
IPC and SQLite with the guarded synthetic transport. The managed push
guard runs full UI verification on the exact published commit. Main semantic
requirements describe these conditional software contracts; model approval is
recorded separately in the versioned evaluation.

A failed or concurrent semantic send consumes its preview authorization. Native
and component regressions verify no duplicate provider request and a fresh exact
preview/consent before retrying. All 204 native cases pass after this fix.

Eight authorised synthetic real-model cases pass on December 12, 2026, using
4,360 input and 641 output tokens. The versioned evaluation enables only
`gpt-5.4-mini-2026-03-17` / `semantic-topics-1` / `semantic-topics-schema-1`.
Low reasoning and the 2,048-output-token limit remain part of the approval;
ordinary CI ignores the live driver. CBT/ACT approval cannot enable this surface.
Task 1.2 is complete; task 3.1 remains open for manual native/assistive-technology
acceptance. The change stays active; imported conversation sources remain a later milestone.
See [semantic topics](semantic-topics.md) and ADR 0011.


## Verification and Gentle-view correction on December 11, 2026

The merged main baseline (`a106248`) passes all seven GitHub checks. A fresh
local verification passes 599 locked Rust workspace cases (four live-only
provider evaluations ignored), the shared UI route, TypeScript, 21 push-hook
cases, strict OpenSpec and six archived changes. All data is synthetic.

An additional real-browser pass reproduced an integration gap: Gentle view left
pinned goal counters visible despite stating that tracking was hidden. Current
and historical keyword metrics also ignored the shared setting. New public
interface regressions failed before the correction. The display overlay now
hides counters, goal event/reminder prompts, keyword statistics, date-strip counts
and total-match pagination, while retaining authored reasons, manual tags,
source passages/navigation and explicit configuration. Turning it off preserves
all goal revisions/events, pending reminders, keyword definitions/runs and
individual surface visibility. There is no schema, provider or clinical-content
change.

The correction passes its component regressions and both compiled Chromium/WebKit
journeys. The debug macOS bundle builds and verifies its ad-hoc signature; all
14 isolated native smoke launches pass, now including actual Gentle preference
persistence and counter/prompt suppression/restoration. Full final interface
verification runs on the published commit through the managed push guard.
The goal-counters and keyword-analysis main specs are reconciled for these tested
rules. add-personal-exploration completes 8/9 tasks; conditional phase-5 import
acceptance remains open. Original VoiceOver, physical keys, native dialogs/real
Keychain, OS-disabled networking, exFAT and sleep-across-midnight acceptance stays
unchecked. No personal journal, personal credential or paid API request is used.


## Independent local goals on December 11, 2026

The local phase-4 continuation adds Goals & Counters with independent Avoid,
Reduce and Build modes, explicit dated events, confirmed lapses, retained periods,
correction/undo audit and optional in-app reminders. D-038 defaults elapsed time
to completed 24-hour intervals; local calendar days remain distinct. Today,
selected Calendar dates and Book View use compact permitted summaries. Export
permission gates a data projection; export tools remain a later milestone.

Schema 10 adds per-goal optimistic revisions and content-free creation/deletion
identities. Canonical encrypted recovery validates histories; a goal-only journal
receives native safety protection. Journal writing and content analysis do not
read or mutate goal history. See [independent goals](independent-goals.md) and
ADR 0010 for usage, retry, time-zone and privacy boundaries.

Tags are merged in PR #162 and local keywords in PR #163, each after seven green
GitHub checks. The local change now completes seven of eight tasks. Conditional
conversation-import keyword acceptance and countdown non-mutation remain in 5.1;
the change stays active and semantic AI stays separate (D-039). Original physical
Mac acceptance is unchanged.

Verification uses synthetic records: the locked Rust workspace passes 596 tests
with four live-only cases ignored; all eight current goal core cases, schema
refusal checks and the additional native goal-only safety case pass. Strict
workspace Clippy passes. The shared UI route passes, alongside focused current
preview/component cases and compiled Chromium/WebKit goal journeys. The debug
macOS bundle builds, verifies its ad-hoc signature and passes all fourteen
isolated native smoke launches, including goal/urge creation and recovery after
restart. No real journal, personal Keychain item or paid model call is used.


The first PR #164 Linux core run caught an accidentally changed crash-test
expectation: signal 9 had been treated as a schema literal. The assertion now
uses `libc::SIGKILL`, making its purpose explicit and keeping future reader-version
changes separate. Public persistence/core tests are rerun before the corrective
push; this is a test-only correction with no product or main-spec delta.

## Local keyword exploration on December 11, 2026

The next local phase-4 slice implements exact words/phrases, explicitly approved word families, separate denominators and actual 7/30/90-day/calendar/custom coverage. Book View selection becomes an explicit input; current passages open their exact sources. Optional local rules propose tags without applying them; explicit approval rechecks source/definition evidence and retains a readable origin.

Schema 9 adds a separate optimistic keyword aggregate. Run histories retain versions and content-free source identity metadata, without source passages. Published historical counts are missing for hidden keywords or changed/revoked sources. Journal writing does not read or update this aggregate. ADR 0009 and [the local keyword contract](local-keyword-exploration.md) record normalization, multilingual counted units, UTF-16 offsets, backup/recovery and the future personal-pattern calculation contract.

The local slices now complete five tasks in add-personal-exploration. Independent goals remain next (D-038). Imported-source selection stays explicitly unchecked until phase 5; semantic AI stays in add-semantic-topic-exploration (D-039). Neither unsupported corpus selection nor the original native/manual acceptance is claimed as delivered.

Verification uses synthetic fixtures and fake host/provider transports. The locked Rust workspace passes 590 tests with four live-only evaluations ignored; six keyword core cases and six compiled Chromium/WebKit cases cover counting, origins, source privacy and recovery. The debug macOS bundle builds and verifies its ad-hoc signature; all 14 isolated native smoke launches pass, including saved-family creation and exact rescan after restart. Strict OpenSpec validates 35 items and all six archived changes. Final integrated interface evidence is recorded in the PR. No personal journal or paid model call is used.

## Manual tags: phase 4, first slice, on December 10, 2026

Task 1.1 of [add-personal-exploration](../openspec/changes/add-personal-exploration/tasks.md) adds manual entry/date tags, optional types, aliases, favourites, autocomplete, rename/merge and combined reading filters. Today and Book View expose a compact Tags disclosure; Calendar/My Journal/Trends/Path filters reopen the associated journal sources. See [manual tags](manual-tags.md) for usage, verification and authority boundaries.

Exploration owns the tag library behind its own renderer port. Reading uses a read port; journal entry revisions, provider consent and practice records retain their existing authorities. Schema 8 adds the library only after the existing verified encrypted pre-upgrade backup. Canonical recovery validates tags and source links; deletion scrubs entry annotations and retains independent date annotations. Tag-only records participate in native safety backups.

Only the two verified manual-tag requirements are synchronized into the new main tags-and-search specification. The active phase-4 change is not archived: suggestion approval, keyword statistics/lexical families/semantic topics, counters and versioned rescans remain unchecked. D-038 resolves O-006 to completed 24-hour intervals; D-039 confirms local functions first and a separate semantic-AI milestone. Original native/manual acceptance and the terminal acceptance worktree remain separate and open.

Verification on PR #162 passes TypeScript, 768 interface cases, 220 Chromium/WebKit cases, 21 push-hook cases, the locked Rust workspace (582 cases, four live-only evaluations ignored), all six current tag cases and architecture, strict workspace Clippy, 34 OpenSpec items and six archived changes. The debug macOS bundle builds, its ad-hoc signature verifies, and all 14 isolated native smoke launches pass, including actual IPC tag creation and recovery after restart. Tests use synthetic data and fake host/provider transports; no personal journal, real Keychain item or paid model call is used. Commands and boundaries are listed in manual-tags.md.

## Refactor closure on December 10, 2026

The refactoring requested for reduced coupling is merged in [PR #156](https://github.com/speillet/through-the-days/pull/156), followed by its ownership documentation in [PR #160](https://github.com/speillet/through-the-days/pull/160). All seven GitHub checks pass on the merged application at `f606b10`.

The completed [domain-boundary change](../openspec/changes/archive/2026-12-10-establish-domain-boundaries/tasks.md) (19/19 tasks) and [workflow-hotspot change](../openspec/changes/archive/2026-12-10-reduce-domain-context/tasks.md) (24/24 tasks) are now archived. Their `skip_specs: true` metadata and planning/verification history are preserved. No main-spec synchronization is needed: this closure changes documentation and change locations only. Existing product milestones and terminal/manual native acceptance remain open.

Closure verification passes TypeScript in both renderer workspaces, all 11 architecture checks, 32 strict OpenSpec items and six archived changes. Application code and dependencies are unchanged from CI-green `f606b10`, so its integrated application evidence remains applicable.

## Domain-context hotspot refactor on December 5, 2026

The completed domain boundaries are now followed by workflow-local ownership inside the remaining context hotspots. Browser preview memory, Practice preview, startup recovery, The Path So Far and native AI application work are separated behind their existing public facades. `memory.ts` is 193 lines, the Practice preview index 9, StartupGate 34, PathView 232 and `ai/mod.rs` 207; no additional runtime package or authority was introduced. This work is merged as [PR #156](https://github.com/speillet/through-the-days/pull/156), squashed onto `main` as `c9f450c`.

Memory storage/validation/session, Practice sources/snapshot/attempts, startup/recovery/upgrade, Path range/data/layers/milestone and AI connection/coordination/corrections/CBT/journal-analysis modules preserve the existing public behavior and tests. Focused tests moved beside their workflows, while the architecture guard enforces composition budgets and narrow dependency directions.

Final merged-workspace verification passes the shared UI route with 762 interface cases, 218 WebKit/Chromium cases and 21 git-hook checks. The locked workspace includes the terminal journal and strict Clippy; its desktop suite passes 195 native cases with four authorised live-only tests ignored, while 161 terminal cases pass. The debug macOS bundle builds and all fourteen isolated synthetic native desktop smoke launches pass. Active OpenSpec validation reports 34 passing items, and archived validation reports four passing changes. All seven GitHub checks subsequently passed for PR #156 and for merged main `f606b10`, including the desktop, terminal, unit and compiled-browser jobs.

This internal continuation has no spec-level behavior change (`skip_specs: true`): main specifications, schema/backup versions, provider/model gates, prompts, wording and personal-data policy remain unchanged. Its completed maintenance change was archived on December 10, 2026 after verification of the merged implementation and all 24 completed tasks.

## Domain-boundary refactor on December 5, 2026

The internal architecture is now grouped around explicit Journal, Reading, Practice, Preservation, AI Assistance, Application Host and interface boundaries. `journal-core` keeps the one SQLite/transaction authority and public `Journal` facade, but its source and domain tests are organised by context. Renderer contracts moved to the independent `@through-the-days/contracts` workspace, and features consume narrow hooks instead of the composed `JournalApi`. `journal-host` is the shared, Tauri-free authority for application paths, development-folder rules, restore replacement, exclusive ownership and the backup Keychain item used by both the desktop and terminal programs.

Native IPC commands are split by domain under `src-tauri/src/commands/`, with Journal/Reading/Preservation services retaining the existing lock ownership and backup coordination. The pure `practice-models`, `backup-format` and `ai-protocol` Rust workspaces isolate bounded models and byte/transport contracts; SQLite staging, encryption I/O, provider JSON and Tauri remain in their adapters. Tauri and memory adapters, tests and native command/argument parity guards continue through compatible facades.

The first-boundary slice passes the shared UI route with 722 interface cases and 218 WebKit/Chromium cases, plus all 21 git-hook checks. The Rust workspace passes 360 tests with four authorised live-only tests ignored. Strict workspace Clippy, TypeScript in both workspaces, 32 active/specification items and four archived changes pass. The final debug macOS bundle builds and all fourteen isolated synthetic native smoke launches pass. It is delivered together with the hotspot continuation in PR #156; no model, prompt, schema, backup-format version, product wording or journal data changed.

This internal change has no spec-level behavior change (`skip_specs: true`), so main specs stay unchanged. Its completed maintenance change was archived on December 10, 2026 after verification of the merged implementation and all 19 completed tasks. Original milestone and physical native acceptance remain open.

## Renderer decoupling on December 4, 2026

[Renderer module structure](renderer-structure.md) separates framework-free journal contracts/error normalization from React composition. Native and memory adapters no longer import the context module. Journal analysis now owns request generations, consent, freshness and authored choices in a session with eight injected journal operations; a small React adapter owns subscription, browser events and creation guards. The screen retains rendering and DOM focus (386 lines after formatting, previously 714).

All 718 interface/architecture cases and 218 compiled WebKit/Chromium cases pass, preserving the existing public behavioral assertions. Three transitive import guards prevent the old dependency direction, and six session cases run in Node without browser globals. The debug bundle builds, strict ad-hoc signature verification passes and all fourteen isolated native smoke launches pass, including deterministic journal-led ACT and recovery. No Rust command, schema, model, prompt, clinical wording or runtime dependency changes; no paid provider request or personal journal/Keychain access.

This internal change has no spec-level behavior change (`skip_specs: true`), so main specs stay unchanged. Its completed maintenance change is archived; the original milestones and physical native acceptance remain open.

## Journal reliability issue fixes on December 4, 2026

All seven open issues (#145–#151) were reproduced and corrected in existing delivered flows. [Evidence and regression boundaries](journal-reliability.md) cover stable analysis focus/citations, preserved authored exercise choices, quiet background guards, remembered backup credentials on retry, complete privacy inventories, pre-write schema refusal and cancellation of abandoned corrections without post-erasure metadata recreation. No model, prompt, schema version or clinical-content change.

Verification passes TypeScript, 21 push-guard cases, 707 interface cases, 218 compiled WebKit/Chromium cases, 150 journal-core cases and 207 native cases; four live-only evaluations remain ignored. Formatting, strict workspace Clippy, debug macOS build and strict codesign verification pass. All 14 native smoke launches pass using isolated synthetic journals and in-memory ACT credentials/transports. Verified deltas are synchronized to six main capabilities and only the completed fix change is archived; original physical native acceptance remains open.

## Interface CI reliability on December 4, 2026

An audit of nineteen failed Application workflows from November 23–December 3 found fifteen failures under the old Interface (TypeScript) name: eight component-test failures and seven browser-test failures. Type-check passed in all fifteen. Existing fixes cover reminder/keyboard readiness, long fixture typing and oversized browser journeys. Five remaining Today focus-refresh tests now await their asynchronous effects without changing assertions, test deadlines, retries or application behavior. The full forty-case Today suite and ten independent executions of its historically failing midnight case pass.

Compiler, unit and browser results now have separate CI checks. The shared `npm run verify:ui` / `make check` route uses the existing CI limits and a fresh compiled browser preview. A managed pre-push guard, installed by `npm ci`, verifies the clean commit being sent for relevant changes while preserving existing custom hooks and worktrees. It refuses a locally altered committed validator. Synthetic JUnit/HTML/trace reports are retained for seven days; browser output no longer removes the unit report. [CI reliability](ci-reliability.md) records the audit, scope and commands.

Verification: all twenty-one isolated Git-hook contracts, 689 interface cases and 218 WebKit/Chromium cases pass through the shared route. TypeScript, shell syntax, workflow YAML parsing, thirty-one strict specification items and both archived changes pass. The JUnit report still contains all 689 passing cases after the browser suite, and its HTML report is available. These are tooling and test-synchronisation changes: no product capability, schema, model, main-spec sync or milestone archive changes. Original physical native acceptance remains open.

## Terminal acceptance, automated part, on December 5, 2026

Task 8.1 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) is prepared, not completed: its manual checks follow [the terminal acceptance protocol](terminal-acceptance.md) and have not been run yet, so the task stays unchecked.
- **Synthetic journal.** `make terminal-acceptance` creates a new temporary folder with a synthetic journal, its backup folder and plan (`REMEMBER=1` makes the plan remember the passphrase), and copies the development `diary` beside it and prints the command that runs it on that journal; the first run builds it and says so. The journal holds French with a quotation, a list and a joined emoji, Japanese, a long entry, writing the terminal shows read-only, check-in answers and this week's notes (`apps/terminal/examples/acceptance_journal.rs`).
- **Automated checks** of the real development binary on a pseudo-terminal (`apps/terminal/tests/acceptance.rs`), with temporary data folders:
  - a window shrunk below 80×24 shows only the request for a larger window, without journal text, and, enlarged again, the editor with the text being typed, which is then saved;
  - without `NO_COLOR` colour is drawn, and with it no colour parameter is sent at all, while the selected slot and the chosen score stay in reverse video;
  - accents, a joined emoji and Japanese text, as an input method commits it, are saved exactly as typed;
  - a paste of 1,500 lines arrives whole through bracketed paste and is saved as pasted;
  - `diary` refuses a folder another process holds, exits with status 1 and changes no file, and while it runs another process cannot claim the folder until it has quit.
- **Desktop side.** A desktop-shell test holds the data folder through the shared lock, as `diary` does, and checks that the desktop refuses with "This journal is already open in Through the Days or diary. Quit the other program, then try again.", changes nothing, and opens once the folder is released.
- **Pseudo-terminal run** of `diary` on the synthetic journal at 80×24: today's French entry with its quotation, list, scores, emotion and answers; yesterday's Evening with its difficulty and small win; the long entry; the read-only note on the writing from another editor; this week's coverage, measures and days; at quit, the passphrase fields, then Control-Q and "Today’s backup was not made. Through the Days makes it when it next opens."
- **Still manual** (task 8.1): both terminal apps, light and dark themes, French dead keys and the Japanese input method as typed, each Keychain dialog answer, SSH, Secure Keyboard Entry, refusal with the desktop app itself, closing a real window, scrollback, and VoiceOver.
- **Manual results so far**, as the person reported them, by the protocol's numbers (versions and keyboard layouts to be added):

  | Check | Terminal.app | iTerm2 |
  |---|---|---|
  | A1–A4 window size | As expected | Not run yet |
  | B1 light and dark themes | As expected | Not run yet |
  | B2 `NO_COLOR` | As expected | Not run yet |
  | C1–C6 dead keys, French quotation marks, Character Viewer emoji, Japanese input method, long paste, Option letters | As expected | Not run yet |
  | D1–D3 check-in, reading views and search, read-only writing | As expected | Not run yet |
  | E1–E5 Back up now with the development Keychain item: waiting text, Deny then the typed passphrase, Allow, Always Allow, an unanswered dialog left with Escape | As expected | Not run yet |
  | E6–E8 backup when quitting, over SSH, with Secure Keyboard Entry | As expected | Not run yet |
  | F1–F3 one program at a time with the development desktop app on the same folder, and C7 the typed text reopened in the desktop app | As expected | Not run yet |
  | G1 window closed mid-edit: the text saved; the backup folder still held one backup and the plan's last success was unchanged, and no `diary` process was left | As expected | Not run yet |
  | G2 scrollback after quitting holds no journal text | As expected | Not run yet |
  | H1 VoiceOver | Not run yet | Not run yet |
- **Reconciliation** (task 8.2, first part): README, the product reference, the roadmap, the technical design, acceptance coverage and the decision register now describe the terminal journal as implemented, with its manual acceptance pending, instead of planned. Syncing its requirements into the main specs and archiving the change wait for the manual acceptance, so task 8.2 stays unchecked.
- **Totals:**
  - the terminal crate passes 204 tests, and `cargo test --workspace` passes 562 tests with 4 ignored, the desktop-shell refusal test included;
  - strict Clippy and `cargo fmt` are clean; `npm run spec:validate` passes 32 items and `npm run openspec -- validate --archived --no-interactive` 2.

## Terminal backup on December 5, 2026

Task 7.1 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) is delivered. `diary` makes the daily backup when the person quits with `q` or Control-Q and it is due, and `b` backs up now (D-037):
- **Plan and folder.** The shared backup plan is read once the data folder is owned. Without a folder, or with a plan that cannot be read, `diary` says so in the desktop's words, makes no backup and never writes the plan; a missing plan stays missing.
- **Passphrase.** The passphrase used earlier in the session; the Keychain item (`.dev` in development builds), read on a worker only when the plan remembers it and a backup is about to be made, with "Waiting for macOS Keychain…" while macOS may ask; or two hidden fields, "Backup passphrase" and "Confirm passphrase", checked as the desktop checks them. The fields show one • per character. A typed passphrase is kept in zeroized memory for the session only and is never written to Keychain or a file (O-013).
- **Backup.** The snapshot is taken on the main thread and published on a worker while "Backing up your journal…" is shown. Success is recorded in the plan only after verification and registration, then diary quits or, for `b`, says "Backup saved." A failure shows its cause and "Earlier backups are not affected.", leaves the plan unchanged, and lets the person try again, return to the journal, which stays as it was, or quit without the backup.
- **After closing.** One line below "diary closed your journal." says whether today's backup was saved, why none was made, or that it failed, with no folder, journal text or passphrase in it. A signal or a closed window saves pending input and makes no backup.

Verification:
- **Unit tests** of the backup stages: a due backup recorded once after it succeeds; the desktop's passphrase rules, Control-U, Tab and a different confirmation; a paste and Escape; the remembered passphrase read from the in-memory Keychain on a worker, also behind a prompt; a Keychain that fails, holds nothing, or waits until Escape; a failed backup that leaves the plan unchanged and is tried again; no folder, unreadable settings and a backup already made today; Back up now whatever the schedule, and a remembered passphrase that breaks the rule; quitting during a backup; the development Keychain item; closing notes without content.
- **App tests:** `q` making today's backup first; Escape returning to unsaved writing, and Control-Q quitting during the backup; `b` and no second backup that day; missing settings explained, also from the reading views; a paste into the passphrase field.
- **View tests** at 80×24: the passphrase fields with every character hidden, the cursor after the last •, the folder's name and the keys, a different confirmation pointed out, `NO_COLOR`; the backup in progress and a failure with its cause.
- **Integration tests** (`tests/backup.rs`) on temporary synthetic journals and backup folders with the in-memory Keychain: a due backup at quit checked with `verify_backup` and the registry, recorded once in the plan, after which the desktop's due rule says it is done and a second session makes none, with Keychain never written; a typed passphrase for `b`, used again without asking and found in no file; a missing folder, an unreadable plan and no plan leaving the plan bytes unchanged or absent; an unavailable folder reported with its cause, leaving the plan, the journal and an earlier backup intact; the development Keychain item.
- **Pseudo-terminal test** of the real development binary: `q`, the passphrase typed twice in hidden fields, the backup made before `diary` closes, verified and recorded, and the passphrase nowhere in what the terminal received. The pseudo-terminal helpers moved from `tests/hangup.rs` to a shared `tests/pty` module.
- **Pseudo-terminal smoke run.** A development `diary` at 80×24 on a synthetic journal and a temporary backup folder: `b` showed the two fields, a 27-character passphrase was drawn as 27 bullets, a different confirmation was pointed out, then "Backing up your journal…" and "Backup saved."; `q` quit with status 0 and no extra line, today's backup being done. The passphrase never reached the terminal's output, the folder held one registered backup that `verify_backup` opened, and the plan recorded the date.
- **Totals:**
  - the terminal crate passes 199 tests, and `cargo test --workspace` passes 556 tests with 4 ignored;
  - strict Clippy and `cargo fmt` are clean, and `npm run spec:validate` passes 32 items;
  - no desktop TypeScript changed.

## Terminal reading on December 4, 2026

Task 6.1 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) is delivered. In `diary`, `r` opens the reading views from the day view and `/` opens search; Tab and Shift-Tab move between the four of them, Enter opens the entry or day shown, and Escape returns to the day. Their state stays while the day view is shown: the calendar keeps its browsed month, search its words and the week its notes.
- **Recent entries.** The latest 100 saved entries, newest date first and Morning before Evening as in the desktop's My Journal, with their date, slot, status and first words. A longer journal says the list is cut.
- **Calendar.** A Monday-first month with M and E markers, the focused day in reverse video and today underlined, the desktop's legend without its sentence about colours, and the focused date's entries with their values, wrapped rather than cut, and first words, or "No saved entry on this date." Arrows move a day or a week, Page Down and Page Up (or Control-N and Control-P) a month, `t` goes to today; months stop at January 0001 and December 9999. Empty days show nothing but their number.
- **Search.** Words typed into the field run journal-core's search after a 300 ms pause, over the title, the writing, the check-in answers, activities, small wins and the person's own emotion word (D-017); results never say which field matched, and searching saves nothing.
- **Week.** The Monday–Sunday ISO week of the day shown, or this week with `t`; ← and → move a week. The desktop's coverage sentence, one line per measure chosen for timelines, and the wins and actions sentence, or the desktop's one-sentence explanation while scores are hidden; then each day with its entries included in insights, or "No entry", with nothing counted or owed; then the notes. A week whose read fails shows no notes of the week left.
- **Weekly notes.** Edited with the writing's editor and saved as acknowledged revisions after a pause, on Escape, Control-S, when the week is left and on quit; a failed save keeps the text and the week, and after a conflict Control-S keeps the typed text and Control-R loads the saved notes, or keeps the typed ones while the week cannot be read.

journal-core gains `Journal::entries_between` and `Journal::recent`. The terminal's `Entries` and `Store` traits gain the reading and notes methods, and a shared test fixture replaces the per-module in-memory journals.

Verification:
- **Unit tests** of the calendar (Monday-first layout, markers, moves and pages across the month's edge and at the journal's limits, today across midnight, a failed read) and of the views' state (tabs, recent order and opening, a cut list, search after a pause and in a reflection answer, pastes, the calendar's month kept on return, week bounds, notes saved after a pause and when the week is left, a failed save keeping the text and the week, a conflict kept or loaded, a day of the week opened, the week following today unless notes are typed, the first and last journal weeks, a failed read keeping the notes).
- **App tests:** `r` and `/`, a day opened from the calendar and the month kept on return, typed letters never quitting in search, notes saved on quit or the warning when they cannot be, pastes into the search words and the notes.
- **View tests** at 80×24 and 120×40: recent entries with their dates and first words and the Gentle view count, the calendar's grid, markers, preview, reverse video and underline, search with its words, state, results and cursor, the week's counts, days and notes with the editor's cursor, Gentle view and hidden scores in the week, the reading views' keys list and their drawing under `NO_COLOR`.
- **Integration tests** (`tests/reading.rs`) on temporary synthetic journals through journal-core's public API: a word found only in a difficulty answer, with accent folding and ignored emoji, searching saving nothing; the calendar keeping its month after a day opened from it; weekly notes saved as revisions and reopened from any day of the week as the desktop reads them, with the desktop's own save continuing the revisions; a failed notes save keeping the text until a retry; notes changed by the desktop loaded or kept after a conflict; an empty journal with empty views and an empty week keeping its notes without creating an entry.
- **journal-core test:** `entries_between` oldest first with its limits and date errors, `recent` in the order of `list`, both without trashed entries.
- **Pseudo-terminal run.** A development `diary` at 80×24 on a synthetic journal in a temporary `TTD_DATA_DIR` listed its recent entries, opened one, paged the calendar to the previous month and back from an opened day with the month kept, found "fatigue" in a difficulty answer and opened that entry, showed the week of that day and then this week with its counts, saved notes with an emoji after a pause (status "Notes · Saved", stored at revision 1), showed an empty previous week with "No entry" on every day, and quit with status 0 after leaving the alternate screen.
- **Review fixes.** An adversarial review confirmed, and this slice fixes with tests: the notes of the week left shown and saved under a week whose read failed; Control-R marking typed notes saved when the week could not be read; the last week's days in the year 10000 opening a day view; the views restarting from a day they opened, or not restarting from a date chosen afterwards; failure messages cut at 80 columns; calendar values cut instead of wrapped; means rounded differently from the desktop; and `entries_between` comparing a signed-year bound as text.
- **Totals:**
  - the terminal crate passes 175 tests, and `cargo test --workspace` passes 532 tests with 4 ignored;
  - strict Clippy and `cargo fmt` are clean, and `npm run spec:validate` passes 32 items;
  - no desktop TypeScript changed, so Vitest is as in the check-in slice.

## Terminal check-in on December 4, 2026

Task 5.1 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) is delivered. In `diary`, `i` opens the slot's check-in:
- **Stages.** The desktop's stages and order for the slot: Morning looks ahead with today's intention, a small step and activities already done; Evening looks back with what was done and the next step. An Evening entry with an intention keeps that stage. Quick Check-in asks for mood and energy only; with scores hidden it has no questions, and `i` says so. While scores are hidden (Gentle view or the scores preference), no score is asked and the progress stage goes, as on the desktop.
- **Answers.**
  - Mood and energy from 0 to 10, pride and progress from 1 to 10, by digit, arrow, Home or End; Delete clears a score, which is saved as no answer, never as 0.
  - The emotion search lists matching words of the shared catalogue with their family and saves nothing; Enter chooses a word, its Clear keeps the scores and the person's own word, and "Another emotion" takes any language.
  - Written answers, activities (preset or in the person's own words), small wins (added, edited, kept out of insights, removed, or "Nothing to add today"), and the pride answer added once as a small win.
  - An answer holding a control character can only change in Through the Days.
- **Saving.** The first change creates the draft in the preference time zone and depth. Answers are saved after the writing's quiet moment, on Escape, Control-S and quit, with the same save state, failure notices and Control-R reload after a conflict. A check-in save carries the stored document, so writing that is read-only in the terminal stays byte-identical. After the last stage, Enter saves and starts writing.
- **Reading.** Below the writing, every answer is shown under its question, in the order of the stages, with scores hidden as the preferences say.
- **Keys.** Tab and Shift-Tab move through questions and stages; Page Down and Page Up, or Control-N and Control-P, move a stage. The focused question is marked with › and an underline, and its keys are explained under it. The reading footer now lists `i check-in` instead of `d depth`, which the keys list still gives.

The writing editor's text field moved to `editor.rs` and its save state to `autosave.rs`, unchanged, so the check-in's text answers use the same keys, drawing and caret. `rules.rs` ports the desktop's stages, score wording, activity categories and feeling areas, and `tests/fixtures/rules.json` now also holds their results.

Verification:
- **Unit tests** of the check-in's state and keys: a cleared score saved as no answer; digits, arrows, 1 then 0, and pride's 1–10 range; searching that saves nothing, then Clear keeping the scores and the person's own word; the search's matching and order; Morning and Evening stages and fields; Gentle view and Quick Check-in; moving through every stage without a change; small wins typed, kept, edited, emptied, kept out of insights and removed; pride added once; activities by category and in the person's own words; line breaks and pastes in answers; an answer with a control character.
- **App tests:** the first answer creating the draft in Pacific/Auckland, saves after the pause and on Escape, and nothing saved by opening and closing again; a check-in save on read-only writing; a conflict keeping the answers until Control-R; Quick Check-in with hidden scores; Enter at the end starting writing; quitting with a failed save; an empty check-in at midnight.
- **View tests** at 80×24 and 120×40: the steps, the focused question, its hint and the footer; a score in words and, under `NO_COLOR`, in reverse video; the emotion results with their families and the cursor in the search; a tall stage scrolled to the focused question; Gentle view; every answer in the reading view, with and without scores.
- **Integration tests** (`tests/checkin.rs`) on temporary synthetic journals, reopened through journal-core's public API in the desktop's JSON format:
  - every Morning answer saved as its own value: scores, emotion and own word, the reflection answers with a line break, a preset and an own activity, a manual win and the pride win;
  - nothing saved by searching;
  - a cleared mood and an untouched energy saved as null;
  - read-only writing byte-identical after a check-in save.
- **Rules fixture.** `rules.json` adds the 8 stage orders (slot, scores shown, intention), the four score scales with every value's words, the 9 activity categories and 36 feeling-area cases; Cargo and Vitest check them.
- **Pseudo-terminal run.** A development `diary` at 80×24 answered an Evening check-in on a synthetic journal in a temporary `TTD_DATA_DIR`, with an emoji in an own word and an activity and a two-line answer. The status read "Saved" after a quiet moment, and Escape showed every answer in reading. Control-Q exited with status 0, and journal-core reopened each answer as its own value.
- **Totals:**
  - the terminal crate passes 130 tests, and `cargo test --workspace` passes 486 tests with 4 ignored;
  - Vitest passes 725 tests in 64 files, and `tsc` is clean;
  - strict Clippy and `cargo fmt` are clean.

## Terminal writing on December 4, 2026

Tasks 4.1–4.3 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) are delivered. In `diary`:
- **Writing.** Enter opens the slot's writing as light Markdown in a `ratatui-textarea` editor.
  - The first input creates the draft in the preference time zone and depth.
  - Text is saved 700 ms after the last edit, on Escape, on Control-S and on quit. Text that did not change is never written again.
  - Closing the terminal window, a termination, hang-up or interrupt signal, a terminal that went away, or a panic also saves pending writing before the journal closes and the data folder is released. Terminal events are read on their own thread, since crossterm can keep rereading a closed terminal without returning.
  - The save state follows the desktop's saver: Saved for a saved entry, Saving… while typed text waits, and Couldn't save, with its reason, from a failed save until a save succeeds.
  - A failed save keeps the text and the editor open. Control-R loads the saved version after a conflict. Quitting with unsaved text asks twice, also in a window below 80×24, which then shows the warning.
  - At midnight, as on the desktop's Today view, an entry open stays on its date and a view with no entry open moves on to the new date.
- **Keys.** Control-Z undoes and Control-Y redoes; Control-Shift-Z redoes only in terminals that report Shift with Control. Word moves and deletions follow what macOS terminals send, Option letters type their letter, and Control-L draws the screen again. Reading ignores Control and Option combinations.
- **Read-only writing.** Writing the dialect cannot reproduce exactly, or that holds a control character, stays read-only with a note.
- **Depth and completion.** `d` cycles the writing depth, and `c` marks the entry complete or back to draft. A refused completion names what is missing; its note on hidden scores points to Through the Days. Gentle view hides durations and completion, and keeps the status as the desktop does. Unreadable display preferences are reported above the status line, which keeps the depth, status and save state.

The spike chose `ratatui-textarea` 0.9.5; design.md records why. The widget measures each character on its own:
- it counts a joined emoji such as 👩‍💻 as two glyphs, so `diary` places the caret over the drawn graphemes itself;
- it counts an emoji with a variation selector such as ❤️ as one cell where terminals draw two, and cuts rows at the editor's edge, so `diary` draws the rows itself and wraps the text short of the edge when a row would reach past it.

The caret and Backspace still step through a joined emoji one character at a time; manual acceptance (task 8.1) will record how this feels.

An adversarial review of the first version of this slice confirmed and fixed:
- writing lost, and `diary` left running with the folder held, when the terminal window closed;
- Escape or Control-S rewriting an unchanged entry;
- Option-←/→ typing `b` or `f`;
- ❤️ rows hiding characters;
- the caret after a full row;
- a quit warning hidden in a small window;
- notices after failed depth and completion changes;
- a paste between two Control-Q presses;
- midnight, save-state and Gentle-view differences from the desktop;
- the status line hidden by unreadable preferences;
- `--help` and failure reports describing a read-only `diary`;
- the hidden-scores note;
- a rules fixture case;
- documentation of Control-Shift-Z.

It rejected ignoring keys in a small window, which could lose typing during a resize.

Verification:
- **Measurements** of a 50,000-word entry in a release build, a key and a full redraw at 100×30:
  - about 4 ms per key with 500 paragraphs, 4.6 ms with one paragraph, at worst 5 ms;
  - with a ❤️ every 15 words, a median of 4.4 ms, and up to 43 ms for the redraw that first narrows the editor;
  - about 20 ms to open the editor;
  - 2–8 ms to read the text before a save.
- **Unit and view tests:**
  - draft creation in Pacific/Auckland;
  - nothing created without typing, also after typing and erasing, and nothing saved by leaving an unchanged editor;
  - autosave timing, save states and failures that stay shown until a save succeeds;
  - storage failures and conflicts that keep the text, and the notices of failed depth and completion changes;
  - quitting twice after a failure, a key or paste in between, and the warning in a small window;
  - the nesting limit;
  - read-only writing;
  - depth before and after the draft;
  - completion and its explanations;
  - midnight with an empty editor, a saved entry and an empty slot chosen afterwards;
  - Gentle view, with durations following their own preference;
  - unreadable preferences;
  - the word keys terminals send, and reading ignoring Control and Option;
  - the caret after CJK, emoji and joined emoji on a wrapped row, and after a full row;
  - rows with ❤️, sparse and dense, drawn whole;
  - `NO_COLOR` while writing;
  - the small window keeping the writing;
  - control characters left out of pastes.
- **Integration tests** on temporary journals through the launch API, each reopened through journal-core's public API as the desktop does:
  - formatted French text with emoji, a link and HTML kept as text, saved once as the next revision of one Evening entry;
  - nothing created after moving and quitting without typing;
  - a failed save kept until a retry saves it;
  - a conflict reported by journal-core, then the saved version reloaded;
  - read-only writing byte-identical after depth and completion saves;
  - the nesting limit saving nothing.
- **Pseudo-terminal tests** (`tests/hangup.rs`): the development `diary` writes on a pseudo-terminal, which is closed before the autosave delay, once with the hang-up signal and once without. The text is saved, `diary` ends, and the folder opens again. Both tests fail on the first version, where `diary` kept running.
- **Rules fixture.** `apps/terminal/tests/fixtures/rules.json` covers 8 visibility combinations, the 3 depths, 3 statuses and 14 completion explanations. Cargo and the desktop's `terminal-rules.test.ts` both check it.
- **Desktop change.** `completionExplanation` moved unchanged from `CompletionControl.tsx` to `status.ts`, so that the test can import it.
- **Pseudo-terminal smoke run** of this version (a 100×30 pseudo-terminal, a new synthetic development journal):
  - Enter, then `Merci ❤️ pour cette journée **calme** ☀️ et` and a long word, saved after the pause;
  - Escape returned to reading without saving again;
  - `d` saved Deep Reflection, `c` explained the missing mood and energy, and `q` quit with exit status 0;
  - the journal held one Morning entry at revision 2 with the text, the bold mark and both emoji;
  - "diary closed your journal." was the only line printed after the alternate screen closed.
- **Totals:**
  - the terminal crate passes 98 tests;
  - the desktop's Rust crate passes 184, with 4 ignored as before;
  - Vitest passes 722 tests in 64 files;
  - `npm run spec:validate` passes 32 items;
  - strict Clippy, `cargo fmt` and `tsc` are clean.

## Terminal light Markdown on December 4, 2026

Tasks 3.1–3.2 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) are delivered; task 4.2 wired the dialect into `diary`. `apps/terminal/src/markdown.rs` provides three functions:
- `render` writes a document as light Markdown;
- `parse` reads typed text into the journal's nodes and marks;
- `editable_text` gives the text only when it reads back as the same document.

The dialect is line-based and simpler than CommonMark: blank lines separate blocks, a new line in a paragraph is a line break, and links and other HTML stay text. Documents it cannot reproduce, such as bold that starts with a space, a letter-numbered list or an unknown node, are not editable and so stay read-only.

The design changed during implementation. The first proposal reproduced the desktop's TipTap export byte for byte in journal-core and parsed CommonMark. The specs only need the document to stay the authority and the desktop to open it exactly, so a dialect of the terminal's own replaced it, with an acceptance check by the desktop. design.md and ADR 0008 record the reasons.

Verification:
- **Unit tests:** 15 cover every construct, escapes, empty paragraphs and breaks, read-only documents, the nesting limit and reading time that grows linearly with the length of the text.
- **Property tests:**
  - Any typed text built from 43 markup fragments becomes a valid document that reopens for editing unchanged. This passed 50 consecutive runs of 4,000 generated texts each. The failures it found during development were fixed and their seeds kept in `apps/terminal/proptest-regressions`:
    - a code span ending with a backslash;
    - white space at the edge of a mark;
    - a paragraph of white space alone;
    - a paragraph starting with spaces after a list.
  - Any text at all parses without panicking.
- **Shared fixture** `apps/terminal/tests/fixtures/markdown.json` (15 canonical texts covering every node and mark):
  - Cargo reads each back exactly, and journal-core saves each document;
  - the desktop's `terminal-markdown.test.ts` passes 16 cases with `canEditExactly`.
- **Totals:** the terminal crate passes 51 tests. Strict Clippy, `cargo fmt` and `tsc` are clean.

## Read-only terminal journal on December 4, 2026

Tasks 2.1–2.3 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) are delivered. `apps/terminal` builds `diary`, which:
- refuses without an interactive terminal, then opens the journal only after the checks in design.md's launch order:
  - a missing folder or journal, or an unfinished restore, is refused before ownership is claimed, so nothing is created;
  - the ownership lock is claimed next;
  - older, newer and damaged journals are refused through journal-core's read-only inspection;
- shows today's journal date in the preference time zone, Morning and Evening, the title, the writing and a check-in summary, all read-only;
- moves between days within 0001–9999, follows today across midnight, scrolls and lists its keys.

Journal text appears only on the alternate screen. Control characters are drawn as inert placeholders, `NO_COLOR` is honoured, and below 80×24 only a request for a larger window is drawn. A panic restores the terminal and reports only its source location. The command line accepts only `--help` and `--version`. The desktop's ownership refusal now names Through the Days and diary. `make terminal`, `make terminal-dev` and `make install-terminal` were added (the last is release only and was not run), along with a macOS CI job for the terminal crate.

Verification:
- **Rust suites (local):**
  - journal-core: 151 tests;
  - journal-host: 21;
  - desktop: 184 passed with 4 live-only ignored, including the new two-program refusal message test;
  - terminal: 33 tests. These are 24 unit tests (sanitising, document rendering and wrapping, navigation, midnight, dates, scrolling, keys, `NO_COLOR`, views at 80×24 and 120×40, Gentle view, the small window, the alternate-screen sequences), 6 launch tests on temporary folders and 3 tests that run the binary.
- **Formatting and lint:** `cargo fmt --all --check` and strict Clippy pass for all four crates.
- **Refusals:**
  - Missing folders and journals, and unfinished restores, create no file.
  - A held folder stays byte-identical.
  - Older (version 5), newer (a future version 99) and damaged journals keep their database byte-identical. As with the desktop's read-only inspection, SQLite adds an empty `-wal` and its `-shm` index when it reads a write-ahead-log journal.
  - Unreadable preferences fall back to the defaults and stay as stored.
- **Pseudo-terminal smoke run** (`script`, a 100×30 window, a synthetic development journal), with the keys `l`, `h` and `q`:
  - the date header, slots, heading, writing with an emoji, mood and keys were drawn;
  - the next day showed its neutral empty-slot note;
  - quitting left the alternate screen;
  - "diary closed your journal." was the only line printed after it, and no journal text appeared outside the alternate screen.
- **Not yet run:** a physical Terminal.app and iTerm2 pass, as listed in task 8.1.

## Journal-led ACT software on December 4, 2026

D-030 and the exact content approval D-031 are implemented: selected saved journal inputs can be explored with CBT, ACT or an explicitly chosen Both approach; four original ACT reflections also work fully offline. Separate versioned guided answers preserve authored language, optional steps, acknowledged revisions, correction history and 30-day trash. Flexible paths add distinct dated attempts; a separately confirmed action uses the existing plan authority. No value, answer, goal, win or outcome is inferred. [ACT delivery](act-practices.md) records entry routes, contracts and verification.

Schema 7 follows the delivered schema-6 emotion barrier. Protected upgrades and encrypted/safety recovery include guided-only/trash-only journals, typed links and history. Actual older schema-5 and schema-6 readers refuse the new journal before data writes; a checkpointed refusal leaves every file byte-identical. Downgrade uses a compatible older build and its verified pre-upgrade backup while preserving the newer journal aside. Content-free operation identities prevent replay after permanent path deletion, including after recovery; changed live retries conflict without duplicating private request text.

The separate ACT/Both gate enables only `gpt-5.4-mini-2026-03-17` / `journal-act-1` / `journal-act-schema-1`, low reasoning, after twelve authorised synthetic live cases pass (19,243 input and 3,027 output tokens). The original CBT gate remains separate. These checks are prototype evidence, not clinical validation; no personal journal was sent. Weekly/timeline evidence names each ACT template and counts distinct exercises, plans, actions and wins without treating a value as completed.

The final interface suite passes 689 cases; the workspace Rust suite passes 346 cases with four live-only evaluations deliberately ignored. TypeScript, formatting and strict Clippy pass. All 218 compiled-browser cases and fourteen isolated native launches pass again after the final creation/preview fixes. The debug bundle builds and passes strict codesign verification; release-mode compilation also passes. [ACT delivery](act-practices.md) records exact boundaries and the fixture regression. Original physical keyboard, VoiceOver, Keychain/file dialogs, exFAT, OS-offline and other native acceptance remain open in their original changes. The installed application and personal journal remain untouched.

Final PR review adds seven red-before/green-after creation regressions: manual ACT startup reuses its unacknowledged draft identity; an action preview retains pending text/operation, protects it during a reflection save and retries the original confirmed request after later authored edits. The full 689-case interface run and fourteen native launches pass after these fixes. This follow-up changes no schema, model or approved template wording.

## Shared host crate for the terminal journal on December 3, 2026

Tasks 1.1 and 1.2 of [add-terminal-journal](../openspec/changes/add-terminal-journal/tasks.md) are delivered without changing desktop behavior.

`crates/journal-host` now holds, moved from the desktop shell:
- data-folder resolution with the development rules, the restore marker and journal replacement (`paths`, moved whole);
- the ownership lock (`ownership`);
- the Keychain store with the backup passphrase item (`keychain`).

The desktop re-exports them and keeps its AI provider items. The restore interruption hooks and the fake Keychain are reachable only through the `test-support` feature of the desktop's dev-dependency. `APP_IDENTIFIER` and `platform_data_dir()` prepare the terminal. journal-core adds:
- `BackupPlan::is_due` and `BackupPlan::record_success`, used by `Journal::backup_if_due` and by the desktop's explicit and daily backups;
- `Entry::draft_in`, for drafts in the preference time zone.

Verification:
- **Rust suites (local):**
  - journal-core: 151 tests, including the new Pacific/Auckland midnight due-rule and `draft_in` cases;
  - journal-host: 21 tests, the 15 moved data-folder tests plus a two-process ownership test, lock-file safety tests, the development backup item and the platform folder;
  - desktop: 183 passed, with the 4 live-only cases ignored, including a new check that Tauri's data folder for the shared identifier equals `platform_data_dir()`.
- **Test inventory:** every desktop test function on main still exists after the move (201 on the rebased main), in the desktop or in journal-host. `state/tests.rs` and the AI tests are unchanged.
- **Formatting and lint:** `cargo fmt --all --check` and strict Clippy pass for journal-core, journal-host and the desktop.
- **CI:** the macOS job now lints and tests journal-host. No TypeScript changed; the interface and end-to-end suites run in CI on the PR.
- **Lockfile:** `Cargo.lock` only adds the new crate; no dependency version changes.

## Terminal journal planning on December 3, 2026

The person asked whether the journal could be used from a terminal, and confirmed these decisions (D-032–D-037):
- a full-screen interface launched with `diary`, without AI;
- one program at a time;
- Morning and Evening writing, the complete check-in, reading and the encrypted backup at quit;
- light-Markdown editing that becomes the same document, or read-only writing when the round trip is not exact;
- no title editing.

[add-terminal-journal](../openspec/changes/add-terminal-journal/proposal.md) specifies the new `terminal-journal` capability, along with deltas to `desktop-shell` (the refusal names both programs) and `journal-editor` (an exact round trip for an editing surface). ADRs 0007 and 0008 record the proposed ownership and Markdown trade-offs. O-013 defers whether the terminal may ever remember a typed passphrase.

This is specification work only. No application code, crate, Make target, CI job, journal or backup changes, and every implementation task remains unchecked. The proposed shared host crate and journal-core additions are engineering proposals to verify during implementation.

## Expanded-emotion PR test follow-up on December 3, 2026

The first PR #138 interface job passed 641 cases and hit its 15-second deadline in the existing small-win CRUD/insights-choice case. That case simulated every character of four long synthetic texts through the full Today workspace. It now uses real clipboard paste for those texts and retains Enter submission, all three additions, blank-edit feedback, individual insights choice, removal and the final exact persisted answers. Incremental typing/autosave scenarios remain unchanged. No production code, timeout or retry changes.

Ten independent executions using CI's worker/timeout options pass (225–287 ms each locally), as do all 34 related Check-in/discovery/Gentle cases and the full 642-case interface suite. This follow-up has no product behavior or main-spec change; original physical acceptance remains open.

The second PR run passes specs, all 642 interface cases, the core and the native macOS job. One WebKit search test reaches its 30-second whole-test limit while clicking 57 results. That coverage is now partitioned into four bounded family journeys (14/14/13/16 clicks), each retaining all 57 global results, plus the independent complete-ID/geometry/keyboard/restart case. The full suite now has 190 cases; all global results retain real centre-click coverage. No product, timeout or retry changes.

## Reminder test synchronisation on December 2, 2026

The post-merge Application run on main `3e2c7c7` failed only the off-screen/Gentle reminder regression: its first default findBy query timed out while mounting the full App. The same tree had passed the PR checks; Rust, native and specification jobs on main passed. Inspection and independent review found no initial reminder eligibility or consumption race.

The regression now awaits React's async act boundary for each of its three App mounts, then asserts the settled UI synchronously. It preserves the off-screen, Gentle, visible-consumption and Skip-without-outcome assertions without sleeps, added timeouts or retries. The thirteen practice-reliability cases, ten independent executions of this reminder scenario and all 634 interface cases with CI's two-worker/15-second options pass locally; TypeScript and 32 strict OpenSpec items pass. This is a test-only repair with no delivered behavior, main-spec or acceptance-completion change.

## Repository reliability repairs on December 2, 2026

All 23 open issues #112–#134 remain relevant against main `dcb3c84` and have software repairs with regressions. [The issue audit](issue-resolution-2026-12-02.md) maps each issue to its observable fix and evidence: cancellation across initial AI checks, useful repetition/errors, preserved CBT creation drafts and citations, visible-only reminders, local schedules resilient to rule changes, correction corruption/focus/undo/Unicode safety, reading refresh/notes resilience, managed backup publication/error causes and synchronous per-folder ownership in every build.

Verification: 634 interface cases, 158 compiled WebKit/Chromium cases and 317 Rust cases pass, with three live-only evaluations deliberately ignored. TypeScript, strict workspace Clippy, debug macOS build and all ten isolated native smoke launches pass. Strict OpenSpec validation passes 32 items. No journal/backup schema or model/prompt changes, live paid request, installed-app update or personal-journal use. Historical unmanaged backup files remain outside automatic deletion; recorded schedule instants remain authoritative until explicitly rescheduled.

Verified scenarios are synchronised to affected main specs; narrowly verified desktop ownership and trash/publication capabilities do not imply closure of original native milestones. Physical acceptance remains open. The later emotion implementation is recorded below; ACT remains planned. This issue-repair slice did not archive a change.

## ACT planning on December 2, 2026

Historical planning snapshot; the December 4 delivery above supersedes its runtime and content-review status.

The person confirmed ACT from selected journal analysis plus manual offline exercises (D-030). [add-act-practices](../openspec/changes/archive/2026-12-04-add-act-practices/proposal.md) defines four proposed original templates, independent authored values/answers, flexible dated attempts and an ACT-specific evaluation gate for the existing consent-bound journal route. The exact English questions remain reviewable draft content under O-012.

Current seven-answer thought records and three exercise-kind variants are not a generic ACT engine. The plan retains their meaning, proposes separate bounded versioned guided records, reuses the existing action-plan authority and extends typed source/evidence/recovery boundaries. The provisional ACT schema step follows the emotion compatibility barrier and must be checked before implementation. This is specification work only: no ACT runtime support, migration, live model evaluation, main-spec sync or milestone closure is claimed. All new implementation tasks remain unchecked.

## Expanded emotion catalogue implementation on December 2, 2026

D-029 is implemented in [expand-emotion-vocabulary](../openspec/changes/archive/2026-12-03-expand-emotion-vocabulary/proposal.md). The shared vocabulary v2 contains 72 original words (18 per family), preserving every version-1 record and silhouette. The compact original 36-word overview gains local global-label search and family focus/Back; hidden selections, custom words and independent nullable scores remain available. Browse actions do not save. Selected words and restored controls are scrolled into view immediately; the enlarged/narrow Grounded regression failed in both engines before that correction and passes after it.

Schema 6 adds the minimum-reader barrier without columns or a backup-format change. All schemas 1–5 require the existing verified encrypted pre-upgrade backup. Frozen fixtures, active/trash recovery and native state tests preserve journal/reading/CBT/practice/history content. The actual previous schema-5 core refuses the newer journal before data writes; database bytes/WAL content remain unchanged (SQLite may create empty WAL/SHM coordination files). Old-build recovery restores schema 5 with the newer journal aside; new-build restore retains schema 6. The reproducible isolated probe and detailed evidence are in [emotion vocabulary](emotion-vocabulary.md).

Full verification: 642 interface cases, 190 compiled WebKit/Chromium cases and 324 Rust cases pass, with three live-only evaluations ignored. TypeScript, formatting, strict Clippy, frontend/debug macOS build and strict ad-hoc codesign verification pass. Ten isolated native smoke launches pass; the additional old/new reader probe drives native Overwhelmed save, encrypted core recovery and native restart. No live paid requests, installed-app update, personal journal or Keychain use. Verified behavior is synced to daily-check-in/local-persistence main specs. This completed emotion change is archived on December 3, 2026 after its 12 delivery tasks and checks. Original physical native acceptance remains open in the original active changes; ACT remains planned.

## Writing first and smaller emotion cloud on December 2, 2026

D-028 places the writing area above the optional check-in in both layout and document/keyboard order. The workspace now stacks writing then reflection for every writing depth and Gentle view; the former sidebar/sticky and feeling-only positioning rules are removed. Compact scores and all 36 original geometric emotion choices remain available below writing. The cloud maximum is 35rem (560px at normal text size), reduced from 44rem (704px), with the original 13px normal word text and natural quadrant reflow when circular placement would be cramped. No journal identity, autosave, independent-answer, schema or AI behavior changes.

The 610-case interface suite and all 158 compiled WebKit/Chromium cases pass, followed by 24/24 focused writing/small-window cases after the final geometry correction. The updated public Today keyboard case fails before the DOM reorder and passes afterward. Browser assertions cover document and visual writing-before-check-in order at normal/narrow widths, Quick Check-in, Daily Journal, Deep Reflection, Gentle view and 150% text.

Actual normal-size rendering measures the cloud at 560px against about 702px in the baseline capture, retaining 13px word text. All 36 centre-point selections pass without selected word wrapping; the smallest wide target is 78×42px. At 720×560, dark appearance and 150% text, all 36 choices remain reachable, writing ends above the check-in, no horizontal overflow occurs and targets measure at least 132×78px. Forced-colour/reduced-motion inspection keeps selected Discouraged on one readable line. Both latest debug/release builds and strict codesign verification pass, as do all ten isolated native smoke launches using disposable development journals.

The verified D-028 check-in requirements and writing-first Purpose are synced to main specs. The D-027 figures below remain historical measurements of the preceding larger cloud; the measurements above verify the smaller layout separately. Original physical-key, VoiceOver and hardware-offline milestone acceptance remains open. No change is archived by this follow-up.

## Compact scores and emotion cloud on December 1, 2026

D-027 refines the earlier dial presentation: mood and energy use compact numbered strips, while all 36 original emotion words appear directly in four labelled quadrants as distinct, stable geometric bubbles. The shapes have family-coloured fills at rest, stronger fill/halo on hover or keyboard focus and persistent non-colour selection markers. Descriptions, another-emotion text, independent scores and Gentle view are retained. The feeling stage gains space for the cloud; other stages and Quick Check-in keep their compact layout. No schema, API, completion rule or AI behavior changes.

Software evidence includes the 610-case interface run, 27 focused Check-in/Gentle cases after the focus-description regression correction, all 158 compiled WebKit/Chromium journeys and a final 14-case writing rerun after the fill/focus updates. Both browser engines exercise actual pointer selection of all 36 words. Direct 720×560, 150% text and dark checks also reach every bubble without horizontal overflow. All records are synthetic.

Light/dark and forced-colour/reduced-motion captures verify readable filled shapes and selected markers. Actual SVG fill/text measurements give minimum contrast ratios of 8.41:1 in light mode, 5.07:1 in dark mode and 5.65:1 when active. At 720×560 with 150% text, the smallest measured bubble target is 132×78px, with no label overflow. Browser keyboard checks using native radios pass zero → ArrowRight 1 → Clear and energy 10. Final ad-hoc-signed debug/release builds include the forced-colour/centre corrections and pass strict codesign verification; all ten isolated native smoke launches pass with disposable development journals.

The verified check-in requirements are synced to main specs. Original physical keyboard, VoiceOver and hardware-offline milestone acceptance remains open, and the change is not archived. The next section records the earlier dial version's evidence.

## Feeling-control visual update on December 1, 2026

The check-in now uses circular mood/energy controls, an energy gradient from red through amber to green, readable numeric/word values and an explicit unanswered state. A four-family wheel navigates the original emotion words, preserving explicit choice, descriptions, another-emotion text and independent scores. Pride/progress retain their original linear controls. No data schema, completion rule, provider or AI behavior changes.

Verification: TypeScript, 610 interface cases and all 156 compiled WebKit/Chromium journeys pass. The family-navigation test first failed without the wheel; a later focus regression exposed returning to the first word instead of the selected word and passes after correction. Browser screenshots cover light/dark, 720×560 at 150% text and forced-colour/reduced-motion emulation. Keyboard zero/arrow/Clear and original independent-save/Gentle behavior are verified. The frontend and ad-hoc-signed debug app build successfully; codesign verification and all ten native synthetic smoke launches pass. All records are synthetic. Physical VoiceOver/keyboard and hardware-offline milestone acceptance remain open.

## Journal-led CBT software on December 1, 2026

The `feat/manual-cbt` continuation implements D-023–D-025: explicit saved-journal selection, exact consent, evidence-checked optional hypotheses, corrected/accepted targets and flexible practice paths with separate dated attempts. Schema 5 adds protected persistence/recovery while existing worksheets/plans keep their answers and outcomes. Source changes hide retained generated content; permanent source deletion or explicit generated-data removal scrubs path history without deleting authored notes. Existing Weekly Review/timeline counts remain independent.

Verification: 609 interface/state/guard cases and 156 compiled WebKit/Chromium journeys pass. The signed debug bundle and all ten native synthetic smoke launches pass, including practice creation/reopen. Two separate one-request native synthetic checks pass through real OpenAI/Keychain; the final run also reopens the accepted path without a provider and recovers independent notes and distinct worksheet/plan observations. Temporary journals and test credentials were removed. The installed release and personal journal remain untouched.

The journal-analysis `gpt-5.4-mini-2026-03-17` / `journal-cbt-13` / `journal-cbt-schema-7` / low-reasoning combination passes all 15 current synthetic matrix cases. All 207 matrix requests and failed earlier versions are preserved with measured token totals in [journal-led practice](cbt-journal-practice.md). The two native live calls are additional to that matrix. This is prototype evidence, not clinical validation; source attribution and native recurrence checks do not prove an interpretation.

Rust software checks include 126 journal-core cases, native boundary/command contracts, path-only/path-trash-only safety recovery and strict Clippy. The first broad run exposed an inventory test that read only the old command module; it was corrected to include practice commands and passed its focused rerun. The final whole-workspace run passes 296 cases (126 core and 170 native), with three live-only cases deliberately ignored; the doc targets also pass. TypeScript, formatting and both doc-test targets pass. Main specifications are synchronised for the verified journal-analysis/path capabilities and worksheet/provider additions. Neither CBT change is archived.

Task 5.3 of the new change and task 5.1 of the earlier companion remain open for physical-key, VoiceOver, real Keychain-prompt/denial and hardware/OS-offline acceptance. See [the manual checklist](cbt-native-acceptance.md). A merge delivers a development preview; it does not close these human checks or any other milestone's acceptance.

## Journal-led CBT clarification on November 30, 2026

The person clarified that CBT should begin with analysis of selected Morning/Evening journal inputs on one or several dates, followed by corrigible thinking-cycle hypotheses, relevant exercises and continued practice. They confirmed analysis on request and flexible dated attempts with optional review (D-023–D-025). The existing blank worksheets and one-answer prompts are reusable foundations, but do not implement that journey.

[add-journal-led-cbt-practice](../openspec/changes/add-journal-led-cbt-practice/proposal.md) captures the proposed phase-3b extension, its source/consent/evidence contracts, practice ownership, engineering design and unchecked implementation tasks. This update changes planning and terminology only. It adds no delivered capability to main specs, sends no journal content to a provider, changes no installed build and does not close earlier native acceptance. The November 30 verification totals below describe the preceding CBT software, not this new proposal.

## CBT review integration on November 30, 2026

The `feat/manual-cbt` continuation implements the remaining Weekly Review and timeline projections. Both surfaces use the same permission-aware native evidence query, including linked parents outside the selected dates. Current worksheet states and explicit action-plan outcomes remain separate from entries, reported actions and canonical wins. Source changes hide stale generated material while preserving authored notes; delayed replies cannot revive removed excerpts. The timeline's CBT layer is initially off and source navigation preserves its context.

Verification: 602 interface/state/guard tests, 148 WebKit/Chromium journeys, 285 Rust unit/integration cases, separate doc-test targets, strict Clippy and a signed debug bundle pass. Eight native synthetic launches now include weekly CBT evidence, timeline navigation, source exclusion and notes preservation on macOS 26.5.2 (25F84). The first concurrent cargo/bundle run encountered a doc-test dependency-artifact mismatch; the sequential doc-test rerun passes. All test journals are isolated; the installed release remains untouched. No new live AI evaluation was necessary because model and prompt versions were unchanged.

The software portions of CBT tasks 2.2 and 2.3 are delivered. Manual native CBT acceptance (task 5.1) remains open, with a prepared fictional test window and [checklist](cbt-native-acceptance.md). The change stays active until those actual results are recorded. Provider/writing-correction work in the separate 3a change retains its own unfinished scope.

## CBT continuation on November 29, 2026

The current working copy is `through-the-days` on `feat/manual-cbt`, based on main `5e3fd8e`. PRs #105 and #106 were integrated before this work. The three obsolete neighbouring worktrees used for the merge/build were removed after preserving unpublished work; the November 25 directory table below is historical. The pre-update manual-CBT snapshot remains in stash `86e67bb5533a36d3fe45be43dcf665de54823fa3` and recovery artifacts under `.git/cleanup-20261129-build-*`.

The development preview now includes offline thought records, activation/problem-solving plans, later explicit outcomes, correction history, restorable trash, protected schema-4 migration and encrypted recovery. A single opt-in internal reminder is consumed without an invented outcome when skipped. The OpenAI CBT adapter reuses the native provider boundary and separate Keychain storage; the exact small-model snapshot passed eight synthetic cases with `cbt-prompts-2`. The failed first run is preserved; 16 live calls total used only synthetic content. See [CBT development](cbt-development.md) for behaviour, credentials, evaluation and limits.

Verification includes TypeScript, 596 component/state/guard tests, including the cancellation regression, Rust workspace tests and the later annotation/safety-backup cases, 144 WebKit/Chromium journeys (including four CBT journeys), strict Clippy, a signed debug bundle and seven synthetic native launches including CBT creation and recovery. Final commands and evidence are listed in the CBT OpenSpec tasks. No personal journal was used by these checks, and the installed release was not replaced by a development smoke launch.

Weekly worksheet totals and CBT timeline projections remain unfinished; existing milestones' manual macOS acceptance remains open. The active CBT change is not archived. Earlier implementation statements below describe their historical audit date, not the current CBT/AI scope.

## Consolidation on November 25, 2026

The validated corrections in PRs #28–31 and #33–43 are integrated into main. The local `fix/23-backup-folder-reads` branch is integrated with the restore error handling and interruption-safe staging. No milestone is archived by this Git cleanup; native manual acceptance remains open.

### Current working copies

| Directory | Branch | State |
|---|---|---|
| `through-the-days` | `main` | Consolidated working copy. |
| `through-the-days-fixes-1` | `fix/13-v2-upgrade-reading-records` | Uncommitted correction retained. |
| `through-the-days-fixes-3` | `fix/11-backup-off-journal-lock` | Local commit and uncommitted follow-up retained. |
| `through-the-days-fixes-5` | `fix/7-guard-pending-saves` | Uncommitted correction retained. |

The original journal/reading working files are preserved in stash `dc8299bf641e3e9629d4beb4fb54e8fe73eeb064`. The earlier reading recovery stash is also retained. Inspect a stash before restoring it into an isolated worktree: applying the older files over current main would replace later corrections.

Merged branches and obsolete clean worktrees were removed after checking their ancestry and working files. Git recovery bundles and the old `.reference` verification logs are retained under `.git/cleanup-*20261125*`; these local recovery artifacts are not repository source or product data. Worktrees with unpublished changes were kept.

### Combined verification

All fixtures are synthetic. Validation ran against the assembled code before publication; the published code tree was compared with that snapshot.

| Check | Observed result |
|---|---|
| `npm run check` | Passes after aligning callers of the revised summary API. |
| `npm test -- --maxWorkers=2 --testTimeout=15000` | 514 tests in 44 files pass. The ten settings cases pass again after caller alignment. |
| `TTD_E2E_PORT=1487 npm run test:e2e -- --workers=2` | 126 WebKit/Chromium cases pass against the bundled frontend. |
| Rust workspace suites | 189 tests pass: 188 in the sandboxed run, plus the native second-process case rerun with access to its local Unix socket. |
| `cargo test --workspace --locked --doc` | Both doc-test targets pass. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passes. |
| macOS debug bundle build | Passes for the assembled native/renderer code. |
| `npm run smoke:native` | All five synthetic native launches pass, including authored reading-record recovery. |
| `npm run spec:validate` | 18 proposed/main specification items pass strict validation. |
| `npm run openspec -- validate --archived --no-interactive` | No archived changes; active acceptance tasks remain open. |

Integration preserves bounded date navigation, stable reading refreshes, pending-entry insights choices, independent notes revisions, lost-reply recovery, formatted-word search and the year-10000 weekly query. Restore copies retain distinct source/storage errors while refusing non-regular inputs and enforcing size bounds.

## Earlier development audit

The sections below record the November 24 implementation audit and its original worktree layout. The current layout and combined verification above supersede that layout; the recorded earlier test runs and manual acceptance limits remain historical evidence.

Audited on November 24, 2026. This records the development branch, not a published release or a completed OpenSpec archive.

### Working copies

These directories are Git worktrees of the same repository, sharing committed history but keeping separate branches and working files:

| Directory | Branch | Observed state |
|---|---|---|
| `through-the-days` | `feat/offline-journal` | Original journal/reading working files retained unchanged. |
| `through-the-days-milestone-1` | `feat/milestone-1` | Isolated journal scope merged into main through [PR #4](https://github.com/speillet/through-the-days/pull/4), native implementation `c4c0343`. |
| `through-the-days-reading` | `feat/reading-and-reviews` | Active milestone-2 implementation based on PR #4, including its native recovery, managed erasure and quit-safety corrections. |

Milestone 1 has separate native-fix, browser-isolation, specification and quit-regression commits. Reading changes follow that base; the original worktree is not overwritten. A local Git stash preserves the pre-integration reading snapshot as an additional recovery point.

### Implementation

| Milestone | Present in this branch | Remaining before completion |
|---|---|---|
| 1: offline journal | Tauri/React application, SQLite journal authority, independent Morning/Evening entries, optional check-in, editor and autosave, civil dates, writing depths, Gentle view, Trash, encrypted daily backups and restore, startup recovery. | Native manual acceptance, remaining privacy/integration evidence, and final specification reconciliation. |
| 2: reading and reviews | Calendar, My Journal search and filters, complete scrolling Book View, per-slot 7/14/30-day timelines, Trends, weekly notes and optional local summaries, The Path So Far with private milestones and source navigation. Reading records are included in schema-3 migrations and encrypted backup/restore. Cross-view edits, filters, privacy and return context have automated coverage; native authored-record recovery passes. | Manual native accessibility and physical input acceptance (task 5.1). The change remains active. |
| 3 and later | Planning artifacts only for CBT, optional AI, tags, goals, source-backed exploration, ChatGPT imports, portability, and wider distribution. | Implementation. Their navigation items remain unavailable. |

Saved scored drafts contribute to metrics with explicit observation and day coverage (D-010). Each metric reports its own distinct scored dates: mood n=3 across two dates does not imply that a single pride observation covers both dates. Morning/Evening markers remain separate, numeric 5 is neutral, and emotion labels stay independent (D-011). Book View renders one whole entry per page, with selectable scrolling text and retained position (D-012).

Weekly summaries are deterministic local text. No chatbot, model adapter, or remote request is implemented. Authored notes and milestones remain separate from generated summaries.

Weekly note saves and summary revisions are serialised per week. Editing and navigation during generation preserve the latest notes; a failed summary still permits saving current and subsequent edits. A source-list failure has a retry state instead of an empty-week message.

Book View retains its source selection without replacing the parent's filters. Timeline and weekly selections retain insight eligibility; original Calendar/Book reading still exposes the person's own records. Custom timeline dates are independent of My Journal dates. Gentle view suspends hidden numeric filters while preserving the saved choices, and an excluded win cannot affect insight win filters or denominators.

### Verification performed

All checks use synthetic data. The audit ran against the reading implementation in `through-the-days-reading`; its backend, views and verification are kept in separate commits.

| Command | Actual result |
|---|---|
| `npm run check` | TypeScript passes. |
| `npm test` | 435 tests pass across 39 files. |
| `CI=true npm test -- --maxWorkers=2 --testTimeout=15000` | The same 435 tests pass with the CI resource limits. |
| `TTD_E2E_PORT=1435 npm run test:e2e -- --workers=2` | 70 tests pass across WebKit and Chromium, using a separate server to avoid another worktree's preview. |
| `cargo test --workspace --locked -- --test-threads=2` | 152 Rust tests pass. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passes. |
| `npm run build` | Frontend build passes; Vite reports a large-chunk advisory. |
| `npm run tauri --workspace @through-the-days/desktop -- build --debug --bundles app` | macOS debug application bundle builds. |
| `npm run smoke:native` | Five native launches pass: write/save; recover exact text and scores; recover on French system-language settings with English UI; Calendar/Book/reports, weekly notes and private milestones; recover authored reading records after restart. |

The native smoke runner creates and removes a temporary development journal. It does not access a personal journal. Its scenarios exercise Tauri/SQLite writing and reading recovery, but do not establish VoiceOver usability, physical trackpad interaction or a disabled-network Mac.

All ten implementation slices have evidence. A separate manual native acceptance task stays unchecked (10/11 tasks complete). Coverage includes 200-paragraph rendered text, selection and scroll retention, keyboard and horizontal-wheel navigation, Unicode search invalidation, late-query rejection, cross-view edits and denominators, 7/30/90-day/year/custom timeline context, Gentle-view combinations, source/win permissions, weekly-note retry/restart, summary staleness, milestones, and encrypted backup/restore of authored reading data. Accessibility scans found no serious or critical violations on the six reading views in both appearances; they do not establish VoiceOver usability.

Local command logs are kept in the ignored `.reference/verification/` directory. Reproducible tests live in `apps/desktop/e2e/reading*.spec.ts`, `apps/desktop/src/features/reading/Reading*.test.tsx`, `crates/journal-core/tests/reading.rs`, `apps/desktop/native-smoke/`, and the existing journal/native suites.

The first PR #5 interface run reached the default five-second timeout in three multi-step check-in/Gentle-view tests; 432 tests passed and no assertion failure was reported. A follow-up showed that nested npm scripts consumed the new CLI options, so the root test script now explicitly forwards them. CI runs at most two Vitest workers with a bounded 15-second test timeout; its invoked Vitest command is checked in the log. The same assertions, synthetic data and real autosave waits remain in place. This changes verification scheduling only, with no application or product-requirement change.

Independent standards and specification reviews were repeated after corrections. The notes/summary revision race, false empty-week error state and duplicated source-eligibility logic were addressed; neither review reports a remaining concrete finding. This does not replace the outstanding native manual checks.

### Open acceptance and delivery work

- Keep the original worktree intact. Its native cleanup is integrated through the milestone-1 base; neither this branch nor PR #4 includes the original worktree's uncommitted files indiscriminately.
- Complete the original milestones' unchecked acceptance tasks. The [native checklist](../openspec/changes/confirm-native-macos-checks/tasks.md) tracks VoiceOver, real-key navigation, full screen, dialogs/Keychain, networking disabled, and an actual exFAT backup drive. These checks have not been performed by this audit.
- Review native termination behaviour: window close and the app's quit flow flush pending work; macOS termination paths outside that flow remain a documented platform limitation in [technical design](technical-design.md).
- Four verified milestone-1 capabilities and five verified reading capabilities are synchronised in `openspec/specs/`. Both changes remain active and archives remain empty. Exercise/experiment Weekly Review integration is an unchecked milestone-3 task, not delivered reading functionality.
- PR #4 is merged into main after all four GitHub checks passed. The reading branch includes that main merge. Its separate PR must retain the manual acceptance limits and follow the [PR specification checklist](specification-workflow.md#pull-request-completion); a PR merge does not complete the native checks or archive a milestone.

Use the [roadmap](roadmap.md) for intended order and the [acceptance map](acceptance-coverage.md) for requirement ownership. Source code, passing tests, and remaining checks are deliberately recorded separately.
