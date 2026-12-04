---
status: accepted
date: 2026-12-02
---

# Keep ACT guided exercises distinct from legacy thought records

The delivered thought record has seven indexed answers, two intensity positions and a situation-based reading projection. Reusing its fields for ACT would change the meaning of saved answers and correction history. The decision is to retain that aggregate unchanged and introduce bounded guided-exercise aggregates with immutable template identities, keyed answers, their own revisions/history/trash and typed practice-attempt links.

This leaves two worksheet representations to support, so evidence, recovery and leave protection must dispatch by the actual record kind rather than treating the first answer as a situation. In return, earlier CBT records retain their semantics and ACT can use a reviewed three-to-five-step catalogue without becoming an arbitrary model-defined form builder. Finite committed actions still use the existing action-plan authority; guided exercises do not introduce a second plan, outcome or goal store.

The baseline was checked at 7367505: schema 6, vocabulary 2, backup format 1, seven legacy answers and three legacy exercise variants. The frozen schema-6 fixture passes a real SQLite/encrypted-backup probe. ACT is allocated schema 7 through the protected boundary in ADR 0005. D-031 confirms the bounded version-1 content. This decision does not itself execute a migration.
