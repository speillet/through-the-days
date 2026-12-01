# Journal-led CBT practice

## Why

The previous CBT flow started with a blank worksheet and offers AI help on one answer. The person instead wants selected Morning/Evening journal inputs to lead to tentative, evidence-linked thinking-cycle hypotheses, personally chosen exercises, and practice across several days.

## What Changes

- Add user-requested analysis of the current saved entry or explicitly selected text fields across a chosen period, with an exact preview and fresh consent before every send.
- Offer at most two tentative hypotheses, with dated original-language evidence, missing information and relevant counterexamples. A difficult feeling, supported concern or personal preference does not itself constitute an unhelpful pattern.
- Let the person correct or reject a hypothesis before choosing a thought record, small-action or problem-solving exercise with a short, source-grounded explanation.
- Create a flexible practice path only after explicit acceptance: retain the selected AI contribution separately, reuse existing worksheets/plans for dated attempts, and allow pause, later review and further attempts offline.
- Keep current one-answer assistance and manual exercises available. Multi-source consent is a narrow exception to D-020 for this new analysis surface, not a wider context grant for corrections or other assistants.

## Capabilities

### New Capabilities

- `cbt-journal-analysis`: Selected journal inputs, exact remote consent, evidence-checked thinking-cycle hypotheses and bounded exercise recommendations, including freshness and retention.
- `cbt-practice-paths`: Person-approved reflection targets with separate dated attempts, flexible review, offline lifecycle and neutral longitudinal records.

### Modified Capabilities

- `cbt-worksheets`: Optional practice-path associations for existing worksheets and action plans, without changing their authorship, outcomes or counting rules.
- `ai-providers`: Separate evaluation gates for journal analysis and existing one-answer CBT assistance, reusing the OpenAI connection and metadata-only boundary.

## Impact

**Priority:** phase 3b, the next CBT development change before phase 4. It complements `add-cbt-companion` rather than rewriting the evidence for its delivered slices or closing its pending native acceptance.

**Dependencies:** saved entries from `build-offline-journal`; manual worksheets/plans and review projections from `add-cbt-companion`; the shared `llm-assistance` policy and native provider connection from `add-ai-providers-and-corrections`. It does not depend on the P2 `add-source-backed-insights` or extended exercise library.

**Affected areas:** journal-core source selection and revision validation, additive practice persistence and protected backup/restore; native AI request/evaluation commands; Today/CBT navigation, source-selection/consent/review interfaces, preview authority and existing derived-view freshness. The journal remains authoritative.

**Confirmed:** D-023–D-025 record the 30 November clarification: journal-led input, analysis on request, and flexible dated practice with optional review. D-008, D-013–D-015 and D-018–D-022 remain applicable. Relevant product reference: README_THROUGH_THE_DAYS.md §§18.1–18.8.

**Verified engineering implementation:** an explicit source manifest with revisions; a small bounded OpenAI analysis contract evaluated independently; a practice container linking existing records rather than a second experiment store. The implemented bounds, passage-selection contract and transactions are documented in design.md and remain distinct from user choices.

**Non-goals:** diagnosis, inferred motives as facts, prescribed treatment/duration, guaranteed improvement, whole-journal background scanning, embeddings, automatic uploading or rewriting, arbitrary generated assignments, new providers, counters, P2 statistical patterns and automatic reassurance loops.

**Open decisions:** none blocking this defined scope after the two user answers. Software evidence, including the independent 15-case live synthetic matrix, is recorded in docs/cbt-journal-practice.md. Native manual acceptance remains open and this change is not archived; specifications alone do not prove product behavior.
