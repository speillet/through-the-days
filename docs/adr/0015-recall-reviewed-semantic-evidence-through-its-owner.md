---
status: accepted
date: 2026-12-15
---

# Recall reviewed semantic evidence through its owner

D-042 selects local retrieval of explicitly accepted associations in saved
analyses. D-018 excludes a local model. Reusing the existing source-free semantic
runs provides local recall without another provider pipeline, embedding store or
journal index. This is retrieval of previously selected evidence, not a rescan of
all writing or a new interpretation of it.

Reading obtains current run/source projections through a narrow evidence port.
The semantic owner retains the whole-manifest freshness rule, including selected
sources outside a narrower recall date/slot scope. Its source catalogue resolves
IDs before Reading sees them: catalogue-local `source-1` and `passage-1` cannot
serve as cross-run identity. The compatible public semantic view is preserved. Manifest reconstruction reads keyword definitions directly, avoiding the unrelated historical-count projection that would load every journal entry.

Recall deduplicates original entry/revision/field/UTF-16 spans, while retaining
separate supporting analysis methods and accepted review identities. Selecting
the newest method or review implicitly would discard historical meaning. Fields,
entries, dates and words are deduplicated independently, and no lexical or
self-reported event counter is replaced by a semantic interpretation.

At most 256 overlapping analysis records are projected, with refusal before
source reconstruction when the scope is too large. Only five distinct spans are
displayed, alongside full selected-analysis coverage. This bounds source work
without pretending an arbitrary partial sample is the whole corpus.

Queries/results remain transient. Semantic mutations have a notification distinct
from journal edits so local readers invalidate after a successful save, review or
deletion without interfering with the semantic editor's own state. The original
field fingerprint used for a memory pin is not interchangeable with a semantic
manifest fingerprint; topic recall offers source navigation without inventing
pin identity. Schema 13, original records and existing run retention stay intact.
