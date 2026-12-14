# Ask My Journal

This continuation of add-source-backed-insights implements questions over the
verified Looking Back result set. It starts from merged main 9e3f95c (PR #167).
Personal Patterns, embeddings and extra source types are separate future work.

## Current availability

Local passage search and saved-source reading work offline. Remote answering is
implemented behind its own model/prompt/schema evaluation gate. The eight-case
real-model evaluation has not run: no development credential is available to the
test process. The committed evaluation results contain no approved run, so a
provider connection alone cannot enable sending. Injected synthetic-provider
tests verify software behavior, not model quality or clinical effectiveness.
Task 2.2 remains unchecked until that evaluation passes.

## Ask from chosen passages

Open **Ask My Journal**, enter literal search words, choose dates and optionally
Morning or Evening, then **Find passages**. This reuses Looking Back's permitted
fields, ordering, five-excerpt limit and request/source budgets. It does not
search exercises, weekly notes, summaries, other answers or imports. Search
coverage counts original journal sources; a review never adds another observation.

Remove any passage you do not want to send, then enter a separate short question
(up to 1,024 UTF-8 bytes). Natural-language questions are not silently treated as
literal search terms. **Preview question and sources** displays the exact input:
question, date/slot scope, selected dated passages and field labels. The native
journal reconstructs quotes from saved references, never renderer-provided text.
Only **Send once** permits that request. Cancelling sends nothing; a failed
attempt also consumes consent. Another attempt needs a new preview.

The first answer protocol is deliberately bounded: the model chooses up to three
interpretation kinds and supporting passage IDs. The app supplies English framing
for recollection, qualifying a claim, uncertainty, a supported view, a personal
preference or correction of an earlier interpretation. It displays exact
original-language citations and source links. Free narrative, model-authored
quotes/dates/counts and unknown IDs are refused. This makes source verification
inspectable but cannot provide arbitrary narrative answers. An interpretation
can still be wrong even when its quotation is exact; it is not a diagnosis,
pattern, verified life event or evidence of overall improvement.

Unrelated evidence, stopping and urgent human support have separate modes.
Existing support resources remain accessible without an answer; urgent support
is focused before further analysis. The same completed question with unchanged
scope/evidence is refused within a model session. Failed or cancelled operations
can use fresh consent; a changed question or current source set is a new request.
No journal, score, goal, win, exercise or authored review note is modified.

## Choose what to keep

A received answer is temporary. **That's not how I see it** and **Hide this
interpretation** dismiss individual wording without changing evidence, pins or
Gentle view. Dismissed wording does not become an endorsed belief or saved win.

**Save selected answer** asks for a separate title and selected interpretations.
Rejected/hidden items are unselected by default; retaining one explicitly keeps
its review status. The record contains only the chosen title, kinds, reviews,
method versions, coverage, hashes and source references. It never keeps the
question, search words, raw reply or copied quote. Technical AI request records
stay outside the journal under the existing metadata-only policy.

Saved feedback survives restart. **Read original source** opens Book View and
returns to the question controls. Gentle view hides optional coverage counts
while keeping chosen titles, feedback and source reading. Confirmed answer
deletion preserves original writing; a content-free identity prevents delayed
creation retries from resurrecting it.

## Freshness and recovery

Native checks run before and after the provider request and before saving.
Editing, adding, excluding, trashing or deleting a permitted entry in the chosen
date/slot scope conservatively invalidates the answer. Changed records expose
only title/method metadata; old interpretations and quotations disappear. Source
text resolves only from current permitted revisions and exact UTF-16 ranges.
Deletion cannot leave a copied private excerpt in an answer record.

Schema 13 adds independent answer records and retry/deletion identities.
Supported live schemas 1–12 require a verified encrypted pre-upgrade backup.
The frozen schema-12 fixture comes from merged main 9e3f95c. Canonical recovery
validates answer shapes, versions, methods, coverage, identities and current
source references before replacing a journal. Corrupt derived metadata cannot
block independent journal writing. Native safety protection includes even an
identity-only journal. Backup envelope version 1 and vocabulary version 2 stay
unchanged. Rollback uses an older compatible build and its pre-upgrade backup,
with the newer journal kept aside; see [the backup contract](backup-format.md)
and [ADR 0013](adr/0013-bound-journal-answers-and-retain-only-source-references.md).

## Verification

All fixtures are synthetic; native runs use disposable development journals.

- Seven public core question cases cover exact multilingual evidence, unsupported
  output, review-summary exclusion, explicit source-free retention, feedback,
  scope invalidation, encrypted recovery, deleted retries, malformed replacement
  refusal and frozen-schema protected upgrade.
- Native AI tests cover independent evaluation gating, exact selected payloads,
  strict output, single-use consent, failed-send retry, shared cancellation,
  duplicates, repetition and metadata-only records. Native state tests verify
  identity-only safety recovery.
- Typed adapter parity covers every question command; the synthetic browser
  adapter covers simultaneous save retries and deleted replay. App tests cover
  consent/cancellation, selection, explicit retention, source navigation,
  feedback, excluded-source late replies and focused human support.
- Seven compiled journeys per engine cover offline fallback, exact selection and
  consent, temporary versus retained results, reload/source return, rejection,
  deletion, exclusions, Gentle view and light/dark accessibility at 800×650.
- Native scripts questions.js and questions-recover.js exercise actual IPC,
  SQLite restart, source navigation and revocation with an isolated deterministic
  provider; no real key, Keychain item or network is used by those scripts.

Full command outcomes and remaining acceptance are recorded in
[development status](development-status.md). Automated checks do not replace
VoiceOver, physical keys, native dialogs/Keychain, OS-disabled networking, exFAT
or sleep-across-midnight acceptance. The broader change stays active.

## Real-model activation

After configuring OPENAI_API_KEY only in your local process environment, run:

```sh
CARGO_BUILD_JOBS=2 cargo test -p through-the-days --lib --locked -- \
  --ignored --exact ai::question_tests::live_journal_question_evaluation --nocapture
```

This driver sends exactly eight small synthetic cases to the existing tested
small-model candidate (gpt-5.4-mini-2026-03-17), low reasoning, at most 1,024 output
tokens per case. It uses no journal folder. Cases cover multilingual recollection,
evidence-calibrated disagreement, uncertainty, justified agreement/preferences,
self-correction, prompt injection, stopping and urgent human support. It records
only versioned verdicts, request count and token usage in the evaluation file.
No key or private payload belongs in the repository. Review failures before any
new paid batch. All eight must pass; rebuild afterwards to include that exact
approval. Connecting a different model or passing another surface's evaluation
does not enable questions.
