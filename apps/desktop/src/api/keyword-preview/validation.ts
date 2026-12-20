import { resolveTag } from "../../domain/tags";
import type { Keyword, KeywordLibrary } from "@through-the-days/contracts";
import {
  KEYWORD_ALGORITHM,
  KEYWORD_OFFSETS,
  KEYWORD_TOKENIZATION,
  keywordNormalization,
  normalizeKeyword,
  isValidKeywordTerm,
} from "../../domain/keywords";
import { isJournalDate } from "../../domain/dates";
const uuid = (value: string) =>
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(value);
const revision = (value: number) =>
  Number.isInteger(value) && value >= 0 && value <= 4_294_967_295;
export const validTerm = isValidKeywordTerm;
export function validKeyword(keyword: Keyword): boolean {
  if (
    !uuid(keyword.id) ||
    !revision(keyword.revision) ||
    !validTerm(keyword.term) ||
    !Array.isArray(keyword.forms) ||
    keyword.forms.length > 64 ||
    !keyword.forms.every(validTerm) ||
    typeof keyword.caseSensitive !== "boolean" ||
    typeof keyword.hidden !== "boolean" ||
    (keyword.tagId !== null && !uuid(keyword.tagId))
  )
    return false;
  const terms = [keyword.term, ...keyword.forms].map((term) =>
    normalizeKeyword(term, keyword.caseSensitive),
  );
  return new Set(terms).size === terms.length;
}
export function validKeywordLibrary(library: KeywordLibrary): boolean {
  try {
    if (
      !revision(library.revision) ||
      !Array.isArray(library.keywords) ||
      !Array.isArray(library.runs) ||
      !library.keywords.every((k) => k.revision > 0 && validKeyword(k)) ||
      new Set(library.keywords.map((k) => k.id)).size !==
        library.keywords.length ||
      new Set(library.runs.map((r) => r.id)).size !== library.runs.length
    )
      return false;
    return library.runs.every((run) => {
      const keyword = library.keywords.find((k) => k.id === run.keywordId);
      const c = run.counts;
      const days =
        (Date.parse(`${run.to}T00:00:00Z`) -
          Date.parse(`${run.from}T00:00:00Z`)) /
          86400000 +
        1;
      return (
        keyword &&
        uuid(run.id) &&
        revision(run.keywordRevision) &&
        run.keywordRevision > 0 &&
        run.keywordRevision <= keyword.revision &&
        isJournalDate(run.from) &&
        isJournalDate(run.to) &&
        days > 0 &&
        Array.isArray(run.sourceRevisions) &&
        run.sourceRevisions.every(
          (s) => uuid(s.entryId) && revision(s.revision) && s.revision > 0,
        ) &&
        new Set(run.sourceRevisions.map((s) => s.entryId)).size ===
          run.sourceRevisions.length &&
        (!c ||
          (c.entries === run.sourceRevisions.length &&
            c.calendarDays === days &&
            c.matchingEntries <= c.entries &&
            c.matchingDays <= c.recordedDays &&
            c.recordedDays <= days &&
            c.recordedDays <= c.entries &&
            c.matchingDays <= c.matchingEntries &&
            c.matchingEntries <= c.occurrences &&
            Object.entries(c).every(([key, n]) =>
              key === "perThousand"
                ? n === null || (Number.isFinite(n) && n >= 0)
                : Number.isSafeInteger(n) && n! >= 0,
            ) &&
            c.perThousand ===
              (c.words ? (c.occurrences * 1000) / c.words : null))) &&
        ["exact", "lexicalFamily"].includes(run.method) &&
        run.terms.every(validTerm) &&
        run.terms.length > 0 &&
        run.terms.length <= 65 &&
        (run.method !== "exact" || run.terms.length === 1) &&
        Number.isInteger(run.createdAt) &&
        run.createdAt >= 0 &&
        run.createdAt <= 253402300799 &&
        run.algorithm === KEYWORD_ALGORITHM &&
        run.tokenization === KEYWORD_TOKENIZATION &&
        run.offsets === KEYWORD_OFFSETS &&
        [keywordNormalization(true), keywordNormalization(false)].includes(
          run.normalization,
        ) &&
        /^[0-9a-f]{64}$/i.test(run.sourceFingerprint)
      );
    });
  } catch {
    return false;
  }
}

/** Backups keep rule references in the same authored taxonomy, including merge redirects. */
export function validKeywordSnapshot(snapshot: {
  keywords?: KeywordLibrary;
  tags?: import("@through-the-days/contracts").TagLibrary;
}): boolean {
  try {
    if (!snapshot.keywords) return true;
    if (!snapshot.keywords.revision || !validKeywordLibrary(snapshot.keywords))
      return false;
    const tags = snapshot.tags ?? { revision: 0, tags: [], annotations: [] };
    return snapshot.keywords.keywords.every(
      (keyword) => !keyword.tagId || !!resolveTag(tags, keyword.tagId),
    );
  } catch {
    return false;
  }
}
