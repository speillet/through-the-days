# Development roadmap

Main contains milestones 1–2, the CBT companion and journal-led CBT/ACT, with passing automated checks. The original journal, reading and CBT changes retain incomplete native acceptance; the separate providers/corrections change retains its own unfinished scope. See [development status](development-status.md) for actual evidence and remaining work; the unchecked original tasks still gate milestone completion. Later milestones describe future work; dates are not implied.

## Status on December 18, 2026

| Phase | Delivered software | Remaining work |
| --- | --- | --- |
| 0–2 | Offline journal, 72 emotions, reading/search, timelines, Weekly Review, encrypted backup/recovery | Original physical Mac/VoiceOver/offline-drive acceptance; implementation does not close it |
| 3 / 3a | Offline thought records/experiments, evaluated CBT assistance, provider boundary and gated Today/Weekly-note/thought-record-answer correction workflows | Shared interpreting-assistant closure, correction-model live evaluation and further correction providers remain open |
| 3b / 3c | Requested journal-led CBT/ACT, flexible dated attempts and four offline ACT templates | Original manual native acceptance; no background scan or inferred success |
| 4 | Local manual tags, lexical counts/families and independent goals | The additional trends row remains unchecked; imported-source acceptance waits for phase 5 |
| 4.1 | Looking Back, pinned memories, local Personal Patterns, evaluated semantic topics, accepted-topic retrieval and extended offline CBT library | Ask My Journal's independent live evaluation (source-backed insights: 9/10), semantic native acceptance; embeddings are a separate optional extension |
| Terminal | Shared journal/ownership, writing/check-in/reading and backup in `diary` | Terminal.app/iTerm2 manual acceptance and final spec closure |
| 5 | Planning artifacts | Supported ChatGPT export formats/sizes (O-008), then import and auditable cross-source analysis |
| 6 | Existing local encrypted protection, advanced to phase 1 | Distribution targets/signing (O-007), selected private round trips (O-011), approved Hugo aggregates |

The current product continuation completes **3a task 3.3: seven-stage thought-record answer corrections** (9/13 provider/correction tasks), using the existing evaluation gate. It does not activate a model, complete phase 3a, or advance phases 5–6. D-044 resolves O-005: mechanical corrections only, with local human-support resources opened on request. The two recent DDD refactors improve Practice ownership without constituting another product milestone. See [development status](development-status.md) for actual checks and [thought-record correction use](worksheet-answer-corrections.md) for scope.

December 19 continuation: task 4.1 has a native OpenAI correction adapter prepared for draft review. Its production correction-model list stays empty; renderer/IPC integration, correction model selection and independent evaluation remain unfinished. The task count stays at 9/13. See [working status](development-status.md).

Original section numbering is retained for source references.

## 13. Prioritised development roadmap

### Phase 0 — macOS UX prototype

- [x] Initialise **Tauri 2 + React + TypeScript + Vite**.
- [x] Build the original design system inspired by How We Feel principles, with sidebar, themes and accessible navigation.
- [x] Prototype **Today** and the **short pre-writing check-in**: mood/energy, actions, pride `1..10`, editor and synthetic test records.
- [ ] Complete native keyboard entry, macOS reading, dark mode, small-window and **Skip** acceptance. Automated checks pass; VoiceOver and real-key native checks remain in the confirm-native-macos-checks checklist.
- [x] Verify **all UI strings and emotion labels are English**, including accessibility and empty states.

**Acceptance:** A macOS app opens with a complete clickable flow using fictional data.

### Phase 1 — Journal and daily reflection (first usable MVP)

- [x] SQLite, migrations, drafts and reliable autosave.
- [x] Create/edit at most two entries per date (Morning/Evening), with distinct mood/energy and free text.
- [x] Save activities, optional pride/progress `1..10`, approved small-win items, optional learning/helped answers, difficulties and a next small step.
- [x] Allow skipping reflection, switching writing depths without data loss, filling fields later, and selecting Gentle view.
- [x] Deliver 30-day trash, portable encrypted daily backups with next-launch catch-up, and tested restore before real personal use.
- [x] Test integrity, dates, app restarts and the **English-only interface**.

**Acceptance:** Journal text and check-in answers are exactly restored after restart without internet access; nothing is uploaded.

### Phase 2 — Calendar, book reader and progress timeline

- [x] Calendar markers for both entries and optional pride/achievement markers.
- [x] Book view with one complete scrolling entry per page, light/dark themes and keyboard navigation (D-012).
- [x] **7/14/30-day timeline below each entry**, navigable by date with explicit missing-data gaps.
- [x] Local full-text search and filters.
- [x] Deterministic Weekly Review and The Path So Far with available layers, private milestones, source links and freshness; later-layer capabilities remain deferred.

