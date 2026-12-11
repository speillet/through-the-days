# Local keyword exploration

The Keywords & Tags view completes the local keyword/suggestion/rescan slices of
phase 4. It makes no provider request. Semantic topics have their own future
change (D-039); imported-conversation selection remains conditional on phase 5.
This view measures text occurrences, not episodes, diagnoses or progress.

## Using the view

Enter a word or phrase, choose case matching and a period, then choose **Analyse
locally**. Nothing runs automatically while typing. The Last 7/30/90 days,
Calendar week/month and custom date inputs expose their actual inclusive bounds.
A dot in the date strip means no observed source; a recorded date may have zero
matches. Blank saved entries still contribute a recorded date, not invented words.

Save a keyword to approve up to 64 related forms, one per line. **Exact matches**
uses only the primary term; **Approved word family** uses that term and precisely
those forms. Edit the definition to correct it or hide it from exploration and
comparisons. Show hidden keywords explicitly for editing; their results remain
unavailable until unhidden. Remove a keyword to remove its run metadata, leaving
writing and independently approved tags intact.

Saved definitions can enable a suggestion for an existing tag. A local analysis
then shows a pending suggestion and its source quotation. **Approve tag
suggestion** rechecks the definition, source revision, exact field/offset evidence
and current tag before applying one annotation. Ignoring a proposal applies
nothing. Tag origins disclose the approval explanation later; source text is not
copied into tag provenance.

Select a supported word/phrase in Book View to open it as an explicit input.
Current passages highlight the original quotation and reopen its exact source;
returning from Book View preserves the query. A changed filter, source event or
late request cannot restore an older displayed passage.

Gentle view hides current and historical statistics, numeric date strips and
total-match pagination. Source passages, explicit tag approval, method metadata
and source navigation stay available. Leaving Gentle view restores permitted
counts without changing definitions, runs or the journal.

## Counting contract

ADR 0009 owns the durable trade-off. `journal-keywords-v1` compares literal
characters, optionally lowercasing each Unicode scalar; accents, punctuation and
canonical spelling are preserved. A decomposed accent does not silently become
a precomposed character. Matching requires complete counted-unit boundaries and
cannot consume half of a lowercase expansion. Families prefer a longer match at
the same position and do not double count overlapping forms.

`journal-words-v1-graphemes-1.13.3` counts letter/number runs, keeping combining
marks and internal straight/curly apostrophes. Punctuation/hyphens separate units.
Han, kana, Hangul and Thai use grapheme units as an explicit approximation for
text without spaces. This is not a dictionary word or clinical-event estimator.
Reading FTS5 retains its separate established search/diacritic rules.

Denominators are independent: occurrences, entries with a match, distinct
matching dates, eligible counted words, matches per 1,000 words, total eligible
entries and recorded/calendar dates. Zero words give missing normalized
frequency. Every field uses its original entry ID/revision and half-open UTF-16
code-unit offsets in its canonical plain-text projection (document_text for
writing). Bounded excerpts preserve original-language text.

The corpus follows D-017: title, writing, six reflection answers, reported actions,
permitted small wins and the person's own emotion word. Entries excluded from
insights and excluded wins contribute neither numerator nor denominator. Dates
are chosen journal civil dates; display-zone/DST changes do not reassign them.

## Authority, history and privacy

The pure Exploration calculation takes Journal sources through a read port.
`KeywordPort` exposes definitions, on-demand calculations and explicit suggestion
approval; it cannot mutate journal text, practice records or goal counters.
`journal-core` remains the single persistence/transaction authority. The browser
adapter is a synthetic counterpart, not a second production database or model.

Schema 9 adds a separate optimistic keyword-library aggregate after a verified
encrypted pre-upgrade backup. Schema 8 is frozen for upgrade fixtures. Canonical
restore validates definitions, method/run metadata, source identities and tag
references. Keyword-only data invokes the native safety-backup flow.

Runs retain method/keyword versions, approved terms, bounds, counts, coverage,
source fingerprints and content-free entry IDs/revisions. They do not retain
source passages. Public library responses hide numbers for hidden keywords or a
changed/excluded/trashed/deleted source scope. The original method metadata stays
separate. Run counts on an unchanged corpus remain comparable across dictionary
versions. Independently retained encrypted backups are historical snapshots.

Future personal-pattern views must use this public projected contract, preserving
nullable historical counts and visibility choices. They must not read raw stored
run counts or mix annotations, literal matches and self-reported events. Journal
writes do not deserialize or update the keyword aggregate: an unavailable
exploration library does not become a new writing dependency.

## Verification

- Public core keywords tests: known counts/UTF-16 offsets, accents and expansions,
  unspaced text, approved families, distinct run versions, stale evidence,
  explicit approval, protected schema-8 upgrade, encrypted recovery and hidden,
  excluded or deleted source counts.
- Browser-adapter tests use the same known-count examples and preserve independent
  origins/history across restart.
- Interface tests cover explicit analysis, source navigation, approved forms/tag
  gating, hidden metrics and late response invalidation.
- Six compiled Chromium/WebKit cases cover local counts, restart, family/exact
  separation, Book View selection, sources and serious accessibility checks.
- Native smoke creates a saved family and recovers an exact rescan through actual
  IPC; the state suite tests keyword-only safety backup and recovery.

No real journal, real Keychain access or paid model call is required. Original
human native acceptance remains separate; no manual VoiceOver/external-drive pass
is claimed by these automated checks.
