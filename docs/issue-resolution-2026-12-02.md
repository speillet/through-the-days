# Reliability issue audit — 2 December 2026

All 23 open issues, #112–#134, were checked against main `dcb3c84784e20be3e995525b1fa512f752fa610b` before repair. Every report remained relevant; none was closed as obsolete or duplicate. Existing CBT, journal and writing-correction requirements own these repairs. No new emotion/ACT implementation or model enablement is part of this work.

## Findings and corrections

| Issue | Relevance and resulting behavior | Regression boundary |
|---|---|---|
| [#112](https://github.com/speillet/through-the-days/issues/112) | Confirmed. Cancellation spans Keychain, initial/paginated key checks and check-to-send hand-off; a cancelled unsent operation starts no content POST. | Native AI synthetic transports, including relaunched settings and held checks. |
| [#113](https://github.com/speillet/through-the-days/issues/113) | Confirmed. Repeats return `aiRepeated` with manual next steps. Worksheet guards use local-only record identity; key changes/removal and erasure reset session guards. | Native repeat/reset tests and remounted CBT UI. |
| [#114](https://github.com/speillet/through-the-days/issues/114) | Confirmed. A citation opens the exact approved input in place, keeping the result, hypothesis and edited target. | Public journal-analysis UI. |
| [#115](https://github.com/speillet/through-the-days/issues/115) | Confirmed. Shared failures use provider-neutral wording and invalid results are not all called writing corrections. | Native error contracts and OpenAI failure fixtures. |
| [#116](https://github.com/speillet/through-the-days/issues/116) | Confirmed. A fresh consented request rechecks a key after an unsuccessful manual check; there is no automatic request retry. | Native CBT and journal-analysis request fixtures. |
| [#117](https://github.com/speillet/through-the-days/issues/117) | Confirmed latent corruption. Touching corrections apply the following replacement before an insertion at their shared boundary. | Public editor acceptance and correction-review tests. |
| [#118](https://github.com/speillet/through-the-days/issues/118) | Confirmed. Stored local intent and acknowledged instants survive changed rules, history, trash and encrypted recovery. Unrelated edits preserve the instant; only an explicit time/zone change recalculates it. Reminders use the stored instant. | Real temporary SQLite with simulated earlier-rule records, public backup/verify/restore and trash APIs. |
| [#119](https://github.com/speillet/through-the-days/issues/119) | Confirmed. First/later practice plans use current preference zones. Empty older plans use the displayed preference zone when first scheduled; outcome times use current preferences. Unreadable preferences use defaults without rewriting them. | Core and preview APIs plus Paris/New York public UI journeys. |
| [#120](https://github.com/speillet/through-the-days/issues/120) | Confirmed. Registry ownership/digest commit before the final rename. An interruption leaves a managed published file or an unlisted reservation/incomplete file; failed rename cannot replace an existing file. | Publication fault injection and encrypted recovery tests. |
| [#121](https://github.com/speillet/through-the-days/issues/121) | Confirmed. Verification retains storage-read failure causes, while malformed/truncated/mismatched ciphertext remains validation failure. | Verification missing-file/invalid-content regressions. |
| [#122](https://github.com/speillet/through-the-days/issues/122) | Confirmed. Weekly/timeline journal sources retain DOM, focus and selection through deferred refresh. CBT excerpts and generated material still hide until authorised freshness is known. | Deferred public reading queries with CBT enabled. |
| [#123](https://github.com/speillet/through-the-days/issues/123) | Confirmed. New manual targets and edited analysis targets participate in navigation, internal CBT-tab and global flush/quit guards. Only explicit confirmation creates a path. | Public CBT UI and pending-input boundary. |
| [#124](https://github.com/speillet/through-the-days/issues/124) | Confirmed. Focus refresh preserves unchanged selected revisions/preselection, removing only changed/unavailable fields with an explanation. | Public journal-analysis selection refresh. |
| [#125](https://github.com/speillet/through-the-days/issues/125) | Confirmed. An off-screen reminder is unconsumed until foreground visibility or explicit interaction; Gentle view hides it without consuming it. | Visibility observer and public reminder actions. |
| [#126](https://github.com/speillet/through-the-days/issues/126) | Confirmed latent input loss. Correction results preserve an active editor caret; explicit review actions keep an accessible next-action/Close focus target. | Public editor/review focus regression. |
| [#127](https://github.com/speillet/through-the-days/issues/127) | Confirmed latent review mismatch. Undo/redo chooses the applicable review version; accepted metadata follows actual text, and Accept all requires current pending work. | Public review, editor undo/redo and finish metadata. |
| [#128](https://github.com/speillet/through-the-days/issues/128) | Confirmed latent Unicode corruption. Native spans cannot split extended grapheme clusters; complete decomposed-accent corrections remain accepted without normalising authored input. | Native validator accent/emoji fixtures. |
| [#129](https://github.com/speillet/through-the-days/issues/129) | Confirmed. A failed weekly read leaves the independent loaded notes field, text, caret and retry controls available, including after refused quit. | Public unsaved-input and native-quit simulation. |
| [#130](https://github.com/speillet/through-the-days/issues/130) | Confirmed. Clearing AI material after a failed path save reports that current edits must be saved, preserving both authored and generated content. | Public practice confirmation dialog. |
| [#131](https://github.com/speillet/through-the-days/issues/131) | Confirmed. Trash retention dates fall back to UTC for an Intl-unknown zone, keeping restore usable without changing the saved record. | Public Trash UI and restore. |
| [#132](https://github.com/speillet/through-the-days/issues/132) | Confirmed. Month buttons step from the displayed month even after focus lands on a neighbouring-month padding day. | Public CalendarGrid navigation. |
| [#133](https://github.com/speillet/through-the-days/issues/133) | Confirmed. Book View preserves a numeric ordered-list start of zero. | Saved entry rendered through Book View. |
| [#134](https://github.com/speillet/through-the-days/issues/134) | Confirmed. A synchronous exclusive `journal-owner.lock` protects each data folder in every build before cleanup/recovery/backup settings/journal work. Denied copies cannot mutate journal, backup or independent AI files; erasure/restore retain ownership. Activation remains a separate release convenience. | Native state contention, separate folders, erasure/error cases and cross-process ownership/activation. |

Writing corrections still have their original model/surface gates. Their four latent defects remain worth fixing before a model is enabled; fixtures exercise the bounded functionality without enabling a provider or sending journal text.

## Verification

- `npm ci`: passes.
- `npm run check`: passes.
- `npm test`: **634 passed** across 55 files.
- `TTD_E2E_PORT=1534 npm run test:e2e -- --workers=4`: **158 passed**, compiled WebKit and Chromium.
- `cargo test --workspace --locked`: **317 passed**, three deliberately ignored live-only evaluations; doc targets pass.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passes.
- Final affected recovery rerun after error classification: **9 passed**.
- Debug macOS bundle build: passes. The local bundle is ad-hoc signed and strict codesign verification passes; this is not distribution signing/notarisation.
- `npm run smoke:native`: **10/10 launches pass**, including save/restart, authored reading records, CBT projections and separate practice attempts. Each launch uses a disposable `TTD_DATA_DIR`; the folder is removed afterward.
- `npm run spec:validate`: **32 passed**; archived validation finds no archived changes.
- Requirement/scenario and local-link audit preserves existing requirement/scenario names and finds no broken changed-file links. `git diff --check` passes.

The meaningful regressions were observed failing before the corresponding fixes. Synthetic fixtures cover transport, persistence and interruption boundaries. No new paid model evaluation or personal journal is used. The existing native physical-key, VoiceOver, Keychain-prompt, real-drive/power-cut and release-activation acceptance remains open; a smoke result does not discharge it.

## Compatibility and remaining limits

No journal, backup-envelope or registry schema version changes. `unicode-segmentation` is a direct dependency at the already locked 1.13.3 version; no package upgrade is required.

A previous build may already have left an unregistered final backup. Such historical unmanaged files are not automatically adopted or deleted, because that would grant ownership over arbitrary files in the chosen folder. See [backup retention](backup-format.md#retention) for inspection/recovery and the new publication order. A recorded schedule keeps its stored instant until explicitly rescheduled, even if current time-zone rules would resolve the displayed local time differently.

Only verified software scenarios are synchronised into main specs. The original active changes and incomplete acceptance tasks remain active; the 72-emotion and ACT proposals remain planned.
