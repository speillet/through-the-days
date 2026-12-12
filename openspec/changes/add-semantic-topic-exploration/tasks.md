# Semantic-topic tasks

Implementation in progress; D-039 keeps this separate from local phase 4. The
remote gate remains closed pending an independent real-model evaluation.

- [x] 1.1 Specify bounded context, schema, offsets, uncertainty/review states and exact-preview consent integration after local keyword delivery.
- [ ] 1.2 Evaluate a small model/prompt on synthetic multilingual, negation, agreement and unsupported-inference fixtures before updating the approved gate.
- [x] 2.1 Implement source-linked reviewable topic results separately from literal and self-reported counts.
- [x] 2.2 Verify versioned model/prompt rescans, stale-source invalidation, deletion, exclusions and sensitive-category visibility across derived views.
- [ ] 3.1 Complete interface/native acceptance and synchronize only verified behavior before archive.

Software evidence: public `journal-core` semantic/schema/recovery fixtures, native
scripted-provider/cancellation and IPC-parity cases, `SemanticTopics.test.tsx`,
and compiled Chromium/WebKit semantic review journeys. These do not replace the
ignored eight-case real-model evaluation or physical Mac acceptance. Tasks 1.2
and 3.1 remain open. The final Rust workspace passes 612 cases (five live-only
cases ignored); the added permanent-deletion case passes in the nine-case focused
semantic suite, bringing verified Rust coverage to 613 cases. Strict workspace
Clippy passes.
