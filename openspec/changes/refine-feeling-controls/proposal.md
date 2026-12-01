# Compact scores and an emotion cloud

## Why

The person clarified that the large mood and energy dials occupy too much space. They want discreet, compact scores and a separate four-quadrant emotion dial containing every emotion as a recognisable geometric bubble, rather than a family navigator followed by a list.

## What Changes

- Replace circular mood/energy instruments with compact numbered 0–10 controls, preserving descriptive text, explicit unanswered and zero states, Clear and keyboard selection. Energy retains its red-to-green progression.
- Place all 36 existing emotion words directly inside a four-quadrant cloud, each with a stable, individually identifiable geometric bubble filled with its family colour even before interaction. Hover/focus intensifies the fill and halo; explicit selection remains marked, and browsing records no answer.
- Give the emotion cloud enough room to remain readable, with responsive reflow and enlarged-text support instead of clipped words or horizontal scrolling.
- Preserve original descriptions, chosen/custom emotion text, independent scores, Morning/Evening identity, autosave and Gentle view.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `daily-check-in`: compact momentary scores and direct geometric emotion choices inside the four-family wheel.

## Impact

This refines the milestone-1 check-in presentation delivered by `improve-feeling-dials`; it depends on its existing score, vocabulary and entry-ownership contracts. D-027 records the confirmed user clarification of D-026. The layout, exact silhouettes and static staggering are engineering choices documented in the design, not new emotion semantics.

Affected surfaces are React check-in controls, their responsive workspace layout, public component/browser checks and the check-in specification. No storage/API/schema change, new dependency or AI request is needed. Non-goals are new vocabulary, automatic emotion inference, a combined or clinical grade, mandatory check-ins, or a global application redesign. No product decision remains unresolved for this scope. Original physical keyboard, VoiceOver and other native milestone acceptance remain open; this change does not close those tasks.
