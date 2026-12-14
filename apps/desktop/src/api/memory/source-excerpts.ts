// Shared synthetic projection of a currently permitted source; native SHA-256 is authoritative.
import type {
  Entry,
  MemoryExcerpt,
  MemorySourceRef,
} from "@through-the-days/contracts";
import { fields } from "../journal-source-fields";
import { fnv1a } from "../reading-preview";
import { validMemorySource } from "./memories-validation";
export const sourceFingerprint = (s: string) =>
  fnv1a(s).toString(16).padStart(8, "0").repeat(8);
export function resolveMemorySource(
  entries: Entry[],
  source: MemorySourceRef,
  fail: () => never,
): MemoryExcerpt | null {
  if (!validMemorySource(source)) fail();
  const entry = entries.find((e) => e.id === source.entryId);
  if (
    !entry ||
    !entry.includeInInsights ||
    entry.revision !== source.entryRevision
  )
    return null;
  const field = fields(entry).find(([field]) => field === source.field);
  if (!field || sourceFingerprint(field[2]) !== source.fingerprint) return null;
  const text = field[2],
    quote = text.slice(source.startOffset, source.endOffset);
  const scalarBoundary = (offset: number) =>
    !(
      offset > 0 &&
      offset < text.length &&
      /[\ud800-\udbff]/u.test(text[offset - 1]) &&
      /[\udc00-\udfff]/u.test(text[offset])
    );
  if (
    source.endOffset > text.length ||
    !scalarBoundary(source.startOffset) ||
    !scalarBoundary(source.endOffset) ||
    !quote.trim() ||
    [...quote].length > 384
  )
    fail();
  return {
    source: { ...source },
    date: entry.date,
    slot: entry.slot,
    label: field[1],
    quote,
  };
}
