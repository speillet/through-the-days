# Practice domain

This directory owns CBT worksheets, ACT guided records, action plans, journal source manifests, hypotheses, evidence and dated practice paths.

- Preserve independent authored answers, source provenance, optimistic revisions and 30-day trash.
- Keep generated AI hypotheses separate from authored targets and outcomes.
- Do not import Tauri, provider HTTP/Keychain code or renderer modules.
- Read `GLOSSARY.md`, `docs/cbt-journal-practice.md` and `docs/act-practices.md` for cross-record invariants.
- Focused checks: `cargo test -p journal-core --test cbt --test cbt_practice --test guided --locked`.
- Do not replace a bounded worksheet with a generic exercise engine.
