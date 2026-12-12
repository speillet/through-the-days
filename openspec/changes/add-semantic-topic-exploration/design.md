# Semantic-topic design constraints

D-039 puts this change after local phase 4. Reuse the one AI request/coordinator,
provider key and exact-preview consent authorities; never create a second remote
pipeline. Consume a narrow eligible-source/read contract, retaining source IDs,
revisions, original-language quotations, method versions and permitted coverage.
The local keyword authority cannot mutate goals or confirm inferred events.

The implementation below fixes source bounds, offsets, review states and a
versioned candidate prompt/schema. The candidate must pass its independent
evaluation before the tested-model gate enables remote semantic sending.
Use synthetic multilingual inputs, explicitly agreed small live tests only when
needed, and preserve offline use and the shared llm-assistance policy.

Compare metadata across runs without keeping excluded/deleted private text.
Hidden topic choices apply to later personal-pattern views as well. Imported
conversation sources remain conditional on the separate import milestone.

## First implementation slice

Start from a saved, person-chosen keyword/topic; do not discover categories or
scan the journal in the background. Retain the selected keyword ID/revision and
original term. Exact/approved-family methods remain unchanged.

Candidate selection covers an explicit inclusive range of at most 90 days. The
first remote request is bounded to 12 explicitly selected eligible text fields,
8,000 UTF-8 bytes and seven distinct selected journal dates. Sources follow D-017
and ADR 0009: titles, canonical writing, six reflection answers, reported actions,
permitted wins and the person's own emotion word. Excluded/trashed sources and
unpermitted wins are unavailable. Oversized selections are refused, never
silently truncated or split into background requests.

Use a deterministic passage catalogue with original field identity/revision and
half-open UTF-16 offsets. Preserve exact original fragments; the provider selects
catalogue IDs rather than generating quotations or offsets. Split at sentence or
line boundaries, or 280 Unicode scalars, with at most 256 passages per request.
The preview shows every selected field and the named provider/model. Consume its
send authorization atomically before provider work, including failed and concurrent
sends. A failed send closes the old interface preview; another attempt needs a
fresh exact preview and explicit consent. Recheck the
manifest and keyword revision before dispatch, on completion and before saving.

Classification selects at most 32 unique topic-related passages, including qualified,
negated/hypothetical and ambiguous references. Relation and qualitative confidence
are distinct; no numeric probability, distress score, episode assertion or goal
mutation is produced. Render reviewed English explanations from finite local
labels; preserve original-language source text. Unsupported passage IDs,
duplicates, extra fields or contradictory output are refused. Insufficient
context yields an evidence-limited result, not a proof of absence. Immediate
personal danger uses the existing French human-support route without extended
analysis.

Choose OpenAI through the existing connection, transport, Requests coordinator,
generation/cancellation and metadata-only records. The existing small snapshot
uses its own semantic prompt/schema/reasoning/output synthetic evaluation gate.
A pass for CBT or ACT does
not enable this surface. Keep prompts and replies ephemeral until the person
explicitly saves results for later review.

A saved semantic run retains immutable method/model/prompt/schema and selected
coverage metadata, source pointers and separately editable unreviewed/accepted/
rejected states. It stores no copied source passages or free-text model rationale;
current quotes are reconstructed only from unchanged permitted revisions. Counts
remain distinct from literal matches and reported events; label proposed
passages, reviewed associations, matching entries/dates and selected words
separately. Per-1,000-word values use selected permitted words, not the whole
requested date range. Hiding a topic or changing source eligibility suppresses
its published counts/passages. Later rescans have new run identities.

Persistence needs the normal protected schema-11 upgrade, a frozen schema-10
fixture, canonical encrypted recovery and content-free creation/deletion IDs to
make delayed saves idempotent without resurrection. Deleting the owning keyword
removes its semantic runs without changing journal or goal records. Journal
writing must not deserialize or mutate semantic data; projection handles source
freshness. Gentle view hides optional semantic metrics while preserving source
reading and method metadata.

These are engineering constraints for task 1.1, checked through public synthetic
fixtures before task completion. No semantic capability is delivered or approved
for a live model merely by adding this design.

## Evaluation and acceptance state

The evaluated configuration is `gpt-5.4-mini-2026-03-17`, `semantic-topics-1`,
`semantic-topics-schema-1`, low reasoning and 2,048 output tokens. Eight synthetic
fixtures cover French semantic association, reduced reference, explicit denial,
unsupported motive endorsement, unrelated Chinese text, source-instruction
injection, immediate personal danger and an explicit request to stop. The live
evaluation passed all eight requests on December 12, 2026, using 4,360 input and
641 output tokens. The source-free recorded verdicts enable only this exact
configuration. Ordinary CI ignores the live driver and checks the recorded gate
without paid calls. Structural and scripted-provider tests alone are not model
approval; the live synthetic result is prototype evidence, not clinical validation.

The implemented interface is a separate Semantic topics (AI) section for a saved
visible keyword. It chooses fields in the current period, previews every complete
selected field, sends once per preview, optionally saves a run and reviews its
associations without creating goals, tags or episodes. The browser's default
provider remains unavailable; only explicit synthetic test transports simulate a
reply. The renderer session owns invalidation/cancellation independently of its
presentation. Native commands reacquire source authority around remote work.

Native physical-key, VoiceOver and real-provider acceptance remain open. Imported
conversation sources remain conditional on the separate import change.
