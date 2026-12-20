# Tasks for source-backed insights

Status: D-040 selected local Looking Back first (tasks 1.1–1.3).
The question continuation verifies tasks 2.1, 2.3 and 2.4. Task 2.2 remains
unchecked: its independent eight-case real-model evaluation needs a development
credential. D-041 authorises local Personal Patterns (tasks 3.1 and 3.3);
D-042 completes local retrieval of saved accepted associations in task 3.2; embeddings remain a separate optional extension.

## 1. Source-scoped retrieval

- [x] 1.1 Specify offset/normalisation, source-revision checks, query bounds, and minimum-evidence behavior; verify the documented contract against synthetic exact, multilingual, and unsupported-source examples.
- [x] 1.2 Extend the existing local search interface with dated verified snippets and coverage, not a separate index authority; verify correct source navigation, absent-evidence fallback, and no hidden or trashed source retrieval.
- [x] 1.3 Add explicitly pinned local memories; verify title editing, hiding/removal, source-change invalidation, protected recovery, and deletion of a card without changing its original journal. Include retrieval slice tests and documentation.

## 2. Read-only questions

- [x] 2.1 Build Ask My Journal over that verified result set with scope, dated evidence, coverage, limitations, and version metadata; verify no unsupported quote/date/source is accepted and review summaries do not inflate observation counts.
- [ ] 2.2 Reuse the existing optional model boundary; verify English output, prompt-injection isolation, per-request consent, metadata-only default retention, and local fallback. Run the shared stance cases on questions/interpretations to verify respectful correction and qualified disagreement without blind approval or arbitrary contradiction.
- [x] 2.3 Invalidate saved answers after source changes and remove excluded/deleted derived excerpts; verify journal text, scores, goals, wins, and authored review notes remain unchanged. Include question slice tests and documentation.
- [x] 2.4 Deliver individual generated-interpretation rejection/hiding independently of pins, source visibility and Gentle view; verify dismissed wording cannot become an endorsed belief or saved win. This original requirement follows optional wording under D-040 and is not discharged by the local slice producing no interpretations.

## 3. Descriptive personal patterns

- [x] 3.1 Reuse canonical score/action/keyword/goal calculations with explicit ranges, sample sizes, confounding, and method versions; verify unequal writing volumes, missing outcomes, sparse data, and no causal/diagnostic claims.
- [x] 3.2 Add optional local semantic retrieval only after deterministic retrieval works; reuse saved accepted topic associations and verify derivative-only storage, per-source visibility, distinct versioned rescans and independent removal of semantic derivatives. No embeddings are introduced; any future embedding adapter must be independently removable under its own change.
- [x] 3.3 Verify the combined views honor Gentle view and hidden counters/metrics and cannot produce a write or external action from a journal instruction. Record integration evidence after each slice's own tests and documentation.

## Workflow follow-up

- Local slice evidence: docs/looking-back.md, core memory and recovery tests,
  native state safety recovery, App/adapter tests, ten compiled browser cases,
  debug app build and seventeen isolated native smoke launches.
- Question evidence: docs/ask-my-journal.md, seven public core cases, native
  provider/state and adapter tests, App journeys, fourteen new compiled browser
  cases and nineteen isolated native launches. The evaluation gate remains closed
  without a real passing batch; deterministic fixtures cannot approve the model.
- PR reconciliation: personal-memory remains delivered; journal-questions syncs
  conditional gated behavior and owns individual interpretation feedback, moved
  from the still-proposed memory requirement. Local Personal Patterns syncs only
  verified deterministic comparisons, current methods and display privacy;
  versioned semantic runs are reused by the D-042 reviewed-topic retrieval.
  Final publishing runs the managed UI guard and all required GitHub checks.

- Local comparison evidence: docs/personal-patterns.md, nine public core SQLite
  cases, adapter/App cases, fourteen compiled browser cases and twenty isolated
  native launches. Full Rust workspace: 648 passed, six live-only ignored;
  strict Clippy and debug app signing pass. No schema change or provider request.

- Archive after the implemented scope and verified scenarios match this proposal.
- Revisit any additional imported-source or model support as explicit later work.

- Reviewed-topic evidence: docs/reviewed-topic-retrieval.md, six public SQLite cases, adapter/App/privacy tests, fourteen new compiled browser cases and the additional isolated native recall scenario. Full Rust workspace: 654 passed, six live-only ignored. No migration, paid request or new embedding store. Main personal-memory adds the local retrieval requirement; personal-patterns reconciles consumption of existing versioned semantic runs. Task 2.2 remains unchecked.
