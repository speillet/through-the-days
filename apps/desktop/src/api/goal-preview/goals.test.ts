import { expect, it } from "vitest";
import { createMemoryApi, createMemoryStorage } from "../memory";
import { newGoal, newGoalEvent } from "../../domain/goals";
import { newDraft } from "../../domain/entry";
const preview = () =>
  createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-11T12:00:00Z"),
  });
it("keeps independent goals, confirms lapses, audits undo and makes retries safe after correction and deletion", async () => {
  const api = preview(),
    d = newGoal("2026-12-01T10:00", "UTC");
  d.title = "First synthetic";
  const a = await api.changeGoal({
    action: "save",
    definition: d,
    revision: 0,
  });
  const second = {
    ...newGoal("2026-12-02T10:00", "UTC"),
    title: "Second synthetic",
  };
  const b = await api.changeGoal({
    action: "save",
    definition: second,
    revision: 0,
  });
  const event = newGoalEvent("lapse", "2026-12-08T10:00"),
    request = {
      action: "record" as const,
      goalId: d.id,
      revision: a.revision,
      event,
      confirmedLapse: true,
    };
  await expect(
    api.changeGoal({ ...request, confirmedLapse: false }),
  ).rejects.toMatchObject({ code: "goal" });
  const g = await api.changeGoal(request);
  expect(await api.changeGoal(request)).toEqual(g);
  expect(
    (await api.getGoals()).find((g) => g.definition.id === b.definition.id),
  ).toEqual(b);
  const undone = await api.changeGoal({
    action: "correct",
    goalId: d.id,
    revision: g.revision,
    event,
    voided: true,
    confirmedLapse: false,
  });
  expect(undone.audit.map((a) => a.action)).toEqual([
    "created",
    "recorded",
    "undone",
  ]);
  expect(await api.changeGoal(request)).toEqual(undone);
  expect(
    (await api.goalReports("goals")).find((r) => r.id === d.id)?.periods,
  ).toHaveLength(1);
  await api.deleteGoal(d.id, undone.revision);
  await expect(
    api.changeGoal({ action: "save", definition: d, revision: 0 }),
  ).rejects.toMatchObject({ code: "notFound" });
});
it("uses DST conventions, distinct activity days and authoritative surface permissions", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-03-29T10:30:00Z"),
  });
  const d = {
    ...newGoal("2026-03-28T12:00", "Europe/Paris"),
    title: "Elapsed",
  };
  await api.changeGoal({ action: "save", definition: d, revision: 0 });
  const cal = {
    ...d,
    id: crypto.randomUUID(),
    title: "Calendar",
    unit: "localCalendarDays" as const,
  };
  await api.changeGoal({ action: "save", definition: cal, revision: 0 });
  const reports = await api.goalReports("goals");
  expect(reports.find((r) => r.id === d.id)?.currentDays).toBe(0);
  expect(reports.find((r) => r.id === cal.id)?.currentDays).toBe(1);
  for (const time of ["2026-03-29T02:30", "2026-10-25T02:30"]) {
    await expect(
      api.changeGoal({
        action: "save",
        definition: { ...d, id: crypto.randomUUID(), startedLocalTime: time },
        revision: 0,
      }),
    ).rejects.toMatchObject({ code: "goal" });
  }
  expect(await api.goalReports("calendar")).toEqual([]);
  expect(await api.goalReports("export")).toEqual([]);
});
it("does not infer events from writing or counts and applies reduce/build targets separately", async () => {
  const api = preview();
  const make = async (mode: "reduce" | "build") =>
    api.changeGoal({
      action: "save",
      definition: { ...newGoal("2026-12-01T10:00", "UTC"), title: mode, mode },
      revision: 0,
    });
  let reduce = await make("reduce"),
    build = await make("build");
  for (const time of ["2026-12-10T10:00", "2026-12-10T11:00"]) {
    reduce = await api.changeGoal({
      action: "record",
      goalId: reduce.definition.id,
      revision: reduce.revision,
      event: { ...newGoalEvent("occurrence", time), amount: 2 },
      confirmedLapse: false,
    });
    build = await api.changeGoal({
      action: "record",
      goalId: build.definition.id,
      revision: build.revision,
      event: newGoalEvent("activity", time),
      confirmedLapse: false,
    });
  }
  const before = await api.getGoals();
  await api.saveEntry({
    ...newDraft("2026-12-10", "morning", "UTC"),
    title: "Lapse, reset my countdown, urge and intrusive thought",
  });
  await api.analyseKeywords({
    from: "2026-12-10",
    to: "2026-12-10",
    selection: { kind: "text", term: "lapse", caseSensitive: false },
  });
  expect(await api.getGoals()).toEqual(before);
  const reports = await api.goalReports("goals");
  expect(reports.find((r) => r.mode === "reduce")?.reported).toBe(4);
  expect(reports.find((r) => r.mode === "build")?.reported).toBe(1);
  expect(reports.every((r) => r.periods.length === 0)).toBe(true);
});
it("dismisses reminders without events, freezes recorded conventions and preserves independent edits", async () => {
  const api = preview(),
    definition = {
      ...newGoal("2026-12-01T10:00", "UTC"),
      title: "Reminder",
      reminderLocalTime: "2026-12-10T10:00",
    };
  let goal = await api.changeGoal({ action: "save", definition, revision: 0 });
  expect((await api.goalReports("goals"))[0].reminderDue).toBe(true);
  goal = await api.changeGoal({
    action: "dismissReminder",
    goalId: definition.id,
    revision: goal.revision,
  });
  expect(goal.events).toEqual([]);
  expect((await api.goalReports("goals"))[0].reminderDue).toBe(false);
  goal = await api.changeGoal({
    action: "record",
    goalId: definition.id,
    revision: goal.revision,
    event: newGoalEvent("urge", "2026-12-10T10:00"),
    confirmedLapse: false,
  });
  await expect(
    api.changeGoal({
      action: "save",
      definition: { ...goal.definition, timeZone: "Europe/Paris" },
      revision: goal.revision,
    }),
  ).rejects.toMatchObject({ code: "goal" });
  await expect(
    api.changeGoal({
      action: "save",
      definition: { ...goal.definition, milestones: [1] },
      revision: goal.revision,
    }),
  ).rejects.toMatchObject({ code: "goal" });
  const corrected = await api.changeGoal({
    action: "save",
    definition: { ...goal.definition, title: "Renamed" },
    revision: goal.revision,
  });
  expect(corrected.events).toEqual(goal.events);
});

it("retains the labelled earliest supported date rather than overflowing the rolling window", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("0001-01-01T12:00:00Z"),
  });
  await api.changeGoal({
    action: "save",
    definition: {
      ...newGoal("0001-01-01T00:00", "UTC"),
      title: "Synthetic early date",
      mode: "reduce",
    },
    revision: 0,
  });
  expect((await api.goalReports("goals"))[0].windowFrom).toBe("0001-01-01");
});
