# Domain boundaries and agent scope

## Purpose

Through the Days keeps one local journal authority with two native programs: the accessible desktop shell and the `diary` terminal interface. The internal boundaries below make that system easier to verify and delegate without introducing separate services or databases. Both programs share `journal-host` for paths, restore coordination, the exclusive data-folder lock and the backup Keychain item.

## Contexts

| Context | Authority | Owns |
|---|---|---|
| Journal | `journal-core` | Entry identity, date/slot, writing, check-in, emotions, entry trash and journal preferences |
| Reading & Reviews | `journal-core` | Search, reading projections, weekly reviews, notes and milestones |
| Exploration | `journal-core` | Intentional tags/merge identities, local keyword definitions/calculations and projected run metadata; read ports preserve Journal and Reading authority |
| Practice | `journal-core` | CBT worksheets, ACT exercises, action plans, evidence, journal-source selections and practice paths |
| Preservation | `journal-core` + native orchestration | Backup plan, encrypted backup format, registry, restore, migration and erasure |
| AI Assistance | Tauri shell | Consent-bounded requests, provider protocols, model gates, normalization and evaluation |
| Application Host | `journal-host` | Shared application paths, development folder rules, restore marker/replacement, data-folder ownership and backup Keychain item |
| Desktop Platform | Tauri shell + React composition | IPC, windows, desktop diagnostics, startup and flush-before-exit |
| Terminal Platform | `apps/terminal` | Pseudo-terminal rendering, keyboard/input workflows and terminal-specific presentation around the shared journal/host authority |

## Dependency direction

```text
React feature / native command
        |
        v
application service / port
        |
        v
domain model
        |
        v
shared value types
```

Persistence, provider HTTP, Keychain and React are adapters. A domain model may depend on a shared value type or a port, never on an adapter implementation. A domain must not import another domain's storage or table helpers.

The public `Journal` facade and composed `JournalApi` remain as compatibility boundaries across several contexts. New consumers request the narrowest port they need; shrinking either facade is follow-up cleanup only after all consumers have moved.

## Current extraction gates

Before a context becomes a separate package or Rust crate, it must:

1. expose a small stable API;
2. have no dependency on another context's private storage;
3. run a focused synthetic test suite;
4. gain measurable build or agent-context benefit;
5. preserve transaction, backup and consent authorities.

The shared SQLite transaction boundary is not eligible for early physical splitting.

## Practice aggregate models

The December 18, 2026 continuation isolates the authored action-plan/path models and their shared scheduling policy inside `domains/practice/model/`:

| Module | Owns | Excludes |
| --- | --- | --- |
| `model/action_plan.rs` | Plan fields, validation, acknowledged updates, first outcome/reminder times and immutable origins | Source lookup, database writes and path linking |
| `model/path.rs` | Path fields, retained-analysis shape, authored target/provenance, acknowledged updates and first finish time | Source freshness queries, attempts, retry ledgers and database writes |
| `model/schedule.rs` | Civil-time resolution, rejection of ambiguous/nonexistent new times and preservation of unchanged recorded instants | Either aggregate, current time, stored records and database access |
| `action_plans.rs` / `paths.rs` | Public compatibility exports, source resolution, revision admission, transactional writes/history, typed links, retry/lifecycle operations and recovery | Definition of the aggregate's update rules or ownership of another aggregate's review clock |

The existing public `Journal` interface and exported record types stay the caller/test surface. The two orchestration files no longer carry domain aggregate definitions; an update delegates to its aggregate's acknowledged-update policy. Initial source resolution remains in the application authority, after revision admission and before schedule validation, retaining the existing error precedence. The domain model also checks the acknowledged revision. No repository framework or second storage authority is introduced.

| Scoped source file | Before (`5a5ed67`) | After | Responsibility |
| --- | ---: | ---: | --- |
| `practice/action_plans.rs` | 571 | 326 | Plan application/persistence orchestration |
| `practice/paths.rs` | 958 | 777 | Path application/persistence orchestration |
| `practice/model/action_plan.rs` | — | 219 | Action-plan model and invariants |
| `practice/model/path.rs` | — | 200 | Practice-path model and invariants |
| `practice/model/schedule.rs` | — | 49 | Shared scheduling policy |

The benefit is ownership and dependency direction, not fewer total lines. Paths no longer use `CbtActionPlan` to interpret a review time; the domain models import no SQLite, `Journal`, filesystem, provider or shell adapter. The thirteen-case architecture suite includes two new guards enforcing those rules. All nine moved record/enum declarations retain their exact serde attributes and field order. Source layout guidance lives beside the models.