The implementation slices and automated/native smoke checks pass. Manual native accessibility and physical-input acceptance remain open; see [development status](development-status.md). Worksheet counts and experiment outcomes extend Weekly Review in phase 3.

**Acceptance:** Today, Calendar and Book View show the same saved data; selecting a timeline date opens the correct day.

### Phase 3 — Deterministic CBT, then optional AI

- [x] Seven-step **thought record** available without AI and saved after each step.
- [x] Extend behavioural activation/action plans into optional experiments: prediction, feasible step, optional single review reminder, observed outcome and lesson. No AI is necessary.
- [ ] Optional AI through providers the person connects with their own API key, kept in Keychain: Claude first, then OpenAI, then OpenRouter, each with a tested model chosen in Settings (D-018). No local model.
- [ ] Requested spelling, grammar and punctuation corrections in Today's writing, Weekly Review notes and worksheet answers; the person accepts or rejects each correction (D-019).
- [x] CBT suggestions through the same providers: versioned prompts, schema-validated JSON, guardrails against diagnosis and reassurance loops.
- [x] Every request only with **per-request consent** and an exact preview of what is transmitted.
- [x] Test with synthetic material, including high-distress and repetitive-rumination scenarios.
- [x] Validate **English CBT questions and English LLM responses**; corrected text keeps its own language.

The CBT companion includes Weekly Review counts/outcomes and its optional timeline layer. Its remaining native manual acceptance is tracked in task 5.1. All three mechanical correction-surface workflows are implemented and verified with synthetic providers. The separate provider/corrections change 3a still retains shared interpreting-assistant closure, live correction evaluation and OpenAI/OpenRouter correction adapters; completed CBT work does not close those tasks.

**Acceptance:** Worksheets and writing work offline without a provider; the LLM never rewrites journal entries or changes scores automatically, and a correction changes text only when the person accepts it.

### Phase 3b — Journal-led CBT and flexible practice (development preview)

The 30 November clarification (D-023–D-025) is implemented and software-verified on main; manual native checks remain open. The journal-led flow is distinct from the original one-answer worksheet suggestions.

- [x] Analyse the current saved Morning/Evening writing or individually selected journal inputs over several days, on request and with exact per-send consent.
- [x] Present at most two tentative thinking-cycle hypotheses with verified dated quotes, counterexamples and missing information, then let the person correct or reject them and choose a relevant delivered exercise.
- [x] Save an explicitly approved practice path linking separate dated worksheets/small-action attempts, optional review, observations and lessons; retain prior attempts rather than overwriting them.
- [x] Deliver offline continuation, source-deletion freshness, protected recovery and a separately evaluated small-model analysis gate.

**Acceptance:** A fictional journal selection leads to a corrigible hypothesis and accepted exercise; another dated attempt preserves the first outcome and reopens offline. No background scan, fabricated recurrence, prescribed duration or automatically inferred success occurs. See [the proposal and acceptance tasks](../openspec/changes/add-journal-led-cbt-practice/proposal.md). This scope is independent of P2 statistical patterns and does not discharge earlier native acceptance.

### Check-in follow-up — Expanded emotions (software delivered)

D-029 is implemented in [expand-emotion-vocabulary](../openspec/changes/archive/2026-12-03-expand-emotion-vocabulary/proposal.md): 72 words, the original compact overview, local search and 18-word family focus with stable shapes. Schema 6 introduced the vocabulary v2 reader barrier and verified encrypted pre-upgrade backups from schemas 1–5. ACT introduced schema 7 while preserving that catalogue and compatibility protection; the current build writes/restores schema 14 after the later delivered capabilities. The actual prior reader/recovery probes verify refusal and backup-based rollback. See [software evidence and usage](emotion-vocabulary.md) and [the accepted reader-version decision](adr/0005-gate-expanded-records-with-a-reader-version.md). Original physical native acceptance remains open.

### Phase 3c — Journal-led ACT and offline practice (software delivered)

D-030 and D-031 are implemented in [journal-led ACT and offline reflections](act-practices.md): four approved original versioned templates, selected-source analysis with CBT/ACT/explicit Both, exact fresh consent, corrigible evidence and a separately evaluated ACT assistance gate. All four manual templates work offline without a key. The seven-answer thought record keeps its original meaning; separate guided records preserve ACT answers and personally authored values.

