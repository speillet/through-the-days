# Looking Back

The first local slice of add-source-backed-insights implements D-040. It searches
saved journal passages and keeps explicitly pinned memories. It uses no model,
provider connection or network request. The [Ask My Journal continuation](ask-my-journal.md) adds separately gated
questions and interpretation feedback; Personal Patterns remains a later milestone.

## Find and keep a moment

Open **Looking Back**, enter words, choose **From**, **To** and optionally Morning
or Evening, then select **Find passages**. The initial period is the last 30
journal dates. Results show up to five exact original-language quotations with
date, slot and field. **Read original source** opens Book View and returns to the
same search controls. Search itself saves no memory or query history.

**Pin this moment** opens a title dialog. Nothing is retained until **Pin memory**
is chosen. Titles can contain up to 120 Unicode characters. Pinned cards support
title editing, hiding, showing and confirmed removal. Hidden cards retain their
title and link but do not expose their quotation, even in **Show hidden cards**.
Removing a card leaves the original entry unchanged.

Each card links to one specific source revision. Editing, excluding, trashing or
permanently deleting that source removes its old quotation. The card keeps its
title with **Source changed or unavailable**; pin a new passage to use revised
writing. Refreshes cannot reintroduce a reply from an earlier source state.
Gentle view keeps chosen titles and source reading while hiding coverage counts.

## Retrieval contract and limits

The native authority is journal-core through the MemoryPort. Search and Looking
Back share one private, disposable SQLite FTS5 implementation; neither maintains
a second persistent journal or snippet index. D-017 supplies permitted text
fields, including only wins individually included in insights. Only active
journal entries included in insights are eligible. CBT/ACT records, weekly notes,
summaries and imported conversations are not searched by this slice.

Literal whitespace-separated query parts use FTS5 Unicode token matching, case
folding, Latin accent folding and the existing Han/kana/Hangul/Thai separation.
Every query part must match within the same field. Operators, prefixes and
stemming are unavailable. A token-free query yields no evidence. Matching text
is not proof of an event, recurrence, improvement, causation or a diagnosis.

Requests accept a nonblank query of at most 256 UTF-8 bytes and explicit dates
from 0001 through 9999, covering at most 36,600 inclusive days. Candidate input
is limited to 4,096 nonblank fields and 8 MiB of UTF-8 text. Larger scopes are
refused rather than silently sampled. Excerpts surround the first indexed match
with up to 64 Unicode scalars on either side, capped at 384 scalars overall.
Long matches may require reading the original for full context.

Results sort newest date first, then Morning before Evening, entry ID and field
ID. Coverage counts all eligible nonblank-source entries, distinct recorded dates
and matching fields before the five-excerpt limit. Missing or unmatched writing
does not establish that an experience was absent.

Native method looking-back-fts5-v1 checks original field text, entry revision,
SHA-256 fingerprint and half-open UTF-16 code-unit offsets
(utf16-code-units-half-open-field-v1). Index separators and highlight markers
never become quoted text. The synthetic browser adapter mirrors public behavior;
its test-only fingerprint is not the native cryptographic authority.

## Recovery

Schema 12 adds independent memory cards and content-free creation/deletion
identities. A card contains a title and source pointer, with no copied excerpt.
The creation identity rejects changed-payload retries and prevents deleted cards
from returning, including after encrypted recovery. Title and visibility updates
use optimistic revisions.

This slice originally required live schemas 1–11 to use the existing verified encrypted pre-upgrade backup.
A frozen schema-11 SQL fixture comes from merged main 1ff8421. Canonical restore
validates card methods, ranges, identity links and any current source before
replacing a journal. Corrupt card metadata cannot block independent writing.
Native safety protection includes card-only and identity-only journals.
Backup envelope version 1 and emotion vocabulary version 2 stay unchanged.
An older build needs its compatible pre-upgrade backup for rollback; opening a
schema-12 journal with that build is refused. See [the backup contract](backup-format.md)
and [ADR 0012](adr/0012-keep-pinned-memories-linked-to-current-sources.md).

## Verification

All data is synthetic and native runs use disposable development journals.

- Core memory tests cover exact multilingual text and UTF-16 ranges, ordering,
  coverage, bounds, permissions, source edits/trash, explicit pins, optimistic
  conflicts, retries, deletion, restart, frozen-schema migration, encrypted
  recovery, corrupt metadata isolation and refused malformed recovery.
- Native state coverage verifies safety backups for card-only and identity-only
  journals. Adapter parity checks cover all five native commands.
- App component tests cover explicit pinning/source navigation, title/visibility,
  Gentle view, failed card reads with retry and obsolete refresh invalidation.
- Compiled WebKit/Chromium journeys cover pins across reload, original-source
  return, visibility/removal, excluded-source fallback and light/dark accessibility.
- Native smoke launches memories.js and memories-recover.js exercise actual IPC,
  SQLite persistence, source navigation and revocation without a provider.

Automated checks do not replace the original manual VoiceOver, physical-key,
native-dialog/Keychain, OS-disabled-network, exFAT and sleep-across-midnight
acceptance. Those original tasks remain open; the broader insights change is
not archived.
