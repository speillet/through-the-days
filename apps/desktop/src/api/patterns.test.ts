import { expect, it } from "vitest";
import {
  createMemoryApi,
  createMemoryStorage,
  MEMORY_STORAGE_KEY,
} from "./memory";
import { newDraft } from "../domain/entry";
import { newGoal, newGoalEvent } from "../domain/goals";

it("compares separate scored slots without writing the preview journal or treating missing scores as zero", async () => {
  const storage = createMemoryStorage();
  const api = createMemoryApi({ storage });
  for (const [month, energy] of [
    [10, 2],
    [11, 8],
  ])
    for (let day = 1; day <= 14; day++) {
      await api.saveEntry({
        ...newDraft(
          `2026-${month}-${String(day).padStart(2, "0")}`,
          "morning",
          "UTC",
        ),
        energy,
        mood: day === 14 ? null : 5,
      });
    }
  const before = storage.getItem(MEMORY_STORAGE_KEY);
  const report = await api.personalPatterns({
    grouping: {
      kind: "periods",
      first: { from: "2026-10-01", to: "2026-10-14" },
      second: { from: "2026-11-01", to: "2026-11-14" },
    },
    keyword: null,
    goal: null,
  });
  expect(
    report.differences.find(
      (r) => r.slot === "morning" && r.metric === "energy",
    )?.difference,
  ).toBe(6);
  expect(
    report.differences.find((r) => r.slot === "morning" && r.metric === "mood")
      ?.difference,
  ).toBeNull();
  expect(
    report.differences
      .filter((r) => r.slot === "evening")
      .every((r) => r.difference === null),
  ).toBe(true);
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
});

it("keeps activity groups distinct and compares saved lexical rates without adding runs", async () => {
  const storage = createMemoryStorage(),
    api = createMemoryApi({ storage });
  for (let day = 1; day <= 28; day++) {
    const text =
      day <= 14
        ? "garden quiet"
        : "garden garden quiet calm rest read walk breathe write listen";
    await api.saveEntry({
      ...newDraft(`2026-11-${String(day).padStart(2, "0")}`, "morning", "UTC"),
      energy: day <= 14 ? 2 : 8,
      actions:
        day <= 14
          ? [
              { id: crypto.randomUUID(), category: "walking", text: "walk" },
              { id: crypto.randomUUID(), category: "walking", text: "walk" },
            ]
          : [],
      document: {
        type: "doc",
        content: [{ type: "paragraph", content: [{ type: "text", text }] }],
      },
    });
  }
  const library = await api.saveKeyword(
    {
      id: crypto.randomUUID(),
      revision: 0,
      term: "garden",
      forms: [],
      caseSensitive: false,
      hidden: false,
      tagId: null,
    },
    0,
  );
  const k = library.keywords[0],
    before = storage.getItem(MEMORY_STORAGE_KEY);
  const report = await api.personalPatterns({
    grouping: {
      kind: "activity",
      range: { from: "2026-11-01", to: "2026-11-28" },
      category: "walking",
    },
    keyword: { id: k.id, revision: k.revision, method: "exact" },
    goal: null,
  });
  expect(report.groups[0].slots[0].entries).toBe(14);
  expect(report.groups[0].slots[0].actions).toBe(28);
  expect(
    report.groups.map((g) => g.slots[0].keyword?.counts.perThousand),
  ).toEqual([250, 200]);
  expect(
    report.differences.find(
      (r) => r.slot === "morning" && r.metric === "keywordRate",
    )?.difference,
  ).toBe(-50);
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
});

it("requires a visible goal selection and preserves its rolling snapshot and saved permissions", async () => {
  const storage = createMemoryStorage(),
    api = createMemoryApi({
      storage,
      now: () => new Date("2026-12-14T12:00:00Z"),
    });
  let goal = await api.changeGoal({
    action: "save",
    definition: {
      ...newGoal("2026-10-01T10:00", "UTC"),
      title: "Synthetic chosen goal",
      mode: "reduce",
    },
    revision: 0,
  });
  goal = await api.changeGoal({
    action: "record",
    goalId: goal.definition.id,
    revision: goal.revision,
    event: newGoalEvent("occurrence", "2026-11-12T10:00"),
    confirmedLapse: false,
  });
  const request = {
    grouping: {
      kind: "periods" as const,
      first: { from: "2026-10-01", to: "2026-10-14" },
      second: { from: "2026-11-01", to: "2026-11-14" },
    },
    keyword: null,
    goal: null,
  };
  expect((await api.personalPatterns(request)).groups[1].goal).toBeNull();
  const before = storage.getItem(MEMORY_STORAGE_KEY);
  const report = await api.personalPatterns({
    ...request,
    goal: { id: goal.definition.id, revision: goal.revision },
  });
  expect(report.groups[1].goal).toMatchObject({
    windowFrom: "2026-11-08",
    windowTo: "2026-11-14",
    reported: 1,
  });
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
  const hidden = await api.changeGoal({
    action: "save",
    definition: {
      ...goal.definition,
      visibility: { ...goal.definition.visibility, goals: false },
    },
    revision: goal.revision,
  });
  expect((await api.patternOptions()).goals).toEqual([]);
  await expect(
    api.personalPatterns({
      ...request,
      goal: { id: hidden.definition.id, revision: hidden.revision },
    }),
  ).rejects.toMatchObject({ code: "notFound" });
});
