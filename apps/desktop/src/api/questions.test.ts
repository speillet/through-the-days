import { expect, it } from "vitest";
import { createMemoryApi, createMemoryStorage } from "./memory";
import { newDraft } from "../domain/entry";
it("keeps a consented answer temporary and retains only explicitly selected source-linked interpretations", async () => {
  const storage = createMemoryStorage();
  const api = createMemoryApi({
    storage,
    journalQuestions: {
      respond: () => ({
        mode: "answer",
        interpretations: [{ kind: "recollection", passageIds: ["passage-1"] }],
      }),
    },
  });
  const text = "Synthetic private garden report.";
  const source = await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text }] }],
    },
  });
  const query = {
    text: "garden",
    from: source.date,
    to: source.date,
    slot: null,
  };
  const local = await api.lookingBack(query);
  const status = await api.journalQuestionStatus();
  const preview = await api.prepareJournalQuestion(
    status.model!,
    "Synthetic private question?",
    query,
    [local.excerpts[0].source],
  );
  expect(await api.getQuestionAnswers()).toHaveLength(0);
  await api.sendJournalQuestion(preview.id);
  expect(await api.getQuestionAnswers()).toHaveLength(0);
  const id = crypto.randomUUID();
  const saved = await api.saveQuestionAnswer(
    preview.id,
    id,
    "A chosen answer",
    [{ index: 0, review: "unreviewed" }],
  );
  expect(saved.current).toBe(true);
  expect(saved.passages[0].excerpt.quote).toBe(text);
  expect(JSON.stringify(saved.answer)).not.toContain(text);
  expect(JSON.stringify(saved.answer)).not.toContain(
    "Synthetic private question",
  );
  await api.reviewQuestionInterpretation(
    id,
    saved.answer.revision,
    0,
    "rejected",
  );
  const restarted = createMemoryApi({ storage });
  expect(
    (await restarted.getQuestionAnswers())[0].answer.interpretations[0].review,
  ).toBe("rejected");
  await restarted.saveEntry({ ...source, includeInInsights: false });
  const stale = (await restarted.getQuestionAnswers())[0];
  expect(stale.current).toBe(false);
  expect(stale.passages).toHaveLength(0);
  expect(stale.answer.interpretations).toHaveLength(0);
});

it("handles simultaneous retention retries as one creation and refuses replay after deletion", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    journalQuestions: {
      respond: () => ({
        mode: "answer",
        interpretations: [{ kind: "recollection", passageIds: ["passage-1"] }],
      }),
    },
  });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "Synthetic garden." }],
        },
      ],
    },
  });
  const query = {
    text: "garden",
    from: entry.date,
    to: entry.date,
    slot: null,
  };
  const found = await api.lookingBack(query),
    status = await api.journalQuestionStatus();
  const preview = await api.prepareJournalQuestion(
    status.model!,
    "Synthetic question?",
    query,
    [found.excerpts[0].source],
  );
  await api.sendJournalQuestion(preview.id);
  const id = crypto.randomUUID(),
    keep = [{ index: 0, review: "unreviewed" as const }];
  const [first, second] = await Promise.all([
    api.saveQuestionAnswer(preview.id, id, "Chosen", keep),
    api.saveQuestionAnswer(preview.id, id, "Chosen", keep),
  ]);
  expect(first.answer.id).toBe(second.answer.id);
  expect(await api.getQuestionAnswers()).toHaveLength(1);
  await api.deleteQuestionAnswer(id, first.answer.revision);
  await expect(
    api.saveQuestionAnswer(preview.id, id, "Chosen", keep),
  ).rejects.toMatchObject({ code: "notFound" });
});