Verification uses existing public SQLite characterization for reminders, typed attempts, immutable provenance, old time-zone rules, frozen payloads, histories, Trash and encrypted recovery, plus a public error-precedence regression. Integrated delivery evidence is recorded in [development status](development-status.md). Product behavior, schema 14, backup envelope, content, IPC/contracts and evaluation gates remain unchanged; rollback is source-only.

### Thought records and guided reflections

The next December 18 continuation, based on `8b6c482` (PR #201), extends that separation to reflections:

| Module | Owns | Excludes |
| --- | --- | --- |
| `model/thought_record.rs` | Seven fixed answers, retained-prompt provenance, validation and acknowledged-update policy | Guided answer keys, source lookup and storage |
| `model/guided.rs` | Versioned keyed answers, immutable template/date/source identity, completion and exact lost-reply update outcomes | Legacy thought records, identity reservation and storage |
| `model/reflection_status.rs` | The unchanged three shared status variants | Either reflection aggregate or storage |
| `model/catalog.rs` | Reviewed immutable CBT/ACT definitions and lookup | Authored records, database or provider access |
| `cbt.rs` / `guided.rs` | Compatibility exports, source admission, opaque identity/deletion rules, transactions, histories, Trash, action links and recovery | Definition of reflection state and update policy |

The fixed seven-answer worksheet and the versioned guided record remain separate models. Both use the shared status directly; guided reflections no longer obtain it through the legacy CBT implementation. The catalogue depends only on the exercise vocabulary and the same compiled-in assets. No generic form engine or second persistence authority is introduced.

| Scoped source file | Before (`8b6c482`) | After | Responsibility |
| --- | ---: | ---: | --- |
| `practice/cbt.rs` | 388 | 245 | Thought-record application/persistence |
| `practice/guided.rs` | 539 | 371 | Guided application/persistence and opaque identities |
| `practice/model/thought_record.rs` | — | 152 | Legacy worksheet state and update invariants |
| `practice/model/guided.rs` | — | 138 | Guided state and retry/update decisions |
| `practice/model/reflection_status.rs` | — | 10 | Independent shared status |
| `practice/model/catalog.rs` | — | 56 | Immutable reviewed registry |

Journal rejects trashed records before model preparation. Legacy revision admission still precedes initial source lookup and final content validation. Guided content and revision decisions still precede identity/source admission. A guided lost-reply acknowledgement returns the saved record without a new history revision; failed initial source checks roll back identity reservation, while permanently deleted identities remain reserved. The public Journal characterization adds these admission boundaries to the existing completion, provenance, history and encrypted recovery coverage.

All eight moved public declarations retain exact fields and serde attributes; template assets, schema 14, prompts and native/TypeScript contracts are unchanged. The fourteen-case architecture suite protects the storage-free models and their independent dependencies. See [development status](development-status.md) for integrated delivery evidence.

## Current internal layout

`journal-core` is grouped without changing its public facade:

```text
crates/journal-core/src/
  domains/
    journal/
    reading/
    practice/
    exploration/
  persistence/
  preservation/
```

The renderer now composes `JournalApi` from leaf ports. The native renderer adapter is grouped under `api/tauri/` by Journal, Reading, Exploration, Practice, Preservation, AI and Desktop lifecycle command families.
The shared TypeScript contracts live in `packages/journal-contracts`; compatibility shims under `apps/desktop/src/api/` keep existing imports working while consumers move to leaf ports.

Native commands are grouped under `apps/desktop/src-tauri/src/commands/`; `services/` contains application services that receive an already-locked `Core` or `AppState` and never introduce another locking policy.

`crates/journal-host/` is below both native front-ends and above `journal-core` for host concerns only. It does not own journal documents, CBT/ACT records or provider requests. `apps/desktop` and `apps/terminal` must each claim the shared ownership lock before opening, cleaning, restoring or backing up the journal.

The scoped source context after this first extraction is:

| Scope | Source lines |
|---|---:|
| Journal domain | 531 |
| Reading domain | 714 |
| Practice domain | 3,189 |
| Preservation subsystem | 1,435 |
| Renderer ports | 96 |
| Tauri renderer adapters | 319 |

Physical extraction checks are now measured:

| Workspace | Pure source lines | Host file reduction | Remaining authority |
|---|---:|---:|---|
| `backup-format` | 89 | 43 from `recovery.rs` | Encryption, SQLite staging and filesystem publication stay in journal-core |
| `ai-protocol` | 35 | 35 from `http.rs` | HTTPS host policy and provider JSON stay in the Tauri shell |
| `practice-models` | 238 | 253 from the journal Practice vocabulary module | Saved-source citation validation stays in journal-core |

Each extracted crate compiles without Tauri, React, SQLite or a journal connection. The remaining reductions are deliberately small: the goal is an independently loadable contract, not arbitrary line-count splitting.

Practice remains the largest bounded context because worksheets, ACT exercises, action plans and practice paths share persistence/recovery invariants. It should be split further only after repository/service seams prove that those invariants stay atomic; line count alone is not a DDD boundary.

## Context-hotspot baseline

The `reduce-domain-context` change started after the first domain extraction. These were its composition hotspots before the workflow-local extraction:

| Hotspot | Lines before next extraction | Current responsibility |
|---|---:|---|
| `apps/desktop/src/api/memory.ts` | 1,059 | storage envelope, fixture/session state and adapter composition |
| `apps/desktop/src/api/practice-preview.ts` | 705 | sources, snapshot migration, operation identity and Practice adapter composition |
| `apps/desktop/src/features/startup/StartupGate.tsx` | 454 | opening, retry, restore/erase recovery and protected-upgrade workflows |
| `apps/desktop/src/features/reading/PathView.tsx` | 450 | range navigation, query lifecycle, evidence grouping, layers and milestones |
| `apps/desktop/src-tauri/src/ai/mod.rs` | 874 | provider DTOs, state, connection, corrections, CBT, analysis and cancellation |

Together these five composition files contain 3,542 lines and 71 top-level `import`/`use` declarations. The refactor targets workflow ownership and transitive imports; line budgets are guardrails rather than standalone evidence that a boundary is correct.

After the browser memory extraction, `api/memory.ts` is 193 lines and contains only composition, fixture wiring and compatibility error text. Storage/load/commit, validation and mutable session/date/backup state live in local `api/memory/` workflow modules.

The `reduce-domain-context` continuation further reduced the composition hotspots:

| Hotspot | Before | After | Final composition responsibility |
|---|---:|---:|---|
| `api/memory.ts` | 1,059 | 193 | adapter/fixture composition and compatibility errors |
| `api/practice-preview/index.ts` | 705 (`practice-preview.ts`) | 9 | compatibility exports for source, snapshot, attempts and adapter modules |
| `features/startup/StartupGate.tsx` | 454 | 34 | status-to-workflow routing and layout |
| `features/reading/PathView.tsx` | 450 | 232 | query/navigation orchestration and page composition |
| `ai/mod.rs` | 874 | 207 | provider DTO/state construction, exports and shared free helpers |

The moved workflows remain behind their public facades: `createMemoryApi`, `createPracticePreview`, `StartupGate`, `PathView`, `Ai` and all native command names. Architecture guards enforce the 250/200/150/250/250-line composition budgets and reject broad API or storage/Tauri dependencies in the extracted workflow modules.

The complete boundary and hotspot refactor is delivered on `main` in squash commit `c9f450c`, from [PR #156](https://github.com/speillet/through-the-days/pull/156). The refactor keeps the compatibility facades while `journal-core`, `journal-host`, the desktop shell and the terminal journal remain distinct authorities. The completed planning records are archived as [establish-domain-boundaries](../openspec/changes/archive/2026-12-10-establish-domain-boundaries/tasks.md) and [reduce-domain-context](../openspec/changes/archive/2026-12-10-reduce-domain-context/tasks.md), with all 43 tasks complete.

## Baseline before refactoring

The initial source baseline is intentionally recorded so later extractions can be compared with it:

- `journal-core`: 20 flat source modules, with the public `Journal` facade implemented across entry, reading, practice and preservation modules.
- Largest coupled Rust modules: `state/tests.rs` (3,597 lines), `ai/tests.rs` (1,149), `commands.rs` (1,004), `cbt_practice.rs` (958), `recovery.rs` (894), and `ai/mod.rs` (874).
- Frontend: 201 TypeScript/TSX files; the largest adapter is `api/memory.ts` (1,226 lines), while `JournalApi` composes journal, reading, backup, AI, CBT and ACT operation families.
- Existing feature folders already approximate Journal, Reading, Practice, Preservation, Settings and Desktop lifecycle contexts, so the first migration is a contract split rather than a folder-wide move.

The executable baseline currently guards renderer domain modules and leaf contracts against React, Tauri, state, feature UI and concrete transport dependencies. It also guards the pure Rust model, emotion and hypothesis kernels against SQLite/persistence imports.

## Agent handoff

Each stable context should include:

- a local `AGENTS.md` with scope and exclusions;
- its public facade and owned invariants;
- forbidden dependency directions;
- the shortest validation command;
- the relevant OpenSpec capability/specification links;
- synthetic fixtures rather than personal data.

Start with the domain-local instructions, then load only directly consumed ports when the task crosses a boundary.
