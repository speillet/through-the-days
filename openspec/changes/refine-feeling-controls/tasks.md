# Compact scores and emotion cloud implementation

## 1. Compact scores with existing entry ownership

- [x] 1.1 Replace mood/energy dials with compact native 0–10 choices, descriptive selection/missing states, energy gradient and Clear; retain pride/progress and verify existing public Check-in zero, independent-save, keyboard and Gentle behavior against the documented score contract.

Verification: the implementation run passes all 610 interface cases; the focused 27 Check-in/Gentle cases pass after the focus-description correction. Existing score, Clear, independent-save and Gentle assertions are retained.

## 2. Direct geometric emotion choices

- [x] 2.1 Place all 36 original words in stable, distinct geometric bubbles inside their four labelled quadrants, with responsive feeling-stage space, hover/focus/selected illumination, descriptions and non-colour selection; update the public Check-in/browser cases to verify all words remain directly reachable, browsing records no answer, explicit mismatched choices persist, and custom text/Gentle behavior is retained.

Verification: all 158 compiled WebKit/Chromium cases pass, including the journey that clicks all 36 bubble centres in each engine. The final focused writing run passes 14/14 after the fill/focus updates. The public focus-description regression fails before correction and passes afterward in the 27-case Check-in/Gentle run. Direct narrow 720×560, enlarged-text and dark checks reach every word without horizontal overflow.

## 3. Integrated visual and application verification

- [x] 3.1 Inspect actual light/dark, narrow, enlarged-text, forced-colour and reduced-motion rendering, pointer target centres and native keyboard choices; run TypeScript, relevant interface/browser regressions and the frontend/macOS build, recording actual software evidence while leaving original physical native acceptance open.

Verification: actual light/dark, 720×560 at 150% text, forced-colour/reduced-motion and selected-word captures pass. All 36 targets remain reachable; narrow enlarged targets measure at least 132×78px without label overflow. Text-to-fill contrast is at least 8.41:1 light, 5.07:1 dark and 5.65:1 active. TypeScript, browser native-radio keyboard zero → ArrowRight 1 → Clear and energy 10 pass. Final debug/release bundles include the last forced-colour/centre corrections, both builds and strict codesign verification pass, and all ten native smoke launches pass with disposable journals. Physical-key/VoiceOver/hardware-offline milestone acceptance remains open.

## 4. Final specification reconciliation

- [x] 4.1 Reconcile the final diff with D-027, this proposal/design, README, status and acceptance coverage; sync only verified check-in behavior into main specs, run strict and archived specification validation, and prepare the feature commit/PR with evidence and explicit remaining native acceptance limits.

Verification: the final daily-check-in delta is synced to main specs, with the compact-score requirement rename and direct filled-bubble wheel behavior. README, D-027, design, status and acceptance coverage match the verified result; the concrete PR body records the same scope, checks and native acceptance limits. Main-spec and strict all-item validation pass, archived validation finds no archived changes, and diff checks pass. No change is archived by this work.
