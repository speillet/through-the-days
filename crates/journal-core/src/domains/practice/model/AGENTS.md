# Practice aggregate models

This directory owns action-plan/path fields, validation, acknowledged-update invariants and their shared civil-time policy.

- Keep these modules free of SQLite, `Journal`, filesystem, provider and platform adapters.
- Preserve existing serde field names, defaults, omission rules and public exports from `action_plans`/`paths`.
- A path's review clock must not depend on the action-plan aggregate. Both use `schedule`.
- Preserve a saved instant when local time and zone are unchanged; reject ambiguous/nonexistent newly chosen times.
- Source resolution, revision admission, transactions, histories, retry identities and typed links stay in the application/persistence authority.
- The application checks revision admission before source lookup; aggregate acknowledgement also validates its revision invariant.
- Test observable behavior through public `Journal` with temporary SQLite: `cargo test -p journal-core --test cbt --test cbt_practice --test guided --test act_compatibility --locked`.
- The renderer architecture suite enforces these import rules; do not replace behavioral tests with private-method tests.
