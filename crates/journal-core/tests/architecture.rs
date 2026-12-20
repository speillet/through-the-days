#![allow(
    clippy::unwrap_used,
    reason = "missing architecture source fails the test"
)]

use std::{fs, path::Path};

const PURE_DOMAIN_KERNELS: &[&str] = &[
    "domains/journal/model.rs",
    "domains/journal/source_fields.rs",
    "domains/exploration/tags.rs",
    "domains/goals/model.rs",
    "domains/goals/calculation.rs",
    "domains/exploration/keywords.rs",
    "domains/exploration/keyword_calculation.rs",
    "domains/exploration/semantic/model.rs",
    "domains/journal/emotions.rs",
    "domains/practice/hypotheses.rs",
];

#[test]
fn domain_kernels_do_not_depend_on_sqlite_storage() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in PURE_DOMAIN_KERNELS {
        let source = fs::read_to_string(source_root.join(file)).unwrap();
        let forbidden = [
            "rusqlite::",
            "crate::store",
            "crate::schema",
            "crate::recovery",
        ];
        let violations: Vec<_> = forbidden
            .into_iter()
            .filter(|dependency| source.contains(dependency))
            .collect();
        assert!(
            violations.is_empty(),
            "{file} depends on persistence internals: {violations:?}"
        );
    }
}
