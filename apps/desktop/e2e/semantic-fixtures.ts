import { entry } from "./fixtures";
import type {
  SemanticRun,
  SemanticSelection,
} from "@through-the-days/contracts";
import {
  newKeyword,
  KEYWORD_OFFSETS,
  KEYWORD_TOKENIZATION,
} from "../src/domain/keywords";
export async function savedFixture() {
  const text = "🌱 I replayed a fictional meeting much less today.";
  const source = entry("2026-11-22", "morning", text);
  const keyword = { ...newKeyword("rumination"), revision: 1 };
  const selection: SemanticSelection = {
    keywordId: keyword.id,
    keywordRevision: 1,
    from: source.date,
    to: source.date,
    fields: [{ entryId: source.id, revision: 1, field: "writing" }],
  };
  const sources = [
    {
      id: "source-1",
      choice: {
        selection: selection.fields[0],
        date: source.date,
        slot: source.slot,
        label: "Writing",
        bytes: new TextEncoder().encode(text).length,
        words: 8,
        preview: text,
      },
      text,
    },
  ];
  // Frozen synthetic preview identity, not a production SHA-256 or model result.
  const serialized = JSON.stringify([selection, keyword.term, sources]);
  let hash = 0x811c9dc5;
  for (let i = 0; i < serialized.length; i++)
    hash = Math.imul(hash ^ serialized.charCodeAt(i), 0x01000193) >>> 0;
  const run: SemanticRun = {
    id: crypto.randomUUID(),
    revision: 1,
    createdAt: 1795338000,
    method: {
      model: "gpt-5.4-mini-2026-03-17",
      promptVersion: "semantic-topics-1",
      schemaVersion: "semantic-topics-schema-1",
    },
    selection,
    fingerprint: hash.toString(16).padStart(8, "0").repeat(8),
    catalogueVersion: "semantic-passages-v1",
    tokenization: KEYWORD_TOKENIZATION,
    offsets: KEYWORD_OFFSETS,
    mode: "topics",
    matches: [
      {
        interpretation: {
          passageId: "passage-1",
          relation: "qualified",
          confidence: "supported",
        },
        review: "unreviewed",
      },
    ],
  };
  return {
    source,
    keywords: { revision: 1, keywords: [keyword], runs: [] },
    saved: { run },
  };
}
