---
status: proposed
date: 2026-12-02
---

# Keep ACT guided exercises distinct from legacy thought records

The delivered thought record has seven indexed answers, two intensity positions and a situation-based reading projection. Reusing its fields for ACT would change the meaning of saved answers and correction history. The proposal is to retain that aggregate unchanged and introduce bounded guided-exercise aggregates with immutable template identities, keyed answers, their own revisions/history/trash and typed practice-attempt links.

This leaves two worksheet representations to support, so evidence, recovery and leave protection must dispatch by the actual record kind rather than treating the first answer as a situation. In return, earlier CBT records retain their semantics and ACT can use a reviewed three-to-five-step catalogue without becoming an arbitrary model-defined form builder. Finite committed actions still use the existing action-plan authority; guided exercises do not introduce a second plan, outcome or goal store.

This is a proposed design for add-act-practices, not an executed migration. It depends on the protected reader-version boundary in ADR 0005 and must be checked against the actual schema before implementation.