Flexible paths keep distinct dated typed attempts and optional review. Creating an ACT-origin action requires editable preview and explicit confirmation, then reuses the existing plan/outcome authority. Weekly Review and the optional timeline use appropriately labelled ACT sources with the existing permission rules and no inferred action, win or value achievement. [ADR 0006](adr/0006-keep-act-guided-exercises-distinct-from-legacy-thought-records.md) records the storage trade-off.

ACT introduced schema 7 after the emotion schema-6 barrier, with verified encrypted pre-upgrade backup for supported schemas 1–6. Later capabilities advance the current build to schema 14, which is also the normal current-build restore schema. Backup envelope version 1 and vocabulary version 2 stay unchanged. Software verification and older-reader recovery evidence are in the ACT delivery document; original physical native acceptance remains open. The independently delivered P2 library (D-043) references the immutable `act.values-action.v1` definition without duplicating it or reopening its approved content.

### Front-end follow-up — Terminal journal (implemented; manual acceptance pending)

D-032–D-037 add `diary`, a full-screen terminal interface for the same journal, used while the desktop app is closed. [add-terminal-journal](../openspec/changes/add-terminal-journal/proposal.md) covers:
- light-Markdown writing that saves only through an exact document round trip;
- the complete check-in;
- reading by date, recent entries, the calendar, search and the weekly review with its notes;
- the encrypted daily backup at quit.

It uses no AI and refuses instead of creating, upgrading or restoring a journal.

Implemented in this order, each step with automated tests (tasks 1–7):
1. Move the desktop's data-folder, ownership and backup-Keychain code into a shared crate, without behavior change.
2. Deliver a read-only `diary` with refusals in both directions.
3. Add the Markdown round trip, then writing, the check-in, reading and backup.

Remaining: the manual acceptance in Terminal.app and iTerm2 ([docs/terminal-acceptance.md](terminal-acceptance.md), task 8.1), then syncing the verified requirements into the main specs and archiving the change (task 8.2).

It depends only on the delivered journal, reading views, ownership and backup format, and it does not close any milestone's native acceptance. See [ADR 0007](adr/0007-add-a-terminal-front-end-that-owns-the-data-folder-exclusively.md) and [ADR 0008](adr/0008-edit-terminal-writing-as-markdown-only-through-an-exact-round-trip.md).

### Phase 4 — Tags, keywords and goal counters

- [x] Manual entry/date tags, aliases, favourites, autocomplete, rename/merge and reading filters (task 1.1; [usage and evidence](manual-tags.md)).
- [x] Local word-rule suggestion approval with retained explanation and origin.
- [x] Local selected-term analysis: exact matches, approved related forms, distinct days and normalised frequency; 7/30/90-day and calendar/custom ranges ([contract](local-keyword-exploration.md)).
- [ ] Conditional imported-corpus selection after phase 5 delivers import.
- [x] Independent Avoid/Reduce/Build goals, per-surface visibility, retained history/milestones and explicitly confirmed lapses ([usage and evidence](independent-goals.md)).
- [ ] Non-judgmental pride, activity and multiple-indicator trends.

**Acceptance:** Counts match synthetic fixtures, time-zone changes do not corrupt counters, no automatic reset is triggered by text.

Semantic AI topics follow local phase 4 in [add-semantic-topic-exploration](../openspec/changes/add-semantic-topic-exploration/proposal.md), as confirmed by D-039.

### Phase 4.1 — Source-backed exploration (P2)

- [x] Local Looking Back with verified dated excerpts, coverage and optional local pinned memories (D-040; [software evidence](looking-back.md)). Generated interpretation feedback follows the independently gated Ask My Journal continuation.
- [ ] Ask My Journal: local scope/source reading, bounded answers, retention and feedback are implemented; independent live model evaluation and activation remain pending. See [software evidence and limits](ask-my-journal.md).
- [x] Local Personal Patterns reusing shared metrics, denominators, current methods and qualified associations (D-041; [software evidence](personal-patterns.md)).
- [x] Local retrieval of previously accepted topic associations, preserving distinct versioned analysis metadata and source permissions (D-042; [software evidence](reviewed-topic-retrieval.md)). Embeddings and semantic score comparisons remain separate extensions.
- [x] Expanded offline CBT library: two reviewed versioned reflections, existing behavioural experiment and canonical ACT values/action reuse (D-043; [software evidence](cbt-exercise-library.md)).
- [ ] Keep embeddings/model wording optional; verify source invalidation, untrusted-content handling, and per-request remote consent.

**Acceptance:** Every quote resolves to an authorised saved revision or the app reports insufficient evidence. No query changes a journal, score, goal event, win, or experiment. This phase is not a prerequisite for the first usable journal.

### Phase 5 — Optional ChatGPT analysis

