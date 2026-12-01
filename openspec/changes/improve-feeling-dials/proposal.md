# More inviting feeling controls

## Why

The person requests a friendlier visual check-in with dials for the day's feelings and energy, including a red-to-green energy gradient. The existing linear score tiles and long emotion list offer little visual orientation.

## What Changes

- Present mood and energy as clear circular dials, with numbered choices, a readable current value and an explicit unanswered state.
- Use a red-to-green progression for energy, with neutral descriptive language and no health/performance grade.
- Add a four-family emotion wheel that helps reach the existing original emotion words without choosing an answer on the person's behalf.
- Preserve native keyboard controls, visible focus, descriptions, independent values, Clear, Morning/Evening separation and Gentle view.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `daily-check-in`: visual, accessible mood/energy dials and an emotion-family wheel for the existing optional reflection.

## Impact

React check-in controls and styles, existing component/browser acceptance, and the check-in specification. No storage/API/schema change, new dependency or AI request is needed. D-010/D-011 remain authoritative for independent nullable scores and emotion words. Physical VoiceOver acceptance from the original milestone remains open.
