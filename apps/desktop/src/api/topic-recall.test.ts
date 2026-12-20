import { expect, it, vi } from "vitest";
import {
  createMemoryApi,
  createMemoryStorage,
  MEMORY_STORAGE_KEY,
} from "./memory";
import { newDraft } from "../domain/entry";
import { newKeyword } from "../domain/keywords";

it("recalls accepted nonliteral topic evidence without another provider call or storage change", async () => {
  const respond = vi.fn(async () => ({
    mode: "topics" as const,
    matches: [
      {
        passageId: "passage-1",
        relation: "qualified" as const,
        confidence: "supported" as const,
      },
      {
        passageId: "passage-2",
        relation: "uncertain" as const,
        confidence: "tentative" as const,
      },
    ],
  }));
  const storage = createMemoryStorage(),
    api = createMemoryApi({ storage, semanticTopics: { respond } });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-11", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [
            {
              type: "text",
              text: "Synthetic quiet pause. Another uncertain association.",
            },
          ],
        },
      ],
    },
  });
  const keyword = (await api.saveKeyword(newKeyword("rest"), 0)).keywords[0];
  const selection = {
    keywordId: keyword.id,
    keywordRevision: keyword.revision,
    from: entry.date,
    to: entry.date,
    fields: [{ entryId: entry.id, revision: entry.revision, field: "writing" }],
  };
  const preview = await api.prepareSemanticTopics(
    "gpt-5.4-mini-2026-03-17",
    selection,
  );
  await api.sendSemanticTopics(preview.id);
  const run = await api.saveSemanticTopics(preview.id, crypto.randomUUID());
  await api.reviewSemanticMatch(
    run.run.id,
    run.run.revision,
    "passage-1",
    "accepted",
  );
  const before = storage.getItem(MEMORY_STORAGE_KEY);
  expect(await api.topicRecallOptions()).toEqual([
    { id: keyword.id, revision: keyword.revision, term: "rest" },
  ]);
  const report = await api.recallTopic({
    keywordId: keyword.id,
    from: "2026-12-01",
    to: "2026-12-31",
    slot: null,
  });
  expect(report.excerpts).toHaveLength(1);
  expect(report.excerpts[0]).toMatchObject({
    quote: "Synthetic quiet pause.",
    source: {
      entryId: entry.id,
      entryRevision: 1,
      field: "writing",
      startOffset: 0,
      endOffset: 22,
    },
  });
  expect(report.coverage).toMatchObject({
    currentAnalyses: 1,
    selectedFields: 1,
    matchingPassages: 1,
    matchingDates: 1,
  });
  expect(respond).toHaveBeenCalledTimes(1);
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
});

it("keeps an empty visible topic distinct from a hidden or deleted topic", async () => {
  const storage = createMemoryStorage(),
    api = createMemoryApi({ storage });
  const library = await api.saveKeyword(newKeyword("rest"), 0),
    keyword = library.keywords[0];
  const query = {
    keywordId: keyword.id,
    from: "2026-12-01",
    to: "2026-12-31",
    slot: null,
  };
  expect(await api.topicRecallOptions()).toEqual([]);
  expect((await api.recallTopic(query)).excerpts).toEqual([]);
  await api.saveKeyword({ ...keyword, hidden: true }, library.revision);
  const before = storage.getItem(MEMORY_STORAGE_KEY);
  await expect(api.recallTopic(query)).rejects.toMatchObject({
    code: "notFound",
  });
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
});
