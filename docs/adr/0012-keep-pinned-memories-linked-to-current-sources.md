---
status: accepted
date: 2026-12-12
---

# Keep pinned memories linked to current sources

Looking Back uses the journal's existing disposable FTS search implementation.
A pin stores the person's chosen title and an immutable source revision, field
fingerprint and text range. It resolves a quotation only while that same source
is active and permitted. Editing or excluding the source deliberately removes
the quote even if some wording would still match. This favours current consent
and exact provenance over preserving an attractive but outdated memory.

Copying excerpts into cards would make source deletion unreliable. Automatically
reattaching an old card to revised wording could silently change its meaning.
The source pointer therefore stays fixed; the person can pin a new passage.

Schema 12 stores cards independently of journal aggregates. Content-free creation
identities survive card deletion and encrypted recovery so delayed retries cannot
resurrect a card. Even an identity-only journal requires a native safety backup
before replacement. This costs a protected migration and retains some identity
metadata, while avoiding a second source-text archive. Journal writes do not
decode cards, so damaged derived metadata cannot block saving original writing.
