# Add source-backed personal insights

## Why

A person should be able to find dated evidence in their own writing and ask exploratory questions without fabricated memories or causal claims. The appendix adds a coherent P2 exploration layer beyond the existing calendar, weekly reviews, keyword counts, and mini timeline.

## What Changes

- Add Looking Back retrieval and optional local pinned memories, with verified excerpts and visibility controls.
- Add Ask My Journal with dated evidence, coverage, limitations, and clear insufficient-evidence answers.
- Add Personal Patterns using shared deterministic metrics, explicit denominators, and descriptive associations.
- Reuse existing search/provenance and shared AI consent/retention boundaries rather than introducing another journal, metric engine, or autonomous agent.

## Capabilities

### New Capabilities

- personal-memory: Authorised source retrieval, verified excerpts, and user-pinned local memories.
- journal-questions: Read-only questions with evidence, coverage, limitations, and manual/local fallbacks.
- personal-patterns: Source-aware comparisons with versioned methods, uncertainty, and transparent sample sizes.

### Modified Capabilities

None. Existing capability requirements are owned by their original proposals; this change consumes their interfaces without duplicating them.

## Impact

Milestone: P2 follow-up after phase 4's manual exploration, before or independently of optional ChatGPT import. First-party journal search works without imported sources.

Dependencies: build-offline-journal, add-journal-reading, and relevant add-personal-exploration metrics. AI answer wording is optional and depends on add-cbt-companion's shared llm-assistance boundary. Additional CBT/import sources become available only when explicitly enabled and delivered.

Sources: appendix INT-04/07/08 (§§6, 9–10, 13.4); existing README_THROUGH_THE_DAYS.md §§8, 15–16, 18.5.

Out of scope: automated diagnosis, predictions of relapse or wellbeing, background insight generation, unrestricted model tools, persistent remote permission, and writes to journals, scores, goal events, or approved records from model output.

Decision gates: D-040 selects local Looking Back first. Its bounded literal retrieval and offset contract is recorded in design.md. D-041 selects fourteen distinct comparable dates per group with separate Morning/Evening observations for local Personal Patterns; optional embeddings are a later adapter, never a journal dependency.

Status: the first local Looking Back slice is implemented and verified as recorded in docs/looking-back.md. The Ask My Journal continuation adds bounded read-only answers, explicit retention and individual interpretation feedback, with remote sending gated by its independent eight-case evaluation. That evaluation is pending while no development key is available. The local Personal Patterns continuation is authorised under D-041 and remains unverified until its task evidence is recorded; semantic retrieval remains later and this change stays active. The original local Looking Back slice makes no provider request or generated interpretation. Feedback is now owned by journal-questions, where generated wording is actually delivered, rather than duplicated under local personal-memory.

Local Personal Patterns delivery (D-041) verifies tasks 3.1 and 3.3 without a schema change or provider request. Main specs sync shared definitions, qualified associations, bounded local comparisons, explicit goal snapshots/outcomes and current-method/display privacy. Optional semantic retrieval and versioned semantic rescanning remain proposed under task 3.2; the independent question-model evaluation remains task 2.2. See docs/personal-patterns.md.
