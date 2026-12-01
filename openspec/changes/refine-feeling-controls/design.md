# Compact scores and an emotion cloud design

## Context

See proposal.md for the requested refinement. The delivered score controls are independent nullable native 0–10 radio strips. The versioned vocabulary contains 36 English words, nine in each existing family, with descriptions and a separate custom-text answer. D-027 gave the feeling stage a wide cloud surface, up to 44rem, while other stages and Quick Check-in retained the narrow sidebar. D-028 now asks for writing above every available check-in and a smaller cloud beneath it.

D-010/D-011 govern score independence, neutral 5 and emotion-word ownership; the source requirements are README_THROUGH_THE_DAYS.md §§4.2, 5, 11.2 and 14.1. D-027 clarifies D-026's desired presentation. D-028's writing order and smaller size have their own 2 December evidence below, separate from the historical 1 December baseline. Existing physical keyboard and VoiceOver milestone acceptance remains open.

## Goals / Non-Goals

**Goals:** put writing first, make optional reflection compact below it, give each word a stable visual identity, and retain native form behavior, reading comfort and the existing journal authority.

**Non-Goals:** infer or correct emotions from scores, adopt another app's vocabulary or artwork, move entry ownership into presentation state, change the completion rule, or alter unrelated workspace views.

## Decisions

The score and bubble choices below retain the verified D-027 behavior. The revised workspace order and dimensions are engineering choices checked against D-028's separate evidence.

