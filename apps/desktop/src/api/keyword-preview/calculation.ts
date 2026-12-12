// Synthetic browser counterpart of the native pure calculation; journal-core is the production authority.
import type {
  Entry,
  Keyword,
  KeywordDay,
  KeywordMatch,
  KeywordMethod,
  KeywordReport,
  KeywordRequest,
} from "@through-the-days/contracts";
import { documentText } from "../../domain/entry";
import {
  KEYWORD_ALGORITHM,
  KEYWORD_OFFSETS,
  KEYWORD_TOKENIZATION,
  keywordNormalization,
  normalizeKeyword,
} from "../../domain/keywords";
import { isJournalDate } from "../../domain/dates";

const UNSPACED =
  /[\u0e01-\u0e30\u0e32\u0e33\u0e40-\u0e46\u1100-\u11ff\u3005-\u3007\u3021-\u3029\u3038-\u303b\u3041-\u30ff\u3131-\u318e\u31f0-\u31ff\u3400-\u4dbf\u4e00-\u9fff\ua960-\ua97f\uac00-\ud7ff\uf900-\ufaff\uff66-\uffdc\u{1aff0}-\u{1b16f}\u{20000}-\u{3ffff}]/u;
const root = (text: string) => /^[\p{Alphabetic}\p{N}]/u.test(text);
const units = (text: string) => [
  ...new Intl.Segmenter("en-GB", { granularity: "grapheme" }).segment(text),
];
function words(text: string): [number, number][] {
  const parts = units(text);
  const result: [number, number][] = [];
  let pending: [number, number] | null = null;
  for (const [i, part] of parts.entries()) {
    const start = part.index;
    const end = start + part.segment.length;
    if (root(part.segment) && UNSPACED.test([...part.segment][0])) {
      if (pending) result.push(pending);
      pending = null;
      result.push([start, end]);
    } else if (root(part.segment)) {
      if (pending) pending[1] = end;
      else pending = [start, end];
    } else if (
      (part.segment === "'" || part.segment === "’") &&
      pending &&
      parts[i + 1] &&
      root(parts[i + 1].segment) &&
      !UNSPACED.test([...parts[i + 1].segment][0])
    )
      pending[1] = end;
    else {
      if (pending) result.push(pending);
      pending = null;
    }
  }
  if (pending) result.push(pending);
  return result;
}
function folded(text: string, sensitive: boolean) {
  let offset = 0;
  return [...text].flatMap((character) => {
    const start = offset;
    offset += character.length;
    return [...normalizeKeyword(character, sensitive)].map((value) => ({
      value,
      start,
      end: offset,
    }));
  });
}
function occurrences(
  text: string,
  spans: [number, number][],
  terms: string[],
  sensitive: boolean,
) {
  const source = folded(text, sensitive);
  const candidates: { start: number; end: number; term: string }[] = [];
  const boundary = (point: number) =>
    !spans.some(([start, end]) => point > start && point < end);
  for (const term of terms) {
    const query = [...normalizeKeyword(term, sensitive)];
    for (let i = 0; i + query.length <= source.length; i += 1) {
      if (!query.every((c, n) => source[i + n].value === c)) continue;
      const start = source[i].start;
      const end = source[i + query.length - 1].end;
      if (
        source[i - 1]?.start === start ||
        source[i + query.length]?.start ===
          source[i + query.length - 1].start ||
        !boundary(start) ||
        !boundary(end)
      )
        continue;
      candidates.push({ start, end, term });
    }
  }
  candidates.sort(
    (a, b) =>
      a.start - b.start || b.end - a.end || a.term.localeCompare(b.term),
  );
  let end = 0;
  return candidates.filter((candidate) => {
    if (candidate.start < end) return false;
    end = candidate.end;
    return true;
  });
}
export function fields(entry: Entry): [string, string, string][] {
  const r = entry.reflection;
  return [
    ["title", "Title", entry.title],
    ["writing", "Writing", documentText(entry.document)],
    ["intention", "Today's intention", r.intention],
    ["proudOf", "What I'm proud of", r.proudOf],
    ["difficulty", "Main difficulty", r.difficulty],
    ["nextStep", "Next small step", r.nextStep],
    ["helped", "What helped", r.helped],
    ["learned", "What I learned", r.learned],
    ["anotherEmotion", "Your emotion word", entry.anotherEmotion],
    ...entry.actions.map((a): [string, string, string] => [
      `action:${a.id}`,
      "Reported action",
      a.text,
    ]),
    ...entry.wins
      .filter((w) => w.includeInInsights)
      .map((w): [string, string, string] => [
        `win:${w.id}`,
        "Small win",
        w.text,
      ]),
  ];
}
/** Synthetic invalidation fingerprint; real SQLite reports use SHA-256. */
function fingerprint(value: string) {
  let hash = 2166136261;
  for (const c of value)
    hash = Math.imul(hash ^ c.codePointAt(0)!, 16777619) >>> 0;
  return hash.toString(16).padStart(8, "0").repeat(8);
}
export function calculateKeywords(
  entries: Entry[],
  request: KeywordRequest,
  keyword: Keyword,
  method: KeywordMethod,
): KeywordReport {
  if (
    !isJournalDate(request.from) ||
    !isJournalDate(request.to) ||
    request.to < request.from
  )
    throw new Error("date");
  const calendarDays =
    Math.round(
      (Date.parse(`${request.to}T00:00:00Z`) -
        Date.parse(`${request.from}T00:00:00Z`)) /
        86400000,
    ) + 1;
  const eligible = entries
    .filter(
      (e) =>
        e.includeInInsights && e.date >= request.from && e.date <= request.to,
    )
    .sort(
      (a, b) =>
        a.date.localeCompare(b.date) ||
        Number(a.slot === "evening") - Number(b.slot === "evening"),
    );
  const terms = [
    keyword.term,
    ...(method === "lexicalFamily" ? keyword.forms : []),
  ];
  const days = new Map<string, KeywordDay>();
  const matches: KeywordMatch[] = [];
  const source: unknown[] = [];
  for (const entry of eligible) {
    const day = days.get(entry.date) ?? {
      date: entry.date,
      occurrences: 0,
      words: 0,
      entries: 0,
    };
    days.set(entry.date, day);
    day.entries += 1;
    for (const [field, label, text] of fields(entry)) {
      const spans = words(text);
      day.words += spans.length;
      for (const found of occurrences(
        text,
        spans,
        terms,
        keyword.caseSensitive,
      )) {
        const prefix = [...text.slice(0, found.start)].slice(-64).join("");
        const suffix = [...text.slice(found.end)].slice(0, 64).join("");
        const quote = text.slice(found.start, found.end);
        matches.push({
          entryId: entry.id,
          entryRevision: entry.revision,
          date: entry.date,
          slot: entry.slot,
          field,
          label,
          startOffset: found.start,
          endOffset: found.end,
          quote,
          excerpt: prefix + quote + suffix,
          excerptStartOffset: found.start - prefix.length,
          term: found.term,
        });
        day.occurrences += 1;
      }
      source.push([entry.id, entry.revision, field, text]);
    }
  }
  const wordCount = [...days.values()].reduce((sum, day) => sum + day.words, 0);
  return {
    from: request.from,
    to: request.to,
    method,
    algorithm: KEYWORD_ALGORITHM,
    tokenization: KEYWORD_TOKENIZATION,
    normalization: keywordNormalization(keyword.caseSensitive),
    offsets: KEYWORD_OFFSETS,
    source: "journal",
    sourceFingerprint: fingerprint(JSON.stringify(source)),
    sourceRevisions: eligible
      .map((e) => ({ entryId: e.id, revision: e.revision }))
      .sort((a, b) => a.entryId.localeCompare(b.entryId)),
    counts: {
      occurrences: matches.length,
      matchingEntries: new Set(matches.map((m) => m.entryId)).size,
      matchingDays: new Set(matches.map((m) => m.date)).size,
      words: wordCount,
      entries: eligible.length,
      recordedDays: days.size,
      calendarDays,
      perThousand: wordCount ? (matches.length * 1000) / wordCount : null,
    },
    days: [...days.values()],
    matches,
    suggestions: [],
    run: null,
  };
}

export function countSelectedWords(text:string):number{return words(text).length;}
