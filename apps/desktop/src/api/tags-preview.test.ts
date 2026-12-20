import { expect, it } from "vitest";
import { createMemoryApi, createMemoryStorage } from "./memory";
import { newDraft } from "../domain/entry";
import { newTag } from "../domain/tags";

it("keeps taxonomy, aliases, manual origin, independent entry/date targets and source filtering across restart", async () => {
  const storage = createMemoryStorage();
  const options = { storage, now: () => new Date("2026-12-10T12:00:00Z") };
  let api = createMemoryApi(options);
  const first = await api.saveEntry(
    newDraft("2026-12-10", "morning", "Europe/Paris"),
  );
  const second = await api.saveEntry(
    newDraft("2026-12-10", "evening", "Europe/Paris"),
  );
  const work = newTag("Work");
  const project = newTag("Project");
  await api.changeTags(
    {
      action: "save",
      tag: { ...work, aliases: ["Office"], kind: "context", favourite: true },
    },
    0,
  );
  await api.changeTags({ action: "save", tag: project }, 1);
  await api.changeTags(
    {
      action: "assign",
      tagId: work.id,
      target: { kind: "entry", id: first.id },
      assigned: true,
    },
    2,
  );
  await api.changeTags(
    {
      action: "assign",
      tagId: project.id,
      target: { kind: "date", date: first.date },
      assigned: true,
    },
    3,
  );
  expect(
    (await api.searchEntries({ tagId: work.id })).map((entry) => entry.id),
  ).toEqual([first.id]);
  await api.changeTags(
    { action: "merge", fromId: project.id, intoId: work.id },
    4,
  );
  expect(
    (await api.searchEntries({ tagId: work.id, slot: "evening" })).map(
      (entry) => entry.id,
    ),
  ).toEqual([second.id]);
  api = createMemoryApi(options);
  expect((await api.getTags()).annotations[1]).toEqual({
    tagId: project.id,
    origin: "manual",
    target: { kind: "date", date: first.date },
  });
  await api.trashEntry(first.id, first.revision);
  expect(
    (await api.searchEntries({ tagId: work.id })).map((entry) => entry.id),
  ).toEqual([second.id]);
  await api.deleteEntryPermanently(first.id);
  expect((await api.getTags()).annotations).toHaveLength(1);
  expect(
    (
      await api.readingReport({
        tagId: work.id,
        from: first.date,
        to: first.date,
      })
    ).entries,
  ).toBe(1);
});

it("rejects stale changes and ambiguous aliases atomically", async () => {
  const api = createMemoryApi({ storage: createMemoryStorage() });
  const tag = newTag("Work");
  const library = await api.changeTags({ action: "save", tag }, 0);
  await expect(
    api.changeTags({ action: "save", tag: newTag("Other") }, 0),
  ).rejects.toMatchObject({ code: "conflict" });
  await expect(
    api.changeTags(
      { action: "save", tag: { ...newTag("Office"), aliases: ["work"] } },
      1,
    ),
  ).rejects.toMatchObject({ code: "document" });
  await expect(
    api.changeTags({ action: "merge", fromId: tag.id, intoId: tag.id }, 1),
  ).rejects.toMatchObject({ code: "document" });
  expect(await api.getTags()).toEqual(library);
});
