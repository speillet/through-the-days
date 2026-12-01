# Add optional guided reflection and CBT support

## Why

The person can choose a structured reflection or manageable action without depending on a model or having their journal interpreted automatically.

## What Changes

- Deliver milestone 3 (product-roadmap phase 3): manual exercises and experiments first, then optional AI; expanded templates belong to the separate expand-cbt-exercise-library P2 change.
- Ship manual exercises first; add optional CBT suggestions only after manual workflows work, through the providers the person connects with their own key (add-ai-providers-and-corrections, D-018). Keep source authorship, consent, and user control visible.
- Require supportive, non-sycophantic dialogue across every in-app LLM: challenge evidenced errors, calibrate uncertainty, and correct respectfully rather than agreeing to please (D-008).
- Deliver verified manual and bounded OpenAI slices while keeping unverified Weekly Review integration and native manual acceptance explicit.

## Capabilities

### New Capabilities

- cbt-worksheets: Offline exercises and existing action plans extended with predictions, observed outcomes, lessons, and neutral review.
- cbt-ai-assistance: Consent for one answer, evaluated English prompt selection, separate approved annotations and verified French human support.

The shared llm-assistance policy moved to add-ai-providers-and-corrections, whose writing corrections ship first; CBT suggestions follow it.

### Modified Capabilities

- weekly-reviews: Separate worksheet counts and explicit experiment outcomes, reusing chosen dates, source permissions and summary freshness.
- personal-timeline: An optional CBT source layer with saved-record navigation and deletion/exclusion propagation.

## Impact

Dependencies: build-offline-journal; add-journal-reading is the preceding product milestone. CBT suggestions depend on add-ai-providers-and-corrections for providers, keys, model choice and the shared policy.

Sources: README_THROUGH_THE_DAYS.md §§18–20 and 13 phase 3; appendix INT-03/09 (§§5, 11) and §13.4.

Out of scope: Diagnosis, treatment promises, hidden reasoning disclosure, automatic journal rewriting, automatic score changes, or automatic goal resets.

Confirmed on 25 November 2026: D-013 fixes the original seven-step wording, D-014 fixes restorable trash and correction history for worksheets/plans, and D-015 fixes the single opt-in internal review reminder. D-022 selects France for CBT support. The prototype uses a bounded small OpenAI snapshot with live synthetic evidence; crisis interpretation by mechanical writing corrections remains open.

Status: manual implementation authorised on 25 November; continued CBT development and small OpenAI tests authorised on 29 November 2026. Verified slices are documented in docs/cbt-development.md. Weekly Review and timeline integration are implemented; manual native acceptance remains open and the change stays active.