- [ ] Official ZIP/JSON import, deduplication and provenance.
- [ ] Versioned classification of countdown requests, rumination mentions, topics, decisions and reported actions.
- [ ] Cross-source analysis with **journal versus ChatGPT clearly separated**.
- [ ] Incremental synchronisation only through an authorised, genuinely accessible data source.
- [ ] ChatGPT-derived user text retains its source language while **all app-generated reports remain in English**.

### Phase 6 — Mac distribution and Hugo

- [ ] Wider `.app` / `.dmg` distribution, supported-platform verification and signature/notarisation as needed. Personal launch and encrypted backup/restore are already required in phase 1.
- [ ] Selected private Markdown/JSON/PDF/CSV portability, versioned identity-preserving JSON import and conflict-safe repeated round trips.
- [ ] **Manual, approved** export of selected aggregate data to Hugo; never export private prose by default.
- [ ] Document methodological limitations and technical permissions in English.

**Top priority:** complete phases 0–2 before substantial ChatGPT analytics work. Never make the journal depend on LLM or ChatGPT API availability.

---
## OpenSpec change ownership

| Order | Change | Scope |
|---|---|---|
| 1 | [build-offline-journal](../openspec/changes/build-offline-journal/proposal.md) (implemented; acceptance open) | Phases 0–1: writing, check-in, durable storage, trash, backup and restore before real use |
| 1a | [confirm-native-macos-checks](../openspec/changes/confirm-native-macos-checks/proposal.md) | Manual native checks of milestone 1: VoiceOver, real-key keyboard navigation, full screen, native dialogs and Keychain, offline launch, exFAT drive, sleep past midnight |
| 2 | [add-journal-reading](../openspec/changes/add-journal-reading/proposal.md) (implemented; acceptance open) | Phase 2: calendar, book, timeline, local search, Weekly Review and The Path So Far |
| 3 | [add-cbt-companion](../openspec/changes/add-cbt-companion/proposal.md) | Phase 3: manual worksheets and experiments, then CBT suggestions through 3a's providers; extended templates are P2 |
| 3a | [add-ai-providers-and-corrections](../openspec/changes/add-ai-providers-and-corrections/proposal.md) | Phase 3: providers with the person's own key, the shared llm-assistance policy and writing corrections; can ship before CBT suggestions |
| 3b | [add-journal-led-cbt-practice](../openspec/changes/add-journal-led-cbt-practice/proposal.md) (software delivered; native acceptance open) | Journal-input analysis on request, evidence-linked hypotheses and flexible dated practice using existing exercises; verified software; manual native checks remain open |
| 3b.1 | [expand-emotion-vocabulary](../openspec/changes/archive/2026-12-03-expand-emotion-vocabulary/proposal.md) (software delivered) | Additive 72-word catalogue, compact overview, local search and family focus, with explicit reader compatibility before ACT |
| 3c | [add-act-practices](act-practices.md) (software delivered) | Journal-led ACT and four offline versioned reflections, flexible attempts, explicit existing plans, protected schema 7 and an evaluated assistance gate; original native acceptance remains open |
| T | [add-terminal-journal](../openspec/changes/add-terminal-journal/proposal.md) (implemented; manual acceptance pending) | Full-screen `diary` terminal front end for the same journal, one program at a time: writing, check-in, reading and backup without AI |
| 4 | [add-personal-exploration](../openspec/changes/add-personal-exploration/proposal.md) | Phase 4: tags, keyword statistics, independent goals |
| 4.1a | [add-source-backed-insights](../openspec/changes/add-source-backed-insights/proposal.md) | P2: Looking Back, Ask My Journal, descriptive Personal Patterns |
| 4.1b | [expand-cbt-exercise-library](../openspec/changes/archive/2026-12-17-expand-cbt-exercise-library/proposal.md) | P2: reviewed offline templates delivered and independently archived; original phase-3 acceptance remains open |
| 5 | [add-chatgpt-analytics](../openspec/changes/add-chatgpt-analytics/proposal.md) | Phase 5: manual import and auditable analytics |
| 6 | [ship-macos-and-approved-exports](../openspec/changes/ship-macos-and-approved-exports/proposal.md) | Phase 6: wider distribution, private portability and separately approved Hugo aggregates |

Backup and restore have been advanced from phase 6 by the user's explicit decision. Initial personal launch remains in milestone 1; wider distribution remains later. Later changes are planning drafts, and their detailed choices are reopened when that milestone is approached.

The [appendix integration assessment](appendix-integration.md) records what is new, reused, deferred, or rejected. The original appendix is a historical proposal; the detailed product reference and OpenSpec use the consolidated behavior. Proposed SQL is conceptual, not executable migration code.
