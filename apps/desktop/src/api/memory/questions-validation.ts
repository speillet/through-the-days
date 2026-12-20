import type {
  QuestionAnswer,
  QuestionModelReply,
} from "@through-the-days/contracts";
import type { JournalSnapshot } from "./context";
import {
  validMemorySource,
  memoryUuid,
  memoryTitle,
  MEMORY_OFFSETS,
} from "./memories-validation";
import { isJournalDate } from "../../domain/dates";
import { resolveMemorySource } from "./source-excerpts";
export const QUESTION_METHOD = {
  model: "gpt-5.4-mini-2026-03-17",
  promptVersion: "journal-questions-1",
  schemaVersion: "journal-questions-schema-1",
};
export const QUESTION_CONTEXT = "journal-question-context-v1";
const keys = (value: object, allowed: string) =>
  Object.keys(value).sort().join() === allowed;
const digest = (s: unknown) =>
  typeof s === "string" && /^[0-9a-f]{64}$/i.test(s);
export function validQuestionReply(
  reply: QuestionModelReply,
  allowed: string[],
): boolean {
  try {
    const kinds = new Set<string>();
    return (
      keys(reply, "interpretations,mode") &&
      [
        "answer",
        "insufficientEvidence",
        "urgentHumanSupport",
        "pause",
      ].includes(reply.mode) &&
      Array.isArray(reply.interpretations) &&
      reply.interpretations.length <= 3 &&
      (reply.mode === "answer") === !!reply.interpretations.length &&
      reply.interpretations.every((item) => {
        if (!keys(item, "kind,passageIds") || kinds.has(item.kind))
          return false;
        kinds.add(item.kind);
        return (
          [
            "recollection",
            "qualifyClaim",
            "uncertainConclusion",
            "supportedView",
            "respectPreference",
            "correctEarlierView",
          ].includes(item.kind) &&
          Array.isArray(item.passageIds) &&
          item.passageIds.length > 0 &&
          item.passageIds.length <= 5 &&
          new Set(item.passageIds).size === item.passageIds.length &&
          item.passageIds.every((id) => allowed.includes(id))
        );
      })
    );
  } catch {
    return false;
  }
}
export function validQuestionAnswer(answer: QuestionAnswer): boolean {
  try {
    if (
      !keys(
        answer,
        "contextVersion,coverage,createdAt,fingerprint,from,id,interpretations,method,offsets,revision,scopeFingerprint,slot,sources,title,to",
      ) ||
      !memoryUuid(answer.id) ||
      !Number.isInteger(answer.revision) ||
      answer.revision < 1 ||
      answer.revision > 4294967295 ||
      !Number.isSafeInteger(answer.createdAt) ||
      !memoryTitle(answer.title) ||
      !isJournalDate(answer.from) ||
      !isJournalDate(answer.to) ||
      answer.from > answer.to ||
      ![null, "morning", "evening"].includes(answer.slot) ||
      answer.contextVersion !== QUESTION_CONTEXT ||
      answer.offsets !== MEMORY_OFFSETS ||
      !digest(answer.fingerprint) ||
      !digest(answer.scopeFingerprint) ||
      !keys(answer.method, "model,promptVersion,schemaVersion") ||
      Object.values(answer.method).some(
        (s) => typeof s !== "string" || !/^[a-z0-9._-]{1,100}$/i.test(s),
      ) ||
      !Array.isArray(answer.sources) ||
      !answer.sources.length ||
      answer.sources.length > 5 ||
      !Array.isArray(answer.interpretations)
    )
      return false;
    const days =
      Math.round(
        (new Date(answer.to + "T00:00:00Z").getTime() -
          new Date(answer.from + "T00:00:00Z").getTime()) /
          86400000,
      ) + 1;
    const coverage = answer.coverage;
    if (
      days > 36600 ||
      !keys(
        coverage,
        "calendarDays,eligibleEntries,matchingFields,recordedDates",
      ) ||
      Object.values(coverage).some((n) => !Number.isInteger(n) || n < 0) ||
      coverage.calendarDays !== days ||
      coverage.recordedDates < 1 ||
      coverage.recordedDates > days ||
      coverage.eligibleEntries < coverage.recordedDates ||
      coverage.eligibleEntries > 4096 ||
      coverage.matchingFields < answer.sources.length ||
      coverage.matchingFields > 4096
    )
      return false;
    const fields = new Set<string>(),
      ids = new Set<string>();
    for (const source of answer.sources) {
      const field = source.source.entryId + ":" + source.source.field;
      if (
        !keys(source, "date,id,slot,source") ||
        !/^passage-[1-5]$/.test(source.id) ||
        ids.has(source.id) ||
        fields.has(field) ||
        !validMemorySource(source.source) ||
        !isJournalDate(source.date) ||
        source.date < answer.from ||
        source.date > answer.to ||
        !["morning", "evening"].includes(source.slot) ||
        (answer.slot && answer.slot !== source.slot)
      )
        return false;
      ids.add(source.id);
      fields.add(field);
    }
    return (
      answer.interpretations.every(
        (i) =>
          keys(i, "interpretation,review") &&
          ["unreviewed", "rejected", "hidden"].includes(i.review),
      ) &&
      validQuestionReply(
        {
          mode: "answer",
          interpretations: answer.interpretations.map((i) => i.interpretation),
        },
        [...ids],
      )
    );
  } catch {
    return false;
  }
}
export function validQuestionSnapshot(snapshot: JournalSnapshot): boolean {
  try {
    const ids = snapshot.questionIds ?? {},
      answers = snapshot.questionAnswers ?? [];
    return (
      !!ids &&
      typeof ids === "object" &&
      !Array.isArray(ids) &&
      Object.entries(ids).every(
        ([id, hash]) => memoryUuid(id) && digest(hash),
      ) &&
      Array.isArray(answers) &&
      new Set(answers.map((a) => a.id)).size === answers.length &&
      answers.every((a) => {
        if (!validQuestionAnswer(a) || !Object.hasOwn(ids, a.id)) return false;
        for (const s of a.sources) {
          const current = resolveMemorySource(
            snapshot.entries
              .filter((e) => e.trashedAt === null)
              .map((e) => e.entry),
            s.source,
            () => {
              throw new Error("Invalid source");
            },
          );
          if (current && (current.date !== s.date || current.slot !== s.slot))
            return false;
        }
        return true;
      })
    );
  } catch {
    return false;
  }
}
