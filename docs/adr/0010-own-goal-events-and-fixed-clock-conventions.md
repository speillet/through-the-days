---
status: accepted
date: 2026-12-11
---

# Own goal events and retain their clock convention

A goal owns explicit self-reports independently of journal text, annotations,
keyword matching and AI interpretation. Its report calculation is shared across
permitted surfaces; none of those content domains can reset it. Per-goal revisions
prevent one goal’s edit from conflicting with another’s history.

D-038 chooses completed 24-hour intervals by default. Local calendar days remain
an explicit alternative. Retain the IANA zone with the goal, reject ambiguous or
nonexistent local input as existing action plans do, and freeze mode/zone/unit
once events exist. This trades an automatic reinterpretation setting for stable,
auditable history. A changed tracking convention can use a separate goal.

Schema 10 persists goal aggregates and content-free UUID tombstones. Idempotent
creation/event retries return current state, including subsequent undo; deletion
cannot be undone by a delayed request. Canonical encrypted recovery retains
these identities. No second database or derived mutable counter authority is
introduced. Historical periods and milestones are calculated from retained
explicit events; correction audit stores former timing, amount and state without
duplicating old private notes. See the public goal and recovery tests and
[independent goals](../independent-goals.md).
