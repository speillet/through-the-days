use journal_core::{Entry, Error, Journal, Milestone, ReadingReport, SearchRequest, WeeklyReview};

pub(crate) struct ReadingService;

impl ReadingService {
    pub(crate) fn search(journal: &Journal, request: &SearchRequest) -> Result<Vec<Entry>, Error> {
        journal.search(request)
    }

    pub(crate) fn report(
        journal: &Journal,
        request: &SearchRequest,
    ) -> Result<ReadingReport, Error> {
        journal.reading_report(request)
    }

    pub(crate) fn weekly_review(journal: &Journal, date: &str) -> Result<WeeklyReview, Error> {
        journal.weekly_review(date)
    }

    pub(crate) fn save_weekly_notes(
        journal: &Journal,
        date: &str,
        notes: &str,
        revision: u32,
    ) -> Result<WeeklyReview, Error> {
        journal.save_weekly_notes(date, notes, revision)
    }

    pub(crate) fn generate_summary(journal: &Journal, date: &str) -> Result<WeeklyReview, Error> {
        journal.generate_weekly_summary(date)
    }

    pub(crate) fn clear_summaries(journal: &Journal) -> Result<(), Error> {
        journal.clear_reading_summaries()
    }

    pub(crate) fn milestones(journal: &Journal) -> Result<Vec<Milestone>, Error> {
        journal.milestones()
    }

    pub(crate) fn save_milestone(
        journal: &Journal,
        milestone: Milestone,
    ) -> Result<Milestone, Error> {
        journal.save_milestone(milestone)
    }

    pub(crate) fn delete_milestone(
        journal: &Journal,
        id: &str,
        revision: u32,
    ) -> Result<(), Error> {
        journal.delete_milestone(id, revision)
    }
}
