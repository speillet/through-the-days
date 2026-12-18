# Weekly Review note corrections

Phase 3a task 3.2 extends the existing mechanical writing corrections to **Weekly Review → Your notes**. The field stays plain text and works offline. D-044 keeps corrections separate from interpretation: no distress classification or unsolicited guidance; the existing **Human support · France** disclosure opens locally on request, including without a provider.

## Use and limits

With a connected correction provider and an available evaluated model, choose **Check spelling and grammar**. Each preview names the field, provider, model, length and exact notes, including blank lines and authored language. Neither the local summary, counts, journal sources nor exercise answers are sent. Cancel sends nothing; another request requires another preview and consent.

Review each proposed spelling, grammar or punctuation change, or accept a batch. Accepted text uses the same autosave, optimistic notes revision, explicit Save and navigation protection as typed text. **Undo notes edit** / **Redo notes edit** and Command-Z / Shift-Command-Z operate on local edits; accepting a batch is one undo step. Edit history belongs to that week and editing session, not the database. A loaded external version cannot undo back into discarded local text.

One request treats the whole plain notes field as its exact source segment. Editing it while waiting makes those old corrections out of date; a reply leaves the active caret in place. Leaving the week/view cancels pending work and ignores late replies. When saving detects a different external revision, the local draft stays intact and correction work closes. **Keep my text** or **Load saved text** resolves the existing conflict; a new correction request needs fresh consent.

The provider, native validation, `corrections-1` prompt and model gate are unchanged. The committed Claude correction evaluation still offers no model; this continuation does not enable correction quality that has not been evaluated. OpenAI CBT/ACT/topic evaluation does not enable writing corrections. Worksheet-answer corrections and OpenRouter remain separate unfinished scope.

## Ownership and verification

The shared review consumes a correction-target interface; rich journal editing and plain notes provide separate adapters. Notes still use the existing WeeklyNotesStore and one journal authority. Native request metadata distinguishes `weeklyNotes` from `todayWriting`, with model/prompt/times/counts only. These request records contain no keys, notes or responses and stay outside journal backups. Authored notes remain ordinary journal content and are backed up normally. No journal schema, approved exercise text or correction prompt changes.

The first App test fails before the new field is integrated. Eight App cases verify exact consent/cancel, partial acceptance, batch undo/redo and current metadata, both conflict choices, old-week cancellation/late replies, live caret/outdated text, refusal and local support without a provider. The new native request test first fails on the previous hard-coded `todayWriting` label; after correction, all 94 synthetic native AI cases pass with six independent live-only evaluations ignored. The rich-editor and previous notes/reading/privacy/architecture cases remain intact.

Six compiled WebKit/Chromium cases pass, covering persisted multilingual notes, unchanged journal sources, batch undo/redo, separate weeks, no-provider support and accessibility. An initial ambiguous save-status locator was corrected by naming the notes save status, so it remains distinct from the correction-ready live announcement; no timeout, retry or assertion was relaxed. The existing native reading/restart scripts now also verify notes undo/redo, requested local support, the unevaluated-model gate and a fresh undo history after relaunch.

The full Rust workspace passes 661 cases with six independent live-only cases ignored; strict Clippy and TypeScript pass. All 23 scenarios pass against the rebuilt/signed debug bundle, including the additional reading/restart checks. A native diagnostic corrected the reading probe to retain its original textarea reference after changing its default text; the actual text assertions and deadlines remain unchanged. The managed full UI/browser guard remains in progress, with explicit support tab stops and multilingual fixture labels corrected. See [development status](development-status.md). The providers/corrections change stays active; only verified delivered requirements are synchronised into main specifications.
