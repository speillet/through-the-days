# Compact scores and an emotion cloud

## Why

The person clarified that the large mood and energy dials occupy too much space. They want discreet, compact scores and a four-quadrant emotion cloud containing every word as a recognisable geometric bubble. Their 2 December follow-up makes writing the first surface and asks for a smaller cloud below it.

## What Changes

- Replace circular mood/energy instruments with compact numbered 0–10 controls, preserving descriptive text, explicit unanswered and zero states, Clear and keyboard selection. Energy retains its red-to-green progression.
- Place all 36 existing emotion words directly inside a four-quadrant cloud, each with a stable, individually identifiable geometric bubble filled with its family colour even before interaction. Hover/focus intensifies the fill and halo; explicit selection remains marked, and browsing records no answer.
- Put the entry's writing area above the optional check-in in visual, document and keyboard order across writing depths and Gentle view.
- Reduce the cloud's visual footprint below writing, keeping all 36 words readable and directly reachable through responsive reflow and enlarged-text support instead of clipped words or horizontal scrolling. The verified engineering layout uses a 35rem (560px) cloud maximum rather than 44rem; exact dimensions remain a design choice.
- Preserve original descriptions, chosen/custom emotion text, independent scores, Morning/Evening identity, autosave and Gentle view.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `daily-check-in`: compact momentary scores, direct geometric emotion choices inside a smaller four-family wheel, and writing before optional reflection in the entry workspace.

## Impact

This refines the milestone-1 check-in presentation delivered by `improve-feeling-dials`; it depends on its existing score, vocabulary and entry-ownership contracts. D-027 records the confirmed user clarification of D-026. D-028 adds the confirmed writing-first order and smaller cloud. Exact dimensions, layout thresholds, silhouettes and static staggering are engineering choices documented in the design, not new emotion semantics. The first four tasks record the 1 December implementation; the follow-up tasks carry their own 2 December verification rather than reusing the larger layout's evidence.

Affected surfaces are React check-in controls, their responsive workspace layout, public component/browser checks and the check-in specification. No storage/API/schema change, new dependency or AI request is needed. Non-goals are new vocabulary, automatic emotion inference, a combined or clinical grade, mandatory check-ins, or a global application redesign. No product decision remains unresolved for this scope. Original physical keyboard, VoiceOver and other native milestone acceptance remain open; this change does not close those tasks.

The later `expand-emotion-vocabulary` implementation supersedes the original wheel's catalogue size and discovery view while preserving its original 36 overview shapes. This active change's modified wheel block is reconciled to that verified 72-word behavior so a later archive cannot drop search/family scenarios. Original physical acceptance tasks remain unchecked; the earlier 36-word measurements alone do not verify the expansion.
