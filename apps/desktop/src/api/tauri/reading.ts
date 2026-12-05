import type { ReadingPort } from "../ports/reading";
import type { Entry, Milestone, ReadingReport, WeeklyReview } from "../types";
import { call } from "./shared";

export function createReadingAdapter(): ReadingPort {
  return {
    searchEntries: (request) => call<Entry[]>("search_entries", { request }),
    readingReport: (request) =>
      call<ReadingReport>("reading_report", { request }),
    weeklyReview: (date) => call<WeeklyReview>("weekly_review", { date }),
    saveWeeklyNotes: (date, notes, revision) =>
      call<WeeklyReview>("save_weekly_notes", { date, notes, revision }),
    generateWeeklySummary: (date) =>
      call<WeeklyReview>("generate_weekly_summary", { date }),
    clearReadingSummaries: async () => {
      await call<null>("clear_reading_summaries");
    },
    listMilestones: () => call<Milestone[]>("list_milestones"),
    saveMilestone: (milestone) =>
      call<Milestone>("save_milestone", { milestone }),
    deleteMilestone: async (id, revision) => {
      await call<null>("delete_milestone", { id, revision });
    },
  };
}
