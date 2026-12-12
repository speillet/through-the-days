---
status: accepted
date: 2026-12-12
---

# Retain semantic associations without copying journal passages

A person chooses a topic and specific permitted source fields. An interpretation
is a proposed association, distinct from a literal match or a self-reported event.
Source consent belongs to each bounded request, not to the saved keyword.

The provider chooses original passage identities and finite relation/confidence
labels. The journal computes offsets and quotations. This prevents a generated
quotation from becoming evidence and keeps retained review metadata independent
of provider-authored prose. A dedicated model/prompt/schema evaluation controls
activation; other assistant surfaces cannot approve semantic sending.

Saved runs retain selection revisions, method versions and separately editable
review choices. The source catalogue is rebuilt only for an unchanged permitted
selection. Invalidating the whole run is deliberately conservative: some still
valid passages disappear after one source changes, in exchange for preserving
the original context and denominator rather than publishing a partial old claim.

Schema 11 stores these records separately from the keyword library and journal
aggregate. Journal writes never read semantic metadata. Content-free UUID
identities survive deletion and encrypted recovery so retries cannot recreate
removed runs; even a ledger-only journal needs a safety copy before replacement.
This adds a protected migration and retains some source identity metadata, while
avoiding copied private source text and a second journal/provider authority.
