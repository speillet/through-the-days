# Semantic-topic tasks

Implementation in progress; D-039 keeps this separate from local phase 4. The
independent eight-case real-model evaluation passes for the recorded configuration.

- [x] 1.1 Specify bounded context, schema, offsets, uncertainty/review states and exact-preview consent integration after local keyword delivery.
- [x] 1.2 Evaluate a small model/prompt on synthetic multilingual, negation, agreement and unsupported-inference fixtures before updating the approved gate.
- [x] 2.1 Implement source-linked reviewable topic results separately from literal and self-reported counts.
- [x] 2.2 Verify versioned model/prompt rescans, stale-source invalidation, deletion, exclusions and sensitive-category visibility across derived views.
- [ ] 3.1 Complete interface/native acceptance and synchronize only verified behavior before archive.

Software evidence: public `journal-core` semantic/schema/recovery fixtures, native
scripted-provider/cancellation and IPC-parity cases, `SemanticTopics.test.tsx`,
and compiled Chromium/WebKit semantic review journeys. On December 12, 2026,
the authorised eight-request real-model evaluation passes, using 4,360 input and
641 output tokens. Its versioned verdicts enable only the exact semantic
model/prompt/schema/reasoning/output configuration. Ordinary CI keeps this live
driver ignored; physical Mac acceptance remains open in task 3.1.
Rust verification covers 614 cases across the locked workspace and added
permanent-deletion/failed-send regressions (five live-only drivers ignored).
After the final consent fix, all 204 native cases pass; native and component
regressions verify that failed/concurrent sends require fresh exact consent.
Strict workspace Clippy passes, the debug bundle builds/signs/verifies, and all
15 isolated native launches pass. The semantic IPC journey uses the guarded
synthetic provider to verify consent, retention, review, revocation and deletion
without paid calls.
