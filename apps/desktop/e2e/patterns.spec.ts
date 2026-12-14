import type { Goal, KeywordLibrary } from "@through-the-days/contracts";
import { stepDays } from "../src/domain/dates";
import { newGoal } from "../src/domain/goals";
import {
  test,
  expect,
  entry,
  seedJournal,
  openView,
  storedJournal,
  expectNoSeriousViolations,
  expectNoHorizontalOverflow,
} from "./fixtures";

function scored() {
  return (
    [
      ["2026-10-12", 2],
      ["2026-11-09", 8],
    ] as const
  ).flatMap(([from, energy]) =>
    Array.from({ length: 14 }, (_, i) =>
      entry(stepDays(from, i)!, "morning", "Synthetic comparison source.", {
        energy,
        mood: i === 13 ? null : 5,
      }),
    ),
  );
}
const keyword = (): KeywordLibrary => ({
  revision: 1,
  keywords: [
    {
      id: crypto.randomUUID(),
      revision: 1,
      term: "garden",
      forms: ["gardens"],
      caseSensitive: false,
      hidden: false,
      tagId: null,
    },
  ],
  runs: [],
});

test("compiled local comparisons keep slots, threshold, source return and original writing", async ({
  page,
}) => {
  await seedJournal(page, { active: scored() });
  const before = (await storedJournal(page)).journal;
  await openView(page, "Personal Patterns");
  await page.getByRole("button", { name: "Compare recorded data" }).click();
  const table = page.getByRole("table", { name: "Morning comparisons" });
  await expect(table.getByRole("row", { name: /Energy/ })).toContainText(
    "+6.0",
  );
  await expect(table.getByRole("row", { name: /Mood/ })).toContainText(
    "Not enough data",
  );
  await expect(
    page.getByRole("table", { name: "Evening comparisons" }),
  ).toContainText("Not enough data");
  await page
    .getByRole("button", { name: "Read Morning entries in Period A" })
    .click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("Synthetic comparison source.");
  await page
    .getByRole("button", { name: "Return to Personal Patterns" })
    .click();
  await expect(page.getByLabel("Period A from")).toHaveValue("2026-09-28");
  expect((await storedJournal(page)).journal).toEqual(before);
});

test("excluded sources cannot qualify a difference and sparse groups stay descriptive", async ({
  page,
}) => {
  const active = scored();
  active[0].includeInInsights = false;
  active.push(
    entry("2026-11-22", "evening", "Synthetic separate Evening observation.", {
      energy: 10,
    }),
  );
  await seedJournal(page, { active });
  await openView(page, "Personal Patterns");
  await page.getByRole("button", { name: "Compare recorded data" }).click();
  const row = page
    .getByRole("table", { name: "Morning comparisons" })
    .getByRole("row", { name: /Energy/ });
  await expect(row).toContainText("13 scored dates");
  await expect(row).toContainText("Not enough data");
  await expect(row).not.toContainText("+6.0");
});

test("activity groups reuse saved lexical counts without creating analysis history", async ({
  page,
}) => {
  const keywords = keyword(),
    active = Array.from({ length: 28 }, (_, i) =>
      entry(
        stepDays("2026-10-26", i)!,
        "morning",
        i < 14
          ? "garden quiet"
          : "garden garden quiet calm rest read walk breathe write listen",
        {
          energy: i < 14 ? 2 : 8,
          actions:
            i < 14
              ? [
                  {
                    id: crypto.randomUUID(),
                    category: "walking",
                    text: "walk",
                  },
                  {
                    id: crypto.randomUUID(),
                    category: "walking",
                    text: "walk",
                  },
                ]
              : [],
        },
      ),
    );
  await seedJournal(page, { active, keywords });
  await openView(page, "Personal Patterns");
  await page.getByLabel("Compare", { exact: true }).selectOption("activity");
  await page
    .getByLabel("Reported activity", { exact: true })
    .selectOption("walking");
  await page
    .getByLabel("Optional keyword")
    .selectOption(keywords.keywords[0].id);
  await page.getByRole("button", { name: "Compare recorded data" }).click();
  const table = page.getByRole("table", { name: "Morning comparisons" });
  await expect(table.getByRole("row", { name: /Energy/ })).toContainText(
    "+6.0",
  );
  const frequency = table.getByRole("row", { name: /Word frequency/ });
  await expect(frequency).toContainText("250.0");
  await expect(frequency).toContainText("200.0");
  await expect(frequency).toContainText("-50.0");
  await expect(
    page.getByRole("region", { name: "Morning lexical coverage" }),
  ).toContainText("mentions, not episodes or goal events");
  expect((await storedJournal(page)).journal.keywords).toEqual(keywords);
});

test("goal snapshots need explicit selection and retain actual windows and permissions", async ({
  page,
}) => {
  const goal: Goal = {
    definition: {
      ...newGoal("2026-09-01T10:00", "UTC"),
      title: "Synthetic chosen goal",
      mode: "reduce",
    },
    revision: 1,
    createdAt: 1790000000,
    updatedAt: 1790000000,
    creationFingerprint: "a".repeat(64),
    reminderDismissedAt: null,
    events: [],
    audit: [],
  };
  const hidden: Goal = {
    ...goal,
    definition: {
      ...goal.definition,
      id: crypto.randomUUID(),
      title: "Synthetic hidden goal",
      visibility: { ...goal.definition.visibility, goals: false },
    },
  };
  await seedJournal(page, { active: scored(), goals: [goal, hidden] });
  await openView(page, "Personal Patterns");
  await expect(
    page.getByRole("option", { name: "Synthetic hidden goal" }),
  ).toHaveCount(0);
  await page.getByRole("button", { name: "Compare recorded data" }).click();
  await expect(
    page.getByRole("region", { name: "Selected goal snapshots" }),
  ).toHaveCount(0);
  await page
    .getByLabel("Optional goal snapshot")
    .selectOption(goal.definition.id);
  await page.getByRole("button", { name: "Compare recorded data" }).click();
  await expect(
    page.getByRole("region", { name: "Selected goal snapshots" }),
  ).toContainText("Actual window: 2026-11-16 to 2026-11-22");
  expect((await storedJournal(page)).journal.goals).toEqual([goal, hidden]);
});

test("Gentle view keeps numerical comparisons hidden and original source reading available", async ({
  page,
}) => {
  await seedJournal(page, { active: scored(), preferences: { gentle: true } });
  await openView(page, "Personal Patterns");
  await expect(
    page.getByText(
      "Gentle view keeps numerical comparisons hidden. You can still read your journal.",
    ),
  ).toBeVisible();
  await expect(page.getByRole("table")).toHaveCount(0);
  await expect(
    page.getByRole("button", { name: "Compare recorded data" }),
  ).toHaveCount(0);
  await page.getByRole("button", { name: "Read Period A" }).click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("Synthetic comparison source.");
});

for (const theme of ["light", "dark"] as const)
  test(`comparison stays accessible in ${theme} at a smaller window`, async ({
    page,
  }) => {
    await seedJournal(page, { active: scored(), preferences: { theme } });
    await page.setViewportSize({ width: 800, height: 650 });
    await openView(page, "Personal Patterns");
    await page.getByRole("button", { name: "Compare recorded data" }).click();
    await expect(
      page.getByRole("table", { name: "Morning comparisons" }),
    ).toBeVisible();
    await expectNoHorizontalOverflow(page, `Personal Patterns ${theme}`);
    await expectNoSeriousViolations(page, `Personal Patterns ${theme}`);
  });
