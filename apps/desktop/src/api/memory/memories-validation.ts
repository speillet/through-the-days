import type { MemoryCard, MemorySourceRef } from "@through-the-days/contracts";
import type { JournalSnapshot } from "./context";
import { isJournalDate } from "../../domain/dates";
export const MEMORY_METHOD = "looking-back-fts5-v1";
export const MEMORY_CARD_METHOD = "source-linked-memory-v1";
export const MEMORY_OFFSETS = "utf16-code-units-half-open-field-v1";
export const memoryUuid = (s: unknown): s is string =>
  typeof s === "string" &&
  /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i.test(s);
const digest = (s: unknown) =>
  typeof s === "string" && /^[0-9a-f]{64}$/i.test(s);
export const memoryTitle = (s: unknown): s is string =>
  typeof s === "string" &&
  !!s.trim() &&
  [...s].length <= 120 &&
  !/[\u0000-\u001f\u007f-\u009f]/u.test(s);
const keys = (value: object, allowed: string[]) =>
  Object.keys(value).sort().join() === allowed.sort().join();
export function validMemorySource(source: MemorySourceRef): boolean {
  try {
    return (
      keys(source, [
        "entryId",
        "entryRevision",
        "field",
        "startOffset",
        "endOffset",
        "fingerprint",
      ]) &&
      memoryUuid(source.entryId) &&
      Number.isInteger(source.entryRevision) &&
      source.entryRevision > 0 &&
      source.entryRevision <= 4294967295 &&
      typeof source.field === "string" &&
      source.field.length > 0 &&
      source.field.length <= 80 &&
      !/[\u0000-\u001f\u007f-\u009f]/u.test(source.field) &&
      digest(source.fingerprint) &&
      Number.isInteger(source.startOffset) &&
      Number.isInteger(source.endOffset) &&
      source.startOffset >= 0 &&
      source.endOffset > source.startOffset &&
      source.endOffset <= 16777216 &&
      source.endOffset - source.startOffset <= 768
    );
  } catch {
    return false;
  }
}
export function validMemoryCard(card: MemoryCard): boolean {
  try {
    return (
      keys(card, [
        "id",
        "revision",
        "createdAt",
        "title",
        "hidden",
        "source",
        "date",
        "slot",
        "method",
        "offsets",
      ]) &&
      memoryUuid(card.id) &&
      Number.isInteger(card.revision) &&
      card.revision > 0 &&
      card.revision <= 4294967295 &&
      Number.isSafeInteger(card.createdAt) &&
      memoryTitle(card.title) &&
      typeof card.hidden === "boolean" &&
      isJournalDate(card.date) &&
      ["morning", "evening"].includes(card.slot) &&
      card.method === MEMORY_CARD_METHOD &&
      card.offsets === MEMORY_OFFSETS &&
      validMemorySource(card.source)
    );
  } catch {
    return false;
  }
}
export function validMemorySnapshot(snapshot: JournalSnapshot): boolean {
  try {
    const cards = snapshot.memoryCards ?? [],
      ids = snapshot.memoryIds ?? {};
    return (
      Array.isArray(cards) &&
      !!ids &&
      typeof ids === "object" &&
      !Array.isArray(ids) &&
      Object.entries(ids).every(
        ([id, hash]) => memoryUuid(id) && digest(hash),
      ) &&
      new Set(cards.map((c) => c.id)).size === cards.length &&
      cards.every((c) => validMemoryCard(c) && Object.hasOwn(ids, c.id))
    );
  } catch {
    return false;
  }
}
