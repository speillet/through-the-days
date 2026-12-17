import { addDays, isIsoDate } from "../../domain/dates";
import { documentText } from "../../domain/entry";
import { isActExercise } from "../../domain/guided";
import {
  ANALYSIS_STANCES,
  EXERCISES,
  HYPOTHESES,
  SOURCE_FIELDS,
} from "../../domain/practice";
import type {
  CbtAnalysisOutput,
  CbtApproach,
  CbtJournalSource,
  CbtPractice,
  CbtQuote,
  CbtSourceManifest,
  CbtSourceSelection,
} from "../practice-types";
import type { Entry } from "../types";
import { clone, fail } from "./shared";

function bounds(from: string, to: string) {
  if (
    !isIsoDate(from) ||
    !isIsoDate(to) ||
    from > to ||
    to > addDays(from, 13)
  ) {
    fail("date");
  }
}

export function journalSources(
  entries: readonly Entry[],
  from: string,
  to: string,
): CbtJournalSource[] {
  bounds(from, to);
  return entries
    .filter(
      (entry) =>
        entry.includeInInsights && entry.date >= from && entry.date <= to,
    )
    .sort(
      (a, b) => a.date.localeCompare(b.date) || (a.slot === "morning" ? -1 : 1),
    )
    .flatMap((entry) =>
      (Object.keys(SOURCE_FIELDS) as CbtJournalSource["field"][]).flatMap(
        (field) => {
          const text =
            field === "writing"
              ? documentText(entry.document)
              : entry.reflection[field];
          return text.trim()
            ? [
                {
                  entryId: entry.id,
                  revision: entry.revision,
                  date: entry.date,
                  slot: entry.slot,
                  field,
                  text,
                },
              ]
            : [];
        },
      ),
    );
}

export function sourceManifest(
  entries: readonly Entry[],
  selections: CbtSourceSelection[],
): CbtSourceManifest {
  if (!selections.length || selections.length > 196) fail("cbt");
  const seen = new Set<string>();
  const sources = selections
    .map((selection) => {
      if (seen.has(`${selection.entryId}:${selection.field}`)) fail("cbt");
      seen.add(`${selection.entryId}:${selection.field}`);
      const entry =
        entries.find((entry) => entry.id === selection.entryId) ??
        fail("notFound");
      if (entry.revision !== selection.revision) fail("conflict");
      if (
        !entry.includeInInsights ||
        !Object.hasOwn(SOURCE_FIELDS, selection.field)
      ) {
        fail("cbt");
      }
      const text =
        selection.field === "writing"
          ? documentText(entry.document)
          : entry.reflection[selection.field];
      if (!text.trim()) fail("cbt");
      return { ...selection, date: entry.date, slot: entry.slot, text };
    })
    .sort(
      (a, b) =>
        a.date.localeCompare(b.date) ||
        (a.slot === b.slot
          ? Object.keys(SOURCE_FIELDS).indexOf(a.field) -
            Object.keys(SOURCE_FIELDS).indexOf(b.field)
          : a.slot === "morning"
            ? -1
            : 1),
    );
  bounds(sources[0].date, sources.at(-1)!.date);
  const remote = sources.map((source, index) => ({
    source: `source-${index + 1}`,
    date: source.date,
    slot: source.slot,
    field: source.field,
    text: source.text,
  }));
  const bytes = new TextEncoder().encode(JSON.stringify(remote)).length;
  if (
    bytes > 24_000 ||
    new Set(sources.map((source) => source.entryId)).size > 28
  ) {
    fail("cbt");
  }
  let hash = 2166136261;
  for (const value of JSON.stringify(sources)) {
    hash = Math.imul(hash ^ value.charCodeAt(0), 16777619);
  }
  return {
    sources,
    fingerprint: `preview-${hash >>> 0}`,
    characters: sources.reduce(
      (sum, source) => sum + Array.from(source.text).length,
      0,
    ),
    days: new Set(sources.map((source) => source.date)).size,
    bytes,
  };
}

