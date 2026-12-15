// Synthetic read-only counterpart; semantic ownership supplies current source evidence.
import type {
  TopicRecallPort,
  TopicRecallReport,
  TopicRecallExcerpt,
  TopicRecallQuery,
  TopicRecallChoice,
  CommandError,
  ErrorCode,
} from "@through-the-days/contracts";
import type { TopicRecallEvidence } from "./semantic";
import { isJournalDate } from "../../domain/dates";
import { memoryUuid } from "./memories-validation";
interface Reader {
  choices(): TopicRecallChoice[];
  topic(id: string): TopicRecallChoice | undefined;
  evidence(query: TopicRecallQuery): TopicRecallEvidence[];
  failure(code: ErrorCode): CommandError;
}
export function createMemoryTopicRecallAdapter(c: Reader): TopicRecallPort {
  return {
    async topicRecallOptions() {
      return c.choices();
    },
    async recallTopic(query) {
      if (
        !query ||
        Object.keys(query).sort().join() !== "from,keywordId,slot,to" ||
        !memoryUuid(query.keywordId) ||
        ![null, "morning", "evening"].includes(query.slot)
      )
        throw c.failure("memory");
      if (
        !isJournalDate(query.from) ||
        !isJournalDate(query.to) ||
        query.from > query.to
      )
        throw c.failure("date");
      const days =
        Math.round((Date.parse(query.to) - Date.parse(query.from)) / 86400000) +
        1;
      if (days > 36600) throw c.failure("date");
      const topic = c.topic(query.keywordId);
      if (!topic) throw c.failure("notFound");
      const report: TopicRecallReport = {
        query,
        topicTerm: topic.term,
        topicRevision: topic.revision,
        method: "reviewed-topics-v1",
        offsets: "utf16-code-units-half-open-field-v1",
        coverage: {
          calendarDays: days,
          currentAnalyses: 0,
          unavailableAnalyses: 0,
          selectedFields: 0,
          selectedEntries: 0,
          selectedDates: 0,
          selectedWords: 0,
          matchingPassages: 0,
          matchingEntries: 0,
          matchingDates: 0,
        },
        excerpts: [],
      };
      const fields = new Set<string>(),
        entries = new Set<string>(),
        dates = new Set<string>(),
        spans = new Map<string, TopicRecallExcerpt>();
      for (const view of c.evidence(query)) {
        if (!view.current) {
          report.coverage.unavailableAnalyses++;
          continue;
        }
        const sources = view.sources.filter(
          ([, s]) =>
            s.date >= query.from &&
            s.date <= query.to &&
            (!query.slot || s.slot === query.slot),
        );
        if (!sources.length) continue;
        report.coverage.currentAnalyses++;
        for (const [, s] of sources) {
          const key = JSON.stringify(s.selection);
          if (!fields.has(key)) {
            fields.add(key);
            entries.add(s.selection.entryId);
            dates.add(s.date);
            report.coverage.selectedWords += s.words;
          }
        }
        for (const passage of view.passages) {
          const reviewed = view.run.matches.find(
            (m) =>
              m.interpretation.passageId === passage.id &&
              m.review === "accepted",
          );
          const source = sources.find(([id]) => id === passage.sourceId)?.[1];
          if (!reviewed || !source) continue;
          const pointer = {
            entryId: source.selection.entryId,
            entryRevision: source.selection.revision,
            field: source.selection.field,
            startOffset: passage.startOffset,
            endOffset: passage.endOffset,
          };
          const key = JSON.stringify(pointer),
            old = spans.get(key);
          const analysis = {
            id: view.run.id,
            revision: view.run.revision,
            createdAt: view.run.createdAt,
            method: view.run.method,
            relation: reviewed.interpretation.relation,
            confidence: reviewed.interpretation.confidence,
            review: "accepted" as const,
          };
          if (old) {
            if (old.quote !== passage.quote) throw c.failure("semantic");
            old.analyses.push(analysis);
          } else
            spans.set(key, {
              source: pointer,
              date: source.date,
              slot: source.slot,
              label: source.label,
              quote: passage.quote,
              analyses: [analysis],
            });
        }
      }
      const all = [...spans.values()];
      Object.assign(report.coverage, {
        selectedFields: fields.size,
        selectedEntries: entries.size,
        selectedDates: dates.size,
        matchingPassages: all.length,
        matchingEntries: new Set(all.map((e) => e.source.entryId)).size,
        matchingDates: new Set(all.map((e) => e.date)).size,
      });
      all.sort(
        (a, b) =>
          b.date.localeCompare(a.date) ||
          Number(a.slot === "evening") - Number(b.slot === "evening") ||
          a.source.field.localeCompare(b.source.field) ||
          a.source.startOffset - b.source.startOffset,
      );
      report.excerpts = all.slice(0, 5);
      return report;
    },
  };
}
