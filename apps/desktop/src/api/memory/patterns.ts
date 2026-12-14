// Synthetic browser counterpart. Native journal-core remains the production authority.
import type {
  CommandError,
  Entry,
  ErrorCode,
  PatternDifference,
  PatternGroup,
  PatternMetric,
  PatternRange,
  PatternReport,
  PatternsPort,
  PatternSlot,
  Slot,
} from "@through-the-days/contracts";
import type { Loaded, PersistedState } from "./context";
import { previewReport, fnv1a } from "../reading-preview";
import { calculateKeywords } from "../keyword-preview/calculation";
import { calculateGoal } from "../goal-preview/calculation";
import { previewCbtEvidence } from "../cbt-preview";
import { isJournalDate } from "../../domain/dates";

interface Context {
  load(): Loaded;
  requireReady(): void;
  nowUnix(): number;
  activeEntries(state: PersistedState): Entry[];
  failure(code: ErrorCode): CommandError;
}
const METHOD = "personal-patterns-v1";
const MINIMUM = 14;
export function createMemoryPatternsAdapter(c: Context): PatternsPort {
  const fail = (code: ErrorCode = "document"): never => {
    throw c.failure(code);
  };
  const read = () => {
    c.requireReady();
    return c.load().state;
  };
  function range(value: PatternRange) {
    if (
      !value ||
      !isJournalDate(value.from) ||
      !isJournalDate(value.to) ||
      value.from > value.to
    )
      fail("date");
    const days =
      (Date.parse(value.to + "T00:00:00Z") -
        Date.parse(value.from + "T00:00:00Z")) /
        86400000 +
      1;
    if (days > 36600) fail("date");
  }
  return {
    async patternOptions() {
      const { journal } = read();
      return {
        keywords: (journal.keywords?.keywords ?? [])
          .filter((k) => !k.hidden)
          .map((k) => ({
            id: k.id,
            revision: k.revision,
            term: k.term,
            hasFamily: !!k.forms.length,
          })),
        goals: (journal.goals ?? [])
          .filter((g) => g.definition.visibility.goals)
          .sort((a, b) => a.definition.id.localeCompare(b.definition.id))
          .map((g) => ({
            id: g.definition.id,
            revision: g.revision,
            title: g.definition.title,
          })),
      };
    },
    async personalPatterns(request) {
      const state = read(),
        now = c.nowUnix(),
        entries = c.activeEntries(state);
      const selected = request.keyword;
      const keyword = selected
        ? (state.journal.keywords?.keywords.find(
            (k) => k.id === selected.id && !k.hidden,
          ) ?? fail("notFound"))
        : null;
      if (keyword && selected && keyword.revision !== selected.revision)
        fail("conflict");
      if (selected && !["exact", "lexicalFamily"].includes(selected.method))
        fail();
      const grouping = request.grouping;
      const pick = (r: PatternRange) => {
        range(r);
        return entries.filter(
          (e) => e.includeInInsights && e.date >= r.from && e.date <= r.to,
        );
      };
      let first: PatternRange, second: PatternRange, a: Entry[], b: Entry[];
      if (grouping.kind === "periods") {
        first = grouping.first;
        second = grouping.second;
        range(first);
        range(second);
        if (!(first.to < second.from || second.to < first.from)) fail("date");
        a = pick(first);
        b = pick(second);
      } else if (grouping.kind === "activity") {
        if (
          request.goal ||
          [...grouping.category].length > 80 ||
          /[\u0000-\u001f\u007f-\u009f]/u.test(grouping.category)
        )
          fail();
        first = second = grouping.range;
        const all = pick(first),
          has = (e: Entry) =>
            e.actions.some(
              (action) =>
                !grouping.category || action.category === grouping.category,
            );
        a = all.filter(has);
        b = all.filter((e) => !has(e));
      } else return fail();
      const sources = [...a, ...b].map((e) => [e.id, e.revision]);
      const planSources: unknown[] = [];
      function slot(values: Entry[], r: PatternRange, s: Slot): PatternSlot {
        const entries = values.filter((e) => e.slot === s);
        const report = previewReport(entries, r);
        const lexical =
          keyword && selected
            ? calculateKeywords(
                entries,
                {
                  ...r,
                  selection: {
                    kind: "saved",
                    id: keyword.id,
                    method: selected.method,
                  },
                },
                keyword,
                selected.method,
              )
            : null;
        const source = entries[0];
        return {
          slot: s,
          entries: report.entries,
          recordedDates: report.recordedDays,
          calendarDays: report.calendarDays,
          actions: report.actions,
          wins: report.wins,
          mood: report.mood,
          energy: report.energy,
          pride: report.pride,
          progress: report.progress,
          firstSource: source
            ? { id: source.id, date: source.date, slot: source.slot }
            : null,
          keyword: lexical
            ? {
                counts: lexical.counts,
                wordDates: lexical.days.filter((d) => d.words > 0).length,
                algorithm: lexical.algorithm,
                tokenization: lexical.tokenization,
                normalization: lexical.normalization,
                offsets: lexical.offsets,
              }
            : null,
        };
      }
      function group(values: Entry[], r: PatternRange): PatternGroup {
        let goal = null;
        if (request.goal) {
          const current =
            state.journal.goals?.find(
              (g) =>
                g.definition.id === request.goal?.id &&
                g.definition.visibility.goals,
            ) ?? fail("notFound");
          if (current.revision !== request.goal.revision) fail("conflict");
          goal = calculateGoal(current, now, r.to);
        }
        let outcomes = null;
        if (grouping.kind === "periods") {
          const plans = previewCbtEvidence(
            state.journal,
            entries,
            r.from,
            r.to,
          ).plans;
          const distinct = [...new Map(plans.map((p) => [p.id, p])).values()];
          planSources.push(
            ...distinct.map((p) => [
              p.id,
              p.revision,
              p.sourceEntryRevision,
              p.sessionRevision,
              p.guidedExerciseRevision,
            ]),
          );
          outcomes = {
            plans: distinct.length,
            recordedDates: new Set(distinct.map((p) => p.date)).size,
            done: distinct.filter((p) => p.outcome === "done").length,
            partly: distinct.filter((p) => p.outcome === "partly").length,
            notYet: distinct.filter((p) => p.outcome === "notYet").length,
            noLongerRelevant: distinct.filter(
              (p) => p.outcome === "noLongerRelevant",
            ).length,
            unknown: distinct.filter((p) => p.outcome == null).length,
          };
        }
        return {
          range: r,
          slots: [slot(values, r, "morning"), slot(values, r, "evening")],
          goal,
          outcomes,
        };
      }
      const groups: [PatternGroup, PatternGroup] = [
        group(a, first),
        group(b, second),
      ];
      const differences: PatternDifference[] = [];
      const metrics: PatternMetric[] = [
        "mood",
        "energy",
        "pride",
        "progress",
        ...(keyword ? ["keywordRate" as const] : []),
      ];
      const observed = (
        s: PatternSlot,
        m: PatternMetric,
      ): [number, number | null] =>
        m === "keywordRate"
          ? [s.keyword?.wordDates ?? 0, s.keyword?.counts.perThousand ?? null]
          : [s[m].recordedDays, s[m].mean];
      for (const i of [0, 1] as const)
        for (const metric of metrics) {
          const [firstDates, firstValue] = observed(groups[0].slots[i], metric),
            [secondDates, secondValue] = observed(groups[1].slots[i], metric);
          differences.push({
            slot: groups[0].slots[i].slot,
            metric,
            firstDates,
            secondDates,
            difference:
              firstDates >= MINIMUM &&
              secondDates >= MINIMUM &&
              firstValue !== null &&
              secondValue !== null
                ? secondValue - firstValue
                : null,
          });
        }
      const report: PatternReport = {
        method: METHOD,
        minimumRecordedDays: MINIMUM,
        groups,
        differences,
        generatedAt: now,
        keyword:
          keyword && selected
            ? {
                id: keyword.id,
                revision: keyword.revision,
                term: keyword.term,
                method: selected.method,
                terms: [
                  keyword.term,
                  ...(selected.method === "lexicalFamily" ? keyword.forms : []),
                ],
              }
            : null,
        sourceFingerprint: fnv1a(
          JSON.stringify([METHOD, request, sources, planSources, groups]),
        )
          .toString(16)
          .padStart(8, "0")
          .repeat(8),
      };
      return report;
    },
  };
}
