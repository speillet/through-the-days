# Practice models crate

This crate owns bounded journal-analysis vocabulary and pure CBT/ACT hypothesis shape checks.

- Do not depend on journal-core, SQLite, Tauri, providers or HTTP.
- Source citation validity against saved journal revisions belongs to journal-core.
- Preserve serde wire names and the bounded quote/exercise cardinalities.
- Validate with `cargo test -p practice-models --locked`.
- Product copy and unsupported conclusions remain governed by the shared LLM-assistance policy.
