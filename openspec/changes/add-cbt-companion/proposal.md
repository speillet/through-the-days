# Add optional guided reflection and CBT support

## Why

The person can choose a structured reflection or manageable action without depending on a model or having their journal interpreted automatically.

## What Changes

- Deliver milestone 3 (product-roadmap phase 3): manual exercises and experiments first, then optional AI; expanded templates belong to the separate expand-cbt-exercise-library P2 change.
- Ship manual exercises first; add optional CBT suggestions only after manual workflows work, through the providers the person connects with their own key (add-ai-providers-and-corrections, D-018). Keep source authorship, consent, and user control visible.
- Require supportive, non-sycophantic dialogue across every in-app LLM: challenge evidenced errors, calibrate uncertainty, and correct respectfully rather than agreeing to please (D-008).
- Keep the proposal and its tasks visibly unimplemented until verification.

## Capabilities

### New Capabilities

- cbt-worksheets: Offline exercises and existing action plans extended with predictions, observed outcomes, lessons, and neutral review.

The shared llm-assistance policy moved to add-ai-providers-and-corrections, whose writing corrections ship first; CBT suggestions follow it.

### Modified Capabilities

- weekly-reviews: Extend the delivered local review with separate worksheet counts and explicit experiment outcomes after manual CBT records exist. The reading milestone keeps unavailable exercise counts explicit until then.

## Impact

Dependencies: build-offline-journal; add-journal-reading is the preceding product milestone. CBT suggestions depend on add-ai-providers-and-corrections for providers, keys, model choice and the shared policy.

Sources: README_THROUGH_THE_DAYS.md §§18–20 and 13 phase 3; appendix INT-03/09 (§§5, 11) and §13.4.

Out of scope: Diagnosis, treatment promises, hidden reasoning disclosure, automatic journal rewriting, automatic score changes, or automatic goal resets.

Open decisions: Confirm original-exercise wording and experiment revision/deletion policy when implementing that slice. Resolve O-005 and the exact provider/output limits before enabling an adapter. Confirm reminder and follow-up behavior during the exercise prototype.

Status: draft planning baseline derived from the README and recorded user decisions; no application implementation is claimed.
