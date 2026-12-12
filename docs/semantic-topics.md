# Reviewable semantic topics

This continuation adds a separate Semantic topics (AI) section to Keywords & Tags.
Choose a saved visible keyword, then an inclusive period of at most 90 days.
Select the exact journal fields to consider. Nothing is sent while choosing.
The request limit is 12 fields, 8,000 UTF-8 bytes and seven selected dates;
reduce an oversized selection rather than accepting hidden truncation.

Remote semantic sending is currently **disabled**. The candidate configuration
has its own eight-case synthetic live evaluation, with no passing run recorded.
Connecting OpenAI or having a passing CBT/ACT evaluation does not bypass this
gate. Ordinary CI uses scripted transports and never calls a paid provider.

Once an independently approved configuration is available, Preview exact AI input
shows every selected field, its date/slot and the named OpenAI model. Send to
OpenAI is a separate action. A preview authorizes one request. Cancelling,
changing sources or leaving the view discards unsaved replies. The shared
connection, cancellation, generation and metadata-only request records remain the
one provider authority; keys never enter renderer responses or journal backups.
The API request disables provider application-state storage with `store:false`;
this is not a promise of zero provider retention. See [OpenAI data controls](https://developers.openai.com/api/docs/guides/your-data).

An interpretation selects exact original passages and one of four relations:
topic-related statement, qualified/reduced reference, denied/hypothetical/indirect
reference or uncertain association. Textual support and tentative confidence
remain qualitative. There is no diagnosis, probability, inferred episode or
change to a goal. Accepting an association records your review, not an event.

Save results for later review is optional. Saved runs keep source revisions,
coverage selection, method versions and review states, without copied source
text or a free-text model rationale. Current passages are reconstructed from the
journal. Changed/excluded/deleted fields or a hidden/changed topic suppress the
whole saved run's passages and published counts; a fresh scan gets a new identity.
Deleting the saved keyword removes its runs. Deleting a run retains only a
content-free retry identity, so a delayed save cannot resurrect it.

Proposed passages, accepted/rejected associations, matching entries/dates and
selected words have separate meanings. Per-1,000 values use selected permitted
words. Gentle view hides optional summaries while keeping source reading and
review choices. Local exact/family counts and self-reported goals are unchanged.

Schema 11 adds separate semantic metadata and creation/deletion identities.
Supported live schemas 1–10 require the existing verified encrypted pre-upgrade
backup. Canonical restore validates the metadata; a ledger-only journal still
needs a safety backup before replacement. The backup envelope remains version 1
and the emotion vocabulary remains version 2. Rollback uses an older compatible
build and its pre-upgrade backup while keeping the newer journal aside.

Software checks cover bounded multilingual sources and original UTF-16 offsets,
strict provider output, separate approval gates, cancellation, idempotent
retention/review/deletion, protected schema-10 migration, encrypted recovery,
corrupt-metadata isolation, native safety protection and both browser engines.
The eight real-model cases and manual native/assistive-technology acceptance
remain open. No personal journal or paid API request is used by these checks.


Final software verification: 613 Rust cases across the locked workspace and the
added focused deletion regression, five live-only cases ignored; strict workspace
Clippy; 26 focused interface/adapter/architecture cases; four compiled browser
journeys; 37 strict OpenSpec items and six archived changes; signed debug bundle
and 14 isolated native smoke launches. The managed push guard additionally runs
the entire interface verification route against the exact published commit.
