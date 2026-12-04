## Why

Seven open issues (#145–#151) reproduce against main: journal analysis can hide focused content and discard authored choices; background flushes show leave-only warnings; startup retry misses remembered backup credentials; schema classification admits incomplete databases; privacy disclosures omit delivered CBT/ACT surfaces and records; abandoned writing corrections can outlive their view or journal replacement. These defects affect existing delivered behavior and need focused regression coverage before further milestones.

## What Changes

- Preserve unchanged analysis previews, results, citations and target focus during background freshness checks; invalidate changed evidence immediately and protect edited targets and their manual exercise/date choices.
- Distinguish opportunistic background flushes from explicit leaving and destructive actions, without creating unconfirmed practice records.
- Rejoin normal remembered-passphrase startup after an owner-lock retry and refuse structurally incomplete supported schemas before writes.
- Describe both providers, their independent evaluated surfaces, transient and saved AI content, complete journal inventories and independent backup retention accurately in privacy, restore and erasure UI.
- Cancel pending Claude corrections when their view is abandoned and cancel both providers before journal replacement or erasure; ignore late responses.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cbt-journal-analysis`: stable background verification and protection of authored target choices (#145, #146).
- `desktop-shell`: quiet background flushing of unconfirmed creation drafts (#147).
- `local-data-protection`: remembered credential recovery and accurate complete recovery/erasure disclosure (#148, #149).
- `local-persistence`: complete version-specific structure before opening or migrating (#150).
- `ai-providers`: accurate surface, consent and retention disclosures (#149).
- `writing-corrections`: cancellation when abandoning a view or replacing journal data (#151).

## Impact

Changes are confined to existing React analysis/settings/correction flows, flush coordination, native startup and cancellation, and journal schema classification, with synthetic UI and Rust regressions. No schema version, provider, prompt, model gate, automatic analysis, clinical content or new product decision is introduced. Existing decisions D-006–D-009, D-016 and D-018–D-031 continue to apply. Implementation uses the delivered journal/CBT/ACT foundations; it does not close their remaining physical native acceptance or unevaluated-model work. The proposed engineering choices are described in design.md and become delivered claims only after verification and specification reconciliation.

## Requirement references

- `ai-providers`: README_THROUGH_THE_DAYS.md §§18.5–18.8; D-018–D-025, D-030–D-031; issue #149.
- `cbt-journal-analysis`: README_THROUGH_THE_DAYS.md §§18.1, 18.5–18.8; D-020–D-025, D-030–D-031; issues #145–#146.
- `desktop-shell`: README_THROUGH_THE_DAYS.md §§10–12; D-016; issue #147.
- `local-data-protection`: README_THROUGH_THE_DAYS.md §§10–12; D-006–D-009, D-016; issues #148–#149.
- `local-persistence`: README_THROUGH_THE_DAYS.md §§10–12; D-016, D-025, D-030; issue #150.
- `writing-corrections`: README_THROUGH_THE_DAYS.md §§4.4, 18.5; D-018–D-021; issue #151.
