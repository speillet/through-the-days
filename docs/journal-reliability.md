# Journal reliability fixes — December 4, 2026

Issues #145–#151 were checked against main before implementation. Each describes a reproducible defect in existing behavior; none was closed as obsolete. No schema version, model, prompt, clinical content or evaluation gate changes.

## Delivered fixes and regression boundaries

| Issue | Resulting behavior | Verification |
|---|---|---|
| #145 | A focus-only source check keeps the preview, result, citation and target caret mounted while Send/Save wait. Journal changes promptly hide generated evidence; older checks and late AI replies cannot revive it. | `JournalAnalysisReliability.test.tsx`: delayed focus checks, citation/selection stability, immediate revocation and stale asynchronous replies. |
| #146 | An edited target blocks approach changes until save/discard. Manual fallback preserves the target, delivered exercise and editable attempt date without invalid AI material. | The same public analysis suite saves exact ACT values/action and CBT problem-solving choices after source exclusion, with no retained analysis or extra request. |
| #147 | Blur/hiding still flush saveable writing, while unconfirmed creation drafts stay pending without leave-only warnings or automatic records. Explicit departure and supported quit remain guarded. | `CreationBackground.test.tsx`, analysis integration and existing `flush.test.ts` / `exit.test.ts`: practice creation, authored target, ACT action, answer autosave and explicit quit/navigation. |
| #148 | Retrying after the folder owner exits adopts the remembered backup passphrase through normal launch handling, including protected schema-6 upgrade. Keychain waits do not block an open journal or overwrite newer/forgotten credentials. | Native state tests use temporary journals and fake credentials, including actual schema 6, successful encrypted backup verification, delayed reads, writing and replacement/forget. |
| #149 | Privacy/provider/restore/erase descriptions include independent Claude/OpenAI surfaces, exact inputs, temporary and saved AI content/history, full CBT/ACT inventories and independent backups. | Focused settings/restore tests include partial key-removal failure and actual safety recovery of an ACT-trash-only journal with historical versions. |
| #150 | Incomplete supported schemas are rejected before writes or migration/backup publication, including v5 practice and v7 guided/identity tables. | Real temporary SQLite: 17 missing-table variants across schemas 5–7 through public open/migrate boundaries, with unchanged database bytes and no published backup. |
| #151 | Leaving a correction view cancels pending Claude work and ignores late replies; completed reviews finish accepted counts once. Restore/erase cancel both providers before replacement. Erasure prevents old metadata publication from recreating removed records. | Public correction tests cover unmount, slot change and completed review. Actual native worker workflows use held fake Claude requests; deterministic metadata interruption tests cover Claude corrections/checks and OpenAI CBT/checks. |

## Evidence

The new regressions failed before their respective corrections: hidden preview on focus, discarded edited-target context, leave warning on blur, missing remembered credential on owner retry, incomplete-schema acceptance, missing privacy disclosures, abandoned corrections and metadata recreated after erasure. The complete verification passes TypeScript, all 21 push-guard cases, 707 interface cases and 218 compiled WebKit/Chromium cases. Rust passes 150 journal-core and 207 native cases; four live-only evaluations remain ignored. Formatting and workspace Clippy with warnings denied pass.

The debug macOS app builds successfully and passes strict ad-hoc signature verification. All 14 native smoke launches pass using disposable development journals; ACT transport and credential fixtures are deterministic and in memory. No real journal, API key, paid provider request or personal Keychain item is used.

## Specification reconciliation and limits

The verified fix deltas are synchronized into `cbt-journal-analysis`, `desktop-shell`, `local-data-protection`, `local-persistence`, `ai-providers` and `writing-corrections`. The completed fix change is archived as `2026-12-04-fix-journal-reliability-issues`. Earlier changes keep their original unchecked physical Mac acceptance, including VoiceOver, native dialogs/Keychain, OS-disabled networking and external-drive behavior. Synthetic checks do not establish clinical effectiveness or enable an unevaluated model.
