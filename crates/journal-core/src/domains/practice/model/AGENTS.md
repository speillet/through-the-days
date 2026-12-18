# Practice aggregate models

This directory owns authored plan/path/reflection fields, validation, update invariants, the shared reflection status, immutable reviewed catalogue and civil-time policy.

- Keep these modules free of SQLite, `Journal`, filesystem, provider and platform adapters.
- Preserve existing serde field names, defaults, omission rules and public exports from `action_plans`/`paths`/`cbt`/`guided`.
- A path's review clock must not depend on the action-plan aggregate. Both use `schedule`.
- Legacy thought records retain seven fixed answers and retained-prompt provenance; guided records retain immutable template identity and bounded keyed answers. Do not combine them into a generic form engine.
- Both reflection models use `reflection_status` directly. `catalog` depends on exercise vocabulary, not an authored record or storage adapter; keep reviewed asset contents unchanged.
- Guided update outcomes distinguish an exact lost-reply acknowledgement from a new revision. Opaque identity reservation/deletion and initial source checks remain transactional application responsibilities.
- Preserve a saved instant when local time and zone are unchanged; reject ambiguous/nonexistent newly chosen times.
- Source resolution, revision admission, transactions, histories, retry identities and typed links stay in the application/persistence authority.
- The application checks revision admission before source lookup; aggregate acknowledgement also validates its revision invariant.
- Test observable behavior through public `Journal` with temporary SQLite: `cargo test -p journal-core --test cbt --test cbt_practice --test guided --test act_compatibility --locked`.
- The renderer architecture suite enforces these import rules; do not replace behavioral tests with private-method tests.
