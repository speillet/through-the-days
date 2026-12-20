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

/// Read-only lexical evidence; comparing a saved definition must not append a run.
pub(crate) trait KeywordEvidenceReader {
    fn visible_keywords(&self) -> Result<Vec<crate::Keyword>, Error>;
    fn keyword_evidence(
        &self,
        entries: Vec<Entry>,
        request: &crate::KeywordRequest,
        revision: u32,
    ) -> Result<crate::KeywordReport, Error>;
}
impl KeywordEvidenceReader for Journal {
    fn visible_keywords(&self) -> Result<Vec<crate::Keyword>, Error> {
        self.reading_keywords()
    }
    fn keyword_evidence(
        &self,
        entries: Vec<Entry>,
        request: &crate::KeywordRequest,
        revision: u32,
    ) -> Result<crate::KeywordReport, Error> {
        self.reading_keyword_evidence(entries, request, revision)
    }
}

/// Explicitly selected goal snapshots retain the goal authority's units and visibility.
pub(crate) trait GoalEvidenceReader {
    fn visible_goals(&self) -> Result<Vec<crate::Goal>, Error>;
    fn goal_evidence(
        &self,
        id: &str,
        revision: u32,
        date: &str,
        now: i64,
    ) -> Result<Option<crate::GoalReport>, Error>;
}

/// Freshness-checked semantic projections; Reading never decodes stored runs.
pub(crate) trait SemanticEvidenceReader {
    fn topic_keywords(&self) -> Result<Vec<crate::Keyword>, Error>;
    fn topic_runs(&self, query: &crate::TopicRecallQuery) -> Result<Vec<TopicEvidence>, Error>;
}
pub(crate) struct TopicEvidence {
    pub run: crate::SemanticRun,
    pub current: bool,
    pub sources: Vec<(String, crate::SemanticSourceChoice)>,
    pub passages: Vec<crate::SemanticPassage>,
}
impl SemanticEvidenceReader for Journal {
    fn topic_keywords(&self) -> Result<Vec<crate::Keyword>, Error> {
        self.reading_topic_keywords()
    }
    fn topic_runs(&self, query: &crate::TopicRecallQuery) -> Result<Vec<TopicEvidence>, Error> {
        self.reading_topic_evidence(query)
    }
}
impl GoalEvidenceReader for Journal {
    fn visible_goals(&self) -> Result<Vec<crate::Goal>, Error> {
        self.reading_goals()
    }
    fn goal_evidence(
        &self,
        id: &str,
        revision: u32,
        date: &str,
        now: i64,
    ) -> Result<Option<crate::GoalReport>, Error> {
        self.reading_goal_evidence(id, revision, date, now)
    }
}
