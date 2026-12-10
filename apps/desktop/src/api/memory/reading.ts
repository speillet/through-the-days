import { matchesTag, emptyTagLibrary } from "../../domain/tags";
import type { SearchRequest } from "../types";
import { addDays, isIsoDate, isoWeekStart } from "../../domain/dates";
import type { ReadingPort } from "../ports/reading";
import {
  filterPreviewEntries,
  localSummary,
  previewFingerprint,
  previewReport,
  previewWeek,
} from "../reading-preview";
import type { CommandError, Entry, ErrorCode, Milestone } from "../types";
import type { Loaded, PersistedState } from "./context";
import { previewCbtEvidence } from "../cbt-preview";

const UUID =
  /^(?:urn:uuid:)?(?:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|\{[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\}|[0-9a-f]{32})$/i;

export interface MemoryReadingContext {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  failure(code: ErrorCode): CommandError;
  activeEntries(state: PersistedState): Entry[];
}

export function createMemoryReadingAdapter(
  context: MemoryReadingContext,
): ReadingPort {
  const { load, commit, requireReady, failure, activeEntries } = context;
  const selected = (request: SearchRequest) => {
    const state = load().state;
    return activeEntries(state).filter((entry) => !request.tagId || matchesTag(state.journal.tags ?? emptyTagLibrary(), request.tagId, entry));
  };
  return {
    async searchEntries(request) {
      return filterPreviewEntries(selected(request), request);
    },

    async readingReport(request) {
      return previewReport(selected(request), request);
    },

    async weeklyReview(date) {
      const state = load().state;
      const entries = activeEntries(state);
      const start = isoWeekStart(date);
      return previewWeek(
        entries,
        date,
        state.journal.weeklyReviews?.[start],
        previewCbtEvidence(state.journal, entries, start, addDays(start, 6)),
      );
    },

    async saveWeeklyNotes(date, notes, revision) {
      const loaded = load();
      const entries = activeEntries(loaded.state);
      const week = isoWeekStart(date);
      const records = (loaded.state.journal.weeklyReviews ??= {});
      const current = records[week] ?? {
        weekStart: week,
        notes: "",
        revision: 0,
        summary: null,
        fingerprint: null,
      };
      if (revision !== current.revision) throw failure("conflict");
      records[week] = { ...current, notes, revision: revision + 1 };
      const review = previewWeek(
        entries,
        date,
        records[week],
        previewCbtEvidence(
          loaded.state.journal,
          entries,
          week,
          addDays(week, 6),
        ),
      );
      commit(loaded);
      return review;
    },

    async generateWeeklySummary(date) {
      const loaded = load();
      const entries = activeEntries(loaded.state);
      const week = isoWeekStart(date);
      const records = (loaded.state.journal.weeklyReviews ??= {});
      const current = records[week] ?? {
        weekStart: week,
        notes: "",
        revision: 0,
        summary: null,
        fingerprint: null,
      };
      const view = previewWeek(
        entries,
        date,
        current,
        previewCbtEvidence(
          loaded.state.journal,
          entries,
          week,
          addDays(week, 6),
        ),
      );
      records[week] = {
        ...current,
        revision: Math.max(current.revision, 1),
        summary: localSummary(view.report, view.cbt),
        fingerprint: previewFingerprint(
          entries,
          view.weekStart,
          view.weekEnd,
          view.cbt,
        ),
      };
      const review = previewWeek(
        entries,
        date,
        records[week],
        previewCbtEvidence(
          loaded.state.journal,
          entries,
          week,
          addDays(week, 6),
        ),
      );
      commit(loaded);
      return review;
    },

    async clearReadingSummaries() {
      requireReady();
      const loaded = load();
      for (const review of Object.values(
        loaded.state.journal.weeklyReviews ?? {},
      )) {
        review.summary = null;
        review.fingerprint = null;
      }
      commit(loaded);
    },

    async listMilestones() {
      requireReady();
      return (
        load().state.journal.milestones?.map((milestone) => ({
          ...milestone,
        })) ?? []
      );
    },

    async saveMilestone(milestone) {
      requireReady();
      if (!isIsoDate(milestone.date)) throw failure("date");
      if (!UUID.test(milestone.id) || !milestone.title.trim())
        throw failure("document");
      const loaded = load();
      const records = (loaded.state.journal.milestones ??= []);
      const current = records.find((item) => item.id === milestone.id);
      if ((current?.revision ?? 0) !== milestone.revision)
        throw failure("conflict");
      const saved: Milestone = {
        ...milestone,
        revision: milestone.revision + 1,
      };
      loaded.state.journal.milestones = [
        ...records.filter((item) => item.id !== milestone.id),
        saved,
      ].sort((a, b) => a.date.localeCompare(b.date));
      commit(loaded);
      return saved;
    },

    async deleteMilestone(id, revision) {
      requireReady();
      const loaded = load();
      const records = loaded.state.journal.milestones ?? [];
      if (
        !records.some(
          (milestone) => milestone.id === id && milestone.revision === revision,
        )
      ) {
        throw failure("conflict");
      }
      loaded.state.journal.milestones = records.filter(
        (milestone) => milestone.id !== id,
      );
      commit(loaded);
    },
  };
}
