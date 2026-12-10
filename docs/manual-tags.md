# Manual tags: phase 4, first vertical slice

Task 1.1 of `add-personal-exploration` adds intentional annotations to saved
journal entries or chosen dates. Suggestions, keyword statistics, semantic topics
and goal counters remain separate, unfinished tasks. Tags do not infer events or
change CBT/ACT records.

## Use

Open **Tags** under the writing in Today or Book View. Choose **This entry** or
**Both slots on this date**. An unsaved/empty date can be annotated independently;
an entry must have an acknowledged save before it is a target. Enter a name and
choose **Create and add tag**, or enter an existing name/alias and **Add tag**.
Favourites appear as shortcuts. Names and aliases retain the person's language.

**Manage tags** edits the name, optional topic/activity/context/strategy/project
type, aliases (one per line) and favourite flag. Rename keeps the old name as an
alias. **Merge into** previews the surviving tag before **Confirm merge**. Old
identities remain in the library; their annotations resolve through the survivor.
The original tag ID on each annotation is retained. Remove an annotation with its
named remove button. No tag suggestions or automatic assignment run in this slice.

Choose **Tag filter** in Calendar, My Journal, Trends or The Path So Far. The tag
filter combines with the existing text, date, slot and other reading filters, and
Book View opens the exact matching source. Only saved journal sources are
available; imported conversations are not yet implemented. A date annotation
matches either saved slot without duplicating an entry that also has an entry tag.
Insight eligibility continues to use the existing journal permissions.

## Authority and recovery

`journal-core` owns the taxonomy and annotations in the Exploration domain.
`ExplorationPort` exposes only reads and explicit mutations; Reading consults a
read port, with no import of Exploration storage. The library is one optimistic
aggregate with a monotonically increasing revision. Failed creation/assignment
and stale edits commit nothing. UI errors keep the draft available for review or
retry. Tags do not update entry revisions or writing.

Schema 8 adds the library after the existing verified encrypted pre-migration
backup. Schema 7 is frozen in `tests/common/schema-v7.sql`. Older backups upgrade
in their staged copy; restore validates identifiers, redirects, aliases,
annotations and source references before replacing data. A tag-only journal is
included in the native pre-restore safety-backup decision. Keep desktop and
terminal binaries from the same build when opening this schema.

An entry annotation follows identity through a date change. Trash hides its source
from reading but retains the annotation for restoration. Permanent deletion and
expiry remove entry annotations transactionally; explicit date annotations
remain even when no entry exists. Backups preserve tags under the existing
retention/privacy policy. Renaming and merging do not remove source history.

Names and aliases are trimmed, limited to 80 Unicode scalar values by the core,
and compared case-insensitively without removing accents. Source writing is never
rewritten. No keyword counts or inferred-event totals are manufactured from tags.

## Verification

- `cargo test -p journal-core --test tags --locked`: public journal operations,
  entry/date scopes, rename/merge, original identity, optimistic conflicts, atomic
  creation, source edits/trash/deletion and encrypted schema-7 migration/recovery.
- `src/api/tags-preview.test.ts`: synthetic adapter persistence, filtering,
  independent scopes, source cleanup and alias/conflict parity.
- `src/features/tags/Tags.test.tsx`: create/assign/remove, aliases, date scope,
  source navigation, rename/merge, failed save and focus after save.
- `e2e/tags.spec.ts`: Chromium and WebKit restart/filter/source flow, tag-manager
  keyboard dismissal and serious accessibility checks.
- The native smoke reading journey creates a tag through actual Tauri IPC and
  recovers it after restarting the debug app in its temporary data folder.
- Existing TypeScript, command-registration/argument parity, architecture and
  explicit macOS tab-stop guards also cover the slice.

Original native milestone acceptance remains open. These automated checks do not
claim a human VoiceOver, Keychain-dialog or external-drive acceptance pass.
