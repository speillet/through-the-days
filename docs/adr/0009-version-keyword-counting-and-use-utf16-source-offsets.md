---
status: accepted
date: 2026-12-10
---

# Version keyword counting and use UTF-16 source offsets

Keyword passages use half-open UTF-16 code-unit offsets into one original journal
field’s canonical plain-text projection (document_text for writing), with entry ID/revision and field identity. This differs from Rust's natural
UTF-8 byte indexing, but lets the renderer slice/highlight the exact original
passage without guessing around emoji. Computation keeps original-byte mappings;
normalization never changes saved writing. These offsets are specific to local
keyword analysis and do not resolve the later P2 retrieval decision O-010.

The verified `journal-words-v1` rule counts letter/number runs with attached
combining marks and internal straight/curly apostrophes. Han, kana, Hangul and
Thai grapheme units are separated, matching the search strategy for text without
spaces; this is a documented counting approximation rather than dictionary
segmentation. Punctuation/hyphens separate units. Matching compares literal
characters (optionally lowercase per Unicode scalar), preserves accents and
canonical spelling, and requires complete counted-unit boundaries. It never
matches half of a lowercase expansion. Families use only explicitly approved
forms, selecting the longest non-overlapping match at a position.

Keep algorithm/tokenization/normalization and lexicon versions in each run.
Changing a rule creates a new run instead of relabelling earlier counts. Store
only method and count metadata: current passages are recalculated from eligible
source revisions, with no retained source text in history. This trades an
invisible mutable index for reproducible, versioned calculations. Public Unicode/known-count fixtures cover these rules, source-version invalidation and independent methods. Reading FTS5 retains its separate diacritic/search rules; it is not the literal counting authority. Published historical counts are unavailable for changed, excluded or deleted source revisions, while method metadata remains distinct.
