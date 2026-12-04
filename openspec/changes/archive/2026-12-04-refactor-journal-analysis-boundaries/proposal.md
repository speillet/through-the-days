# Decouple journal analysis from rendering and transport composition

## Why

`api/client.ts` combines the JournalApi contract, command-error normalization and React context. Both native and memory adapters import that module, so transport implementation depends on the React composition layer. `JournalAnalysis.tsx` also owns request generations, consent, source freshness, authored targets and creation identity alongside DOM focus, navigation guards and rendering. Recent issues #145–#147 show why these responsibilities need clearer ownership.

## What Changes

- Separate framework-free journal contracts and command-error normalization from React context; preserve existing public client exports for callers.
- Introduce one framework-free journal-analysis session with an injected, eight-operation analysis interface. Centralize async generations, consent/result lifetime, choices, repetition and creation identity behind user intents and observable snapshots.
- Keep browser events, React subscription, navigation protection and DOM focus in the React adapter and screen.
- Enforce dependency direction with architecture guards and retain existing public UI/native adapter regressions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is an internal refactor with `skip_specs: true`. Current `cbt-journal-analysis`, `ai-providers`, `cbt-practice-paths` and desktop/persistence contracts continue to apply unchanged.

## Impact

Engineering maintenance after the delivered journal/CBT/ACT work, independent of the next product milestone. Confirmed product decisions D-018–D-025 and D-030–D-031, including exact consent and independent model gates, remain authoritative. The proposed engineering separation affects renderer contracts/adapters and the journal-analysis screen only; no Rust command, schema, persistence/backup format, approved wording, model, prompt, clinical content, dependency or product decision changes.

Existing React and memory/Tauri adapters supply the real variations; no general state framework or speculative plugin interface is added. No automatic analysis, real journal/Keychain access or paid model test is needed. Earlier physical native acceptance remains open. Verification uses the existing 707 UI and 218 browser cases plus focused framework-free lifecycle and import-direction checks. Main specs need no content change when observed behavior remains identical; reconcile implementation documentation and evidence before PR merge.
