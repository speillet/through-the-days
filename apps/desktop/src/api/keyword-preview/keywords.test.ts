import { expect, it } from "vitest";
import { createMemoryApi, createMemoryStorage } from "../memory";
import { newDraft } from "../../domain/entry";
import { newKeyword } from "../../domain/keywords";
import { newTag } from "../../domain/tags";
import type { KeywordRequest } from "@through-the-days/contracts";
const writing = (text: string) => ({
  ...newDraft("2026-12-10", "morning", "Europe/Paris"),
  document: {
    type: "doc",
    content: [{ type: "paragraph", content: [{ type: "text", text }] }],
  },
});
const options = () => ({
  storage: createMemoryStorage(),
  now: () => new Date("2026-12-10T12:00:00Z"),
});
it("matches the native known-count/UTF-16 fixture and excludes private sources and wins", async () => {
  const api = createMemoryApi(options());
  const first = await api.saveEntry({
    ...writing("🌿 Walk walk. I ruminated less."),
    date: "2026-12-09",
    wins: [
      {
        id: crypto.randomUUID(),
        text: "walk private win words",
        origin: "manual",
        includeInInsights: false,
      },
    ],
  });
  await api.saveEntry({ ...writing("A walk helps."), slot: "evening" });
  await api.saveEntry({
    ...writing("walk walk private words"),
    includeInInsights: false,
  });
  const report = await api.analyseKeywords({
    from: "2026-12-04",
    to: "2026-12-10",
    selection: { kind: "text", term: "walk", caseSensitive: false },
  });
  expect(report.counts).toEqual({
    occurrences: 3,
    matchingEntries: 2,
    matchingDays: 2,
    words: 8,
    entries: 2,
    recordedDays: 2,
    calendarDays: 7,
    perThousand: 375,
  });
  expect(report.matches[0]).toMatchObject({
    entryId: first.id,
    entryRevision: first.revision,
    startOffset: 3,
    endOffset: 7,
    quote: "Walk",
    field: "writing",
  });
});
it("keeps accents, case, apostrophes, unspaced units and complete lowercase expansions", async () => {
  // Deliberate multilingual fixture: accents, decomposed spelling and unspaced scripts.
  const api = createMemoryApi(options());
  await api.saveEntry(
    writing("café cafe CAFÉ co-operate can't l’esprit 猫猫 ภาษา İ i e\u0301 é 𠀀𠀁"),
  );
  for (const [term, sensitive, expected] of [
    ["café", false, 2],
    ["cafe", false, 1],
    ["CAFÉ", true, 1],
    ["can", false, 0],
    ["can't", false, 1],
    ["猫", false, 2],
    ["𠀀", false, 1],
    ["i", false, 1],
    ["é", false, 1],
  ] as const) {
    const report = await api.analyseKeywords({
      from: "2026-12-10",
      to: "2026-12-10",
      selection: { kind: "text", term, caseSensitive: sensitive },
    });
    expect(report.counts.occurrences, term).toBe(expected);
  }
});
it("persists independent methods/run versions without source excerpts and enforces explicit suggestion approval", async () => {
  const config = options();
  let api = createMemoryApi(config);
  const source = await api.saveEntry(
    writing("Walk walking walked, walkway. Synthetic private sentence."),
  );
  const tag = newTag("Reading");
  await api.changeTags({ action: "save", tag }, 0);
  const keyword = {
    ...newKeyword("walk"),
    forms: ["walking", "walked"],
    tagId: tag.id,
  };
  await api.saveKeyword(keyword, 0);
  const request: KeywordRequest = {
    from: source.date,
    to: source.date,
    selection: { kind: "saved", id: keyword.id, method: "lexicalFamily" },
  };
  const family = await api.analyseKeywords(request);
  expect(family.counts.occurrences).toBe(3);
  expect(family.suggestions).toHaveLength(1);
  expect((await api.getTags()).annotations).toHaveLength(0);
  await api.approveKeywordTag(family.suggestions[0], 1);
  expect((await api.getTags()).annotations[0]).toMatchObject({
    origin: "lexicalRule",
    provenance: { keywordId: keyword.id, entryRevision: 1 },
  });
  await api.saveEntry({
    ...source,
    document: writing("A different source.").document,
  });
  const current = await api.analyseKeywords(request);
  expect(current.counts.occurrences).toBe(0);
  expect(current.sourceFingerprint).not.toBe(family.sourceFingerprint);
  api = createMemoryApi(config);
  const library = await api.getKeywordLibrary();
  expect(library.runs).toHaveLength(2);
  expect(JSON.stringify(library)).not.toContain("Synthetic private sentence");
  await api.saveKeyword(
    { ...library.keywords[0], hidden: true },
    library.revision,
  );
  await expect(api.analyseKeywords(request)).rejects.toMatchObject({
    code: "notFound",
  });
  const hidden = await api.getKeywordLibrary();
  await api.deleteKeyword(keyword.id, hidden.revision);
  expect((await api.getKeywordLibrary()).runs).toHaveLength(0);
  expect((await api.getTags()).annotations).toHaveLength(1);
});
