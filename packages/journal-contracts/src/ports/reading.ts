import type {
  Milestone,
  ReadingReport,
  SearchRequest,
  WeeklyReview,
  Entry,
} from "../types";

/** Read models and authored review records derived from saved journal entries. */
export interface ReadingPort {
  searchEntries(request: SearchRequest): Promise<Entry[]>;
  readingReport(request: SearchRequest): Promise<ReadingReport>;
  weeklyReview(date: string): Promise<WeeklyReview>;
  saveWeeklyNotes(
    date: string,
    notes: string,
    revision: number,
  ): Promise<WeeklyReview>;
  generateWeeklySummary(date: string): Promise<WeeklyReview>;
  clearReadingSummaries(): Promise<void>;
  listMilestones(): Promise<Milestone[]>;
  saveMilestone(milestone: Milestone): Promise<Milestone>;
  deleteMilestone(id: string, revision: number): Promise<void>;
}
