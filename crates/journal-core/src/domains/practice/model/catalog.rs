//! Reviewed immutable reflection definitions and lookup, independent of authored records.
use practice_models::CbtExercise;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedStep {
    pub key: String,
    pub label: String,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedTemplate {
    pub id: String,
    pub exercise: CbtExercise,
    pub title: String,
    pub purpose: String,
    pub steps: Vec<GuidedStep>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuidedCatalog {
    pub version: u32,
    pub framing: String,
    pub templates: Vec<GuidedTemplate>,
}
impl GuidedCatalog {
    pub fn template(&self, id: &str) -> Option<&GuidedTemplate> {
        self.templates.iter().find(|template| template.id == id)
    }
}
/// The exact reviewed immutable registry is shared with the renderer.
pub fn guided_catalog() -> &'static GuidedCatalog {
    static CATALOG: OnceLock<GuidedCatalog> = OnceLock::new();
    CATALOG.get_or_init(parse_catalog)
}
#[expect(
    clippy::expect_used,
    reason = "compiled-in first-party registry is checked through the public template/save/recovery tests"
)]
fn parse_catalog() -> GuidedCatalog {
    // Keep the original voluntary-exit framing and immutable ACT definitions intact.
    // Each UI catalogue presents the reviewed framing from its corresponding asset.
    let mut catalog: GuidedCatalog =
        serde_json::from_str(include_str!("../../../../assets/act-templates.json"))
            .expect("the bundled ACT registry is valid");
    let cbt: GuidedCatalog =
        serde_json::from_str(include_str!("../../../../assets/cbt-templates.json"))
            .expect("the bundled CBT registry is valid");
    catalog.templates.extend(cbt.templates);
    catalog
}
