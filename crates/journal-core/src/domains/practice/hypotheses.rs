//! Reviewable interpretation vocabulary and source-citation validation.

use crate::{CbtSourceManifest, Error};
pub use practice_models::{
    CbtAnalysisApproach, CbtApproach, CbtCycle, CbtExercise, CbtHypothesis, CbtHypothesisKind,
    CbtQuote,
};
use std::collections::HashSet;

pub trait CbtHypothesisValidation {
    fn validate_sources(&self, manifest: &CbtSourceManifest) -> Result<(), Error>;
}

impl CbtHypothesisValidation for CbtHypothesis {
    fn validate_sources(&self, manifest: &CbtSourceManifest) -> Result<(), Error> {
        self.validate_shape().map_err(|_| Error::Cbt)?;
        let sources = manifest.remote_sources();
        for citation in self.quotes() {
            let source = sources
                .iter()
                .find(|source| source.source == citation.source)
                .ok_or(Error::Cbt)?;
            if !source.text.contains(&citation.quote) {
                return Err(Error::Cbt);
            }
        }
        let dates = self
            .evidence
            .iter()
            .filter_map(|q| sources.iter().find(|source| source.source == q.source))
            .map(|source| &source.date)
            .collect::<HashSet<_>>();
        if self.recurring && dates.len() < 2 {
            return Err(Error::Cbt);
        }
        Ok(())
    }
}
