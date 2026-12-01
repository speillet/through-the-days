# Feeling dials design

## Context

The existing ScoreScale uses native radio groups for independent nullable scores. EmotionPicker offers 36 original words in four families, descriptive text, Clear and another-emotion input. The check-in sits in a 280–340px column on wide screens. D-010/D-011/D-026 and the existing Gentle-view contract remain controlling constraints.

## Goals / Non-Goals

Goals: make selecting current feelings/energy more inviting; show the requested red-to-green energy progression; retain clear words, optional input, keyboard access and acknowledged autosave.

Non-goals: new scales, a clinical interpretation, a combined score, altered vocabulary, AI, storage changes or a global visual redesign.

## Decisions

- Use two 270-degree dials, stacked in the existing narrow column. Retain the native numbered radio inputs on the arc, current number/meaning in the centre and Clear below. Pride/progress keep their existing linear scales. Null displays Not recorded, with no selected radio or filled progress; zero remains an explicit answer.
- Keep the app's Paper `#f9fafc`, Ink `#25314a`, Iris `#5755a4` and existing system/Charter typography. Dial colour travels through coral `#c2413b`, amber `#b68123` and sage `#2a7a58`. Use SVG-local gradients across arc segments, rather than a linear gradient whose direction would misrepresent a circular progression. Colour only reinforces numbered/textual selection.
- Add a four-family wheel using the existing coral/amber/blue/mint family tokens. Labelled native buttons move focus to the appropriate word group; all words remain available. No family click writes journal data. The centre names the explicitly chosen word or invites choosing one. This avoids crowding 36 full English words around a small wheel or hiding existing options.
- Preserve the current public control callbacks and entry authority. No API/migration is needed; a failed save retains the same pending input. Reuse scoped useId values for SVG references and input labels. Native radios retain arrow-key behavior; wheel buttons use normal keyboard activation. Decorative arcs are hidden from assistive technology.
- Adapt to narrow containers/text enlargement, preserve reduced-motion/high-contrast behavior and use no perpetual animation. In Gentle view the numeric dials stay hidden and word choice remains usable.

## Risks / Trade-offs

The dials increase vertical height in the check-in column; writing remains independently accessible through Write directly. Red/green can imply judgment, so endpoint wording remains descriptive and existing neutral 5 semantics are retained. The wheel is a family navigator rather than 36 tiny targets. Screenshot inspection, existing public check-in/component and compiled browser journeys verify these choices; physical VoiceOver acceptance remains explicitly unclaimed.

## Verification and rollback

Use the established public UI boundaries: rendered Check-in plus the JournalApi acknowledgement, and the compiled browser app for keyboard, both appearances, enlarged text, narrow layout and automated accessibility. Do not test geometry helpers or duplicate colour formulas. Exercise original saved-value/clear/Gentle/reopen tests and the new family-navigation case. This presentation-only change can be reverted without data conversion.
