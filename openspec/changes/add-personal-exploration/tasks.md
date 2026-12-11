# Tasks for explore tags, keywords, and independent goals

Status: local tags, approved suggestions, keyword counts/families and versioned rescans are implemented and verified (5/8 tasks). Goals remain; conditional imported-source acceptance depends on phase 5. D-038 resolves O-006 and D-039 keeps semantic AI separate. ADR 0009 records the checked counting rules.

## 1. Scope and first usable slice

- [x] 1.1 Deliver manual entry/date tags with rename, merge, and source-linked filtering. Verify with tag rename/merge/source-filter tests; include the slice's tests and relevant documentation.
- [x] 1.2 Add explicit approval for suggestions and preserve annotation origin. Verify with approval and annotation-origin tests; include the slice's tests and relevant documentation.

## 2. Core behavior

- [x] 2.1 Specify normalization and offsets; deliver exact counts and matches per 1,000 words using known-count fixtures. Verify with known-count fixtures and documented normalization/offset rules; include the slice's tests and relevant documentation.
- [x] 2.2 Add approved lexical families separately labelled from exact matching, including reindex invalidation (D-039; semantic topics are tracked in add-semantic-topic-exploration). Verify with separate-method and stale-match invalidation tests; include the slice's tests and relevant documentation.

## 3. Derived behavior and resilience

- [ ] 3.1 Choose goal units and deliver independent avoid/reduce/build modes with retained history. Verify with recorded time-unit decision and independent-mode tests; include the slice's tests and relevant documentation.
- [ ] 3.2 Verify manual lapse confirmation, undo/correction, visibility controls, and non-mutation by imported or analysed text. Verify with lapse correction, privacy visibility, and import non-mutation tests; include the slice's tests and relevant documentation.

## 4. Versioned comparisons

- [x] 4.1 Verify that rescanning a synthetic corpus after dictionary changes creates distinct versioned run metadata, preserves visibility/deletion controls, and does not mix exact, lexical-family, or self-reported event counts. Document the shared calculation contract consumed by later personal-patterns views.

## Workflow follow-up

- Archive only after all tracked work is delivered and its verification evidence is recorded.
- Confirm the archived main specifications describe the delivered behavior; keep later milestones as separate changes.

## 5. Conditional imported-source acceptance

- [ ] 5.1 After phase 5 delivers supported conversation import, verify Journal/ChatGPT/Both corpus selection, multilingual coverage and reimport invalidation against the shared keyword contract. This dependency is not part of local phase-4 delivery (D-039) and must not be advertised as working before import exists.
