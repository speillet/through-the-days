# Tasks for source-backed insights

Status: D-040 selects the first local Looking Back slice (tasks 1.1–1.3).
Questions, generated interpretations and comparisons follow in separate milestones.
Keep their tasks unchecked; interpretation feedback follows the wording it controls.

## 1. Source-scoped retrieval

- [x] 1.1 Specify offset/normalisation, source-revision checks, query bounds, and minimum-evidence behavior; verify the documented contract against synthetic exact, multilingual, and unsupported-source examples.
- [x] 1.2 Extend the existing local search interface with dated verified snippets and coverage, not a separate index authority; verify correct source navigation, absent-evidence fallback, and no hidden or trashed source retrieval.
- [x] 1.3 Add explicitly pinned local memories; verify title editing, hiding/removal, source-change invalidation, protected recovery, and deletion of a card without changing its original journal. Include retrieval slice tests and documentation.

## 2. Read-only questions

- [ ] 2.1 Build Ask My Journal over that verified result set with scope, dated evidence, coverage, limitations, and version metadata; verify no unsupported quote/date/source is accepted and review summaries do not inflate observation counts.
- [ ] 2.2 Reuse the existing optional model boundary; verify English output, prompt-injection isolation, per-request consent, metadata-only default retention, and local fallback. Run the shared stance cases on questions/interpretations to verify respectful correction and qualified disagreement without blind approval or arbitrary contradiction.
- [ ] 2.3 Invalidate saved answers after source changes and remove excluded/deleted derived excerpts; verify journal text, scores, goals, wins, and authored review notes remain unchanged. Include question slice tests and documentation.
- [ ] 2.4 Deliver individual generated-interpretation rejection/hiding independently of pins, source visibility and Gentle view; verify dismissed wording cannot become an endorsed belief or saved win. This original requirement follows optional wording under D-040 and is not discharged by the local slice producing no interpretations.

## 3. Descriptive personal patterns

- [ ] 3.1 Reuse canonical score/action/keyword/goal calculations with explicit ranges, sample sizes, confounding, and method versions; verify unequal writing volumes, missing outcomes, sparse data, and no causal/diagnostic claims.
- [ ] 3.2 Add optional local semantic retrieval only after deterministic retrieval works; verify derivative-only storage, per-source visibility, versioned rescanning, and independent removal of private embeddings.
- [ ] 3.3 Verify the combined views honor Gentle view and hidden counters/metrics and cannot produce a write or external action from a journal instruction. Record integration evidence after each slice's own tests and documentation.

## Workflow follow-up

- Local slice evidence: docs/looking-back.md, core memory and recovery tests,
  native state safety recovery, App/adapter tests, ten compiled browser cases,
  debug app build and seventeen isolated native smoke launches.
- PR reconciliation: four verified personal-memory requirements are synced to
  main; interpretation feedback and both future capabilities remain proposed.
  Final publishing runs the managed UI guard and all required GitHub checks.

- Archive after the implemented scope and verified scenarios match this proposal.
- Revisit any additional imported-source or model support as explicit later work.