- Replace mood/energy arcs with slim rows of numbered native radio choices and a readable current-value/meaning summary. A restrained red–amber–green accent reinforces energy; missing input has no selected radio or invented midpoint. Keep Clear and existing labels/accessible names. A slider was considered but would need extra state to avoid presenting an unanswered value as 5; native radio choices preserve the existing public interaction contracts. Pride/progress retain their established controls.
- Put the 36 existing native emotion radios directly in the four quadrant groups: unpleasant/high upper left, pleasant/high upper right, unpleasant/low lower left and pleasant/low lower right. The wheel replaces family-only navigation and the duplicate word list. Keep the existing group names, word descriptions, selected-word summary and another-emotion field. The wheel's geometry describes vocabulary families, never an enforced classification of the person's score combination.
- Assign each emotion a stable geometric silhouette and position. Use original vector shapes: sharper outlines for the high-energy side and gentler curves for lower energy, varied within every family so words remain individually recognisable. Shapes aid visual recognition without claiming that geometry diagnoses a feeling. [How We Feel's design account](https://howwefeel.substack.com/p/we-feelgrateful) is a reference for abstract geometric emotion forms; retain this app's vocabulary and original geometry.
- Render bubble backgrounds as decorative vectors or pseudo-elements behind upright labels. Keep clipping and decorative transforms away from the actual input, text and focus ring. The user's follow-up requires colour inside every shape at rest: mix 40% of its family colour with the current page background for an always-visible tinted fill. Pointer hover, keyboard focus and selection use the full family fill with dark ink and a family-coloured halo; explicit selection also retains a check/border/bold marker after the pointer leaves. Theme-aware text colours must remain readable on both soft and strong family fills. Forced-colour mode uses system colours for controls and selection instead of preserving decorative tints. Stable staggering evokes a floating cloud without continuous animation or moving targets.
- Put the writing-area element before the check-in element in the entry workspace's source order and use a vertically stacked writing-then-check-in layout. Do not rely on CSS-only visual reordering: screen readers and Tab navigation must encounter the writing area's controls before reflection controls. Apply the same order to Quick Check-in, Daily Journal, Deep Reflection and Gentle view wherever a check-in remains available. Focus mode still hides nonessential panels under its existing contract. Remove the earlier sidebar, sticky and feeling-only workspace overrides; D-028 supersedes that positioning.
- Below writing, cap the cloud at 35rem (560px at the normal root text size), reduced from 44rem (704px), while retaining the existing 13px normal emotion text. This verified engineering choice leaves room for longer words; a few bubble widths/positions accommodate selected labels without shrinking the type. Activate circular placement only when the picker has at least 35rem; narrower/enlarged layouts use natural two-by-two quadrants and wrapping bubbles that grow vertically. On roomy feeling panels, the 55rem threshold accommodates approximately 18rem of scores, 35rem of cloud and a 2rem gap. Keep both controls below writing without a modal or extra opening step. Do not clip focus/targets to force the smaller diameter. Gentle view hides numerical controls and retains word choice.
- Preserve existing callbacks and autosave ownership. Hover/focus updates only temporary description presentation, with no EntryChange or journal write. Explicit choices use the existing independent entry changes. No transaction, API, schema, provider or migration boundary changes.

## Risks / Trade-offs

- **36 words consume space** → cap the cloud more tightly without shrinking legibility; use responsive vertical growth when a small circle cannot fit all words and targets.
- **Distinct shapes crowd or overlap** → keep decorative geometry within separate input targets; inspect every bubble's pointer centre, focus, clipping and layout at narrow/enlarged sizes.
- **Colour can imply judgment or become illegible** → retain neutral/descriptive wording, numbers, labels and non-colour selection markers; inspect light/dark and forced-colour rendering.
- **A cloud can create distracting motion** → use stable placement and user-triggered illumination only; respect reduced motion.

## Verification and rollback

### Verified D-028 follow-up on 2 December

The public Today keyboard case fails before the writing element is moved and passes after the DOM reorder. The 610-case interface and 158-case compiled WebKit/Chromium suites pass; a final focused writing/small-window run passes 24/24 after the selected-label geometry correction. Browser assertions verify document and vertical writing-before-check-in order at normal/narrow widths, Quick Check-in, Daily Journal, Deep Reflection, Gentle view and 150% text. Existing writing, autosave, independent-answer and navigation/reopen assertions remain intact.

Actual normal-size rendering measures the cloud at 560px, down from about 702px in the baseline capture, with unchanged 13px word text. All 36 centre-point selections pass without selected labels wrapping; the smallest wide target measures 78×42px. Pairwise comparison of all 36 actual input rectangles at that size finds zero overlaps with a 0.5px tolerance. At 720×560 with dark appearance and 150% text, all 36 centre-point selections pass, writing ends above the check-in's top edge, there is no horizontal overflow and the smallest target measures 132×78px. Forced-colour/reduced-motion inspection keeps selected Discouraged on one readable line. These are measurements of the smaller layout, independent of the historical figures below.

Latest debug/release builds and strict codesign verification pass, as do all ten native smoke launches using disposable development journals. The main daily-check-in spec and its Purpose now reflect the verified writing-first order; original physical-key, VoiceOver and hardware-offline acceptance remains open.

### Verified 1 December baseline

Use the established public Check-in plus JournalApi acknowledgement and compiled-browser boundaries. Preserve the existing zero/Clear, independent scores, native radio keyboard, Morning/Evening restart, custom emotion and Gentle assertions. Replace the family-navigation-specific case with all-words-in-cloud and hover/focus-without-save coverage; verify explicit mismatched-word selection still persists. Browser inspection covers all target centres, light/dark, narrow layout, enlarged text, forced colours and reduced motion. Build the actual frontend/macOS bundle without opening a personal journal. Physical native acceptance remains unclaimed.

Verified software evidence includes the 610-case interface run, 27 focused Check-in/Gentle cases and 158 compiled WebKit/Chromium cases. A final focused writing run passes 14/14 after the fill/focus updates. The description regression first failed and then passed after preserving the keyboard-focused word when another hovered word is left. Both browser engines exercise pointer selection at all 36 bubble centres; direct 720×560, 150%-text and dark pointer checks also reach every word without horizontal overflow or label clipping. At the narrow enlarged setting the smallest measured bubble target is 132×78px.

Actual fill/text measurements give minimum contrast ratios of 8.41:1 in light mode, 5.07:1 in dark mode and 5.65:1 for active bubbles. Forced-colour/reduced-motion inspection exposed a system backplate over selected text; retaining explicit adjustment on the text/check layers corrects it, and the final capture shows a readable selected word. The centre summary has its own page-coloured backing to keep quadrant axes out of the text. Browser keyboard checks using native radios pass zero → ArrowRight 1 → Clear and energy 10. Final debug/release bundles include the forced-colour/centre corrections and pass strict codesign verification; all ten isolated native smoke launches pass with disposable journals.

Rollback is a presentation-only revert; no data conversion or record removal is necessary. The change remains active, with original physical native milestone acceptance explicitly open.
