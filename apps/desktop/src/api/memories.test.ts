import { expect, it } from "vitest";
import { createMemoryApi, createMemoryStorage } from "./memory";
import { newDraft } from "../domain/entry";

it("keeps explicitly pinned memories source-linked across restart, title edits, hiding and deletion", async () => {
  const storage = createMemoryStorage();
  const api = createMemoryApi({ storage });
  // Multilingual fixture: preserve original-language journal input.
  const text = "🌱 Synthetic journée paisible in a fictional garden.";
  const entry = await api.saveEntry({
    ...newDraft("2026-12-12", "morning", "Europe/Paris"),
    document: {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text }] }],
    },
  });
  const result = await api.lookingBack({
    text: "JOURNEE",
    from: entry.date,
    to: entry.date,
    slot: null,
  });
  expect(result.excerpts[0].quote).toBe(text);
  const id = crypto.randomUUID();
  const pinned = await api.pinMemory(
    id,
    "A chosen moment",
    result.excerpts[0].source,
  );
  expect(JSON.stringify(pinned.card)).not.toContain(text);
  expect(
    (await api.pinMemory(id, "A chosen moment", result.excerpts[0].source)).card
      .id,
  ).toBe(id);
  const restarted = createMemoryApi({ storage });
  const card = (await restarted.getMemoryCards(false))[0];
  expect(card.excerpt?.quote).toBe(text);
  const edited = await restarted.updateMemoryCard(
    id,
    card.card.revision,
    "My own title",
    true,
  );
  expect(await restarted.getMemoryCards(false)).toHaveLength(0);
  expect((await restarted.getMemoryCards(true))[0].excerpt).toBeNull();
  expect(
    (
      await restarted.pinMemory(
        id,
        "A chosen moment",
        result.excerpts[0].source,
      )
    ).card.title,
  ).toBe("My own title");
  await restarted.deleteMemoryCard(id, edited.card.revision);
  await expect(
    restarted.pinMemory(id, "A chosen moment", result.excerpts[0].source),
  ).rejects.toMatchObject({ code: "notFound" });
  expect((await restarted.listEntries())[0].revision).toBe(entry.revision);
});