export function visible(path: CbtPractice, entries: Entry[]): CbtPractice {
  path = clone(path);
  if (path.analysis) {
    try {
      sourceManifest(
        entries,
        path.analysis.sources.map((source) => source.selection),
      );
    } catch {
      path.analysis = null;
      if (path.targetOrigin === "aiAccepted") path.target = "";
    }
  }
  return path;
}

export function checkedOutput(
  input: CbtAnalysisOutput,
  manifest: CbtSourceManifest,
  approach: CbtApproach,
): CbtAnalysisOutput {
  const allowed = (value: object, keys: string[]) =>
    Object.keys(value).every((key) => keys.includes(key));
  if (
    !input ||
    !allowed(input, ["acuteSupport", "stance", "hypotheses"]) ||
    typeof input.acuteSupport !== "boolean" ||
    !Object.hasOwn(ANALYSIS_STANCES, input.stance) ||
    !Array.isArray(input.hypotheses) ||
    input.hypotheses.length > 2 ||
    new Set(input.hypotheses.map((hypothesis) => hypothesis.kind)).size !==
      input.hypotheses.length ||
    (input.acuteSupport &&
      (input.stance !== "pause" || input.hypotheses.length)) ||
    input.hypotheses.length > 0 !== (input.stance === "explore")
  ) {
    fail("aiInvalidOutput");
  }
  const source = (quote: CbtQuote) =>
    manifest.sources[Number(quote.source.replace("source-", "")) - 1];
  for (const hypothesis of input.hypotheses) {
    if (
      !allowed(hypothesis, [
        "kind",
        "recurring",
        "evidence",
        "qualifying",
        "cycle",
        "exercises",
      ]) ||
      !Object.hasOwn(HYPOTHESES, hypothesis.kind) ||
      hypothesis.evidence.length < 1 ||
      hypothesis.evidence.length > 4 ||
      hypothesis.qualifying.length > 2 ||
      hypothesis.exercises.length < 1 ||
      hypothesis.exercises.length > 2 ||
      hypothesis.exercises.some((id) => !Object.hasOwn(EXERCISES, id) || id === "copingEstimate" || id === "positiveEvidence") ||
      hypothesis.exercises.some((id) =>
        approach === "cbt"
          ? !!isActExercise(id)
          : approach === "act"
            ? !isActExercise(id)
            : false,
      ) ||
      new Set(hypothesis.exercises).size !== hypothesis.exercises.length
    ) {
      fail("aiInvalidOutput");
    }
    if (
      !allowed(hypothesis.cycle, [
        "situation",
        "thought",
        "feeling",
        "response",
        "shortTerm",
        "longerTerm",
      ])
    ) {
      fail("aiInvalidOutput");
    }
    const quotes = [
      ...hypothesis.evidence,
      ...hypothesis.qualifying,
      ...Object.values(hypothesis.cycle).filter(
        (quote): quote is CbtQuote => quote !== null,
      ),
    ];
    for (const quote of quotes) {
      if (
        !allowed(quote, ["source", "quote"]) ||
        !/^source-[1-9]\d*$/.test(quote.source) ||
        !source(quote) ||
        !quote.quote.trim() ||
        Array.from(quote.quote).length > 280 ||
        !source(quote).text.includes(quote.quote)
      ) {
        fail("aiInvalidOutput");
      }
    }
    const identity = (quote: CbtQuote) =>
      JSON.stringify([quote.source, quote.quote]);
    if (
      new Set(quotes.map(identity)).size > 6 ||
      new Set(hypothesis.evidence.map(identity)).size !==
        hypothesis.evidence.length ||
      new Set(hypothesis.qualifying.map(identity)).size !==
        hypothesis.qualifying.length ||
      hypothesis.qualifying.some((quote) =>
        hypothesis.evidence.some(
          (evidence) => identity(quote) === identity(evidence),
        ),
      )
    ) {
      fail("aiInvalidOutput");
    }
    if (
      hypothesis.kind !== "actExperience" &&
      (["avoidance", "rumination"].includes(hypothesis.kind)
        ? hypothesis.cycle.response
        : hypothesis.cycle.thought) === null
    ) {
      fail("aiInvalidOutput");
    }
    hypothesis.recurring =
      new Set(hypothesis.evidence.map((quote) => source(quote).date)).size >= 2;
  }
  return input;
}
