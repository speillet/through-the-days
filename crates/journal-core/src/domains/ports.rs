use crate::{CbtEvidence, Entry, Error, Journal, ReadingReport, SearchRequest};

pub(crate) trait EntryReader {
    fn active_entries(&self) -> Result<Vec<Entry>, Error>;
    fn active_entry(&self, id: &str) -> Result<Entry, Error>;
}

pub(crate) trait ReadingReader {
    fn reading_entries(
        &self,
        request: &SearchRequest,
    ) -> Result<(ReadingReport, Vec<Entry>), Error>;
}

pub(crate) trait PracticeEvidenceReader {
    fn practice_evidence(&self, from: &str, to: &str) -> Result<CbtEvidence, Error>;
}

impl EntryReader for Journal {
    fn active_entries(&self) -> Result<Vec<Entry>, Error> {
        self.list()
    }

    fn active_entry(&self, id: &str) -> Result<Entry, Error> {
        self.get(id)
    }
}

impl ReadingReader for Journal {
    fn reading_entries(
        &self,
        request: &SearchRequest,
    ) -> Result<(ReadingReport, Vec<Entry>), Error> {
        self.reading_report_and_entries(request)
    }
}

impl PracticeEvidenceReader for Journal {
    fn practice_evidence(&self, from: &str, to: &str) -> Result<CbtEvidence, Error> {
        self.cbt_evidence(from, to)
    }
}

/// Reading may consult authored tag annotations without importing their storage adapter.
pub(crate) trait TagReader {
    fn tag_library(&self) -> Result<crate::TagLibrary, Error>;
}
impl TagReader for Journal {
    fn tag_library(&self) -> Result<crate::TagLibrary, Error> {
        self.tags()
    }
}
