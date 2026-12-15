# Find passages by a reviewed topic

In **Looking Back**, open **Find by reviewed topic**, choose a saved topic and
dates, optionally select Morning or Evening, then press **Find reviewed passages**.
Only associations you explicitly accepted in saved analyses contribute results
(D-042). Unreviewed and rejected interpretations are excluded. This needs no
provider connection and makes no new model request. The original word search and
pinned memories remain available independently.

This retrieves evidence from **selected saved analyses**, not a complete scan of
the journal. Writing that was never selected for analysis is not negative
evidence. No result means no current accepted passage is available in those
analyses for the chosen scope; it cannot establish that an experience was absent.
Accepting an interpretation does not confirm an event, diagnosis or causal link.

## Sources and coverage

At most five distinct original spans are shown, with original-language text and
dated source links. **Read original source** opens Book View; **Return to Looking
Back** preserves the topic/date/slot choice. Results are temporary and can be
retrieved again. Topic recall does not create a pin or retain a copied quotation.
Existing literal passages still offer explicit pinning.

Coverage describes current saved analyses and their selected fields, entries,
dates and words within the requested date/slot scope. Matching spans, entries and
dates remain separate. A field selected by several analyses contributes its
words once. Up to 256 saved analyses with date scopes overlapping the query are
considered; larger scopes are refused before reconstructing source catalogues.
Date ranges retain the existing 36,600-day bound. No silent sample is substituted.

The same span in several analyses appears once, with each supporting accepted
analysis's identity, revision, date, model, prompt/schema versions, relation and
qualitative confidence. Review choices stay separate between analyses. Rejecting
one interpretation does not overwrite another saved analysis's review. Existing
explicit remote rescans create distinct runs; retrieval neither triggers a
rescan nor relabels historical methods. Review or delete the relevant run in
**Keywords & Tags → Semantic topics (AI)** to change that derived evidence.

## Privacy and missing evidence

The semantic owner rebuilds each run's entire original manifest before publishing
its passages. Changing, hiding, excluding, trashing or deleting a selected source
or topic invalidates the run's old evidence. Changing a source outside the local
query's narrower scope cannot justify publishing a partial old interpretation.
Deleting a run removes that derived access without changing original writing.

Source, review and analysis changes, returning focus and changing the query clear
temporary results. Obsolete asynchronous replies cannot restore them. Gentle
view hides optional coverage numbers while retaining source reading and method
metadata. Hidden topics are not offered or accepted. An unavailable topic list
has a retry action and does not disable literal journal search.

Journal owns the projection. Reading consumes narrow keyword and semantic
evidence interfaces, reusing the existing permission/revision checks. Manifest reconstruction reads keyword definitions without loading the journal for unrelated lexical-run statistics. The browser
adapter is synthetic. Schema 13 is unchanged: no new table, retained query,
result cache, copied source text or embeddings are introduced. A future embedding
adapter remains a separate optional extension under D-018/D-042. This delivery
does not add semantic score comparisons or activate Ask My Journal.

## Verification

Six public temporary-SQLite cases in `tests/domains/reading/topic_recall.rs`
exercise nonliteral multilingual evidence, accepted-only filtering, distinct
methods and catalogue identities, span/field/word deduplication, date/slot and
five-excerpt bounds, hidden/edited/excluded sources, independent run removal,
malformed requests, the 256-analysis refusal and unchanged journal/history.
The existing nine semantic cases also pass through the shared projection.

Synthetic adapter and App cases exercise read-only storage, empty versus hidden
topics, Book return, Gentle view, failed-list retry, review changes and late
source-exclusion responses. ApiProvider tests verify that derived readers are
notified only after a successful semantic mutation. Fourteen new compiled
Chromium/WebKit cases cover local retrieval without a provider, review filtering,
distinct methods, hidden/excluded sources, Gentle view and smaller-window
light/dark accessibility; the existing four semantic browser cases still pass.

The complete Rust workspace passes 654 cases with six live-only evaluations
ignored. Strict workspace Clippy, formatting and TypeScript pass. The debug app
builds and its ad-hoc signature verifies. Existing twenty isolated native
scenarios pass; the additional topic-recall scenario passes actual IPC/SQLite
and interface checks after its synthetic setup, with the provider disconnected
before recall. Its initial marker mismatch was corrected in the smoke script;
the guarded simulator and production rules were unchanged. All fixtures are
synthetic, with no paid request or personal journal access. Physical Mac,
VoiceOver and real-provider acceptance remain distinct open work.
