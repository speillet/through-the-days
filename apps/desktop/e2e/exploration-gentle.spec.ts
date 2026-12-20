import type { Page } from "@playwright/test";
import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  storedJournal,
  test,
} from "./fixtures";

async function seedTracking(page: Page) {
  await seedJournal(page, {
    active: [
      entry("2026-11-22", "morning", "Walk. Synthetic source for Gentle view."),
    ],
  });
  await openView(page, "Goals & Counters");
  await page.getByRole("button", { name: "New goal", exact: true }).click();
  const editor = page.getByRole("dialog", { name: "New goal" });
  await editor.getByLabel("Goal title").fill("Synthetic quiet goal");
  await editor.getByLabel("Start date and time").fill("2026-11-01T10:00");
  await editor
    .getByLabel("Personal reason (optional)")
    .fill("A synthetic personal reason.");
  await editor.getByLabel(/One-off in-app reminder/).fill("2026-11-21T10:00");
  for (const name of ["Today", "Calendar", "Book View"])
    await editor.getByRole("checkbox", { name, exact: true }).check();
  await editor.getByRole("button", { name: "Save goal" }).click();
  await expect(editor).toHaveCount(0);
  const goalsBefore = (await storedJournal(page)).journal.goals;
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("textbox", { name: "Word or phrase", exact: true })
    .fill("walk");
  await page.getByRole("button", { name: "Save to keyword list" }).click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Save approved terms" })
    .click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  await expect(page.locator(".keyword-stats")).toContainText("Occurrences");
  return {
    goalsBefore,
    keywordsBefore: (await storedJournal(page)).journal.keywords,
  };
}
async function gentle(page: Page, enabled: boolean) {
  await openView(page, "Settings");
  const toggle = page.getByRole("switch", { name: "Gentle view", exact: true });
  await page.locator("label.toggle").filter({ has: toggle }).click();
  if (enabled) await expect(toggle).toBeChecked();
  else await expect(toggle).not.toBeChecked();
}

test("Gentle view hides pinned goals and tracking prompts, then restores the same goal records", async ({
  page,
}) => {
  const { goalsBefore, keywordsBefore } = await seedTracking(page);
  await gentle(page, true);
  for (const name of ["Today", "Calendar", "Book View"] as const) {
    await openView(page, name);
    await expect(
      page.getByRole("complementary", { name: "Pinned goals" }),
    ).toHaveCount(0);
  }
  await openView(page, "Goals & Counters");
  const card = page.getByRole("article", { name: "Synthetic quiet goal" });
  await expect(card).toContainText("A synthetic personal reason.");
  await expect(card.locator(".goal-progress")).toHaveCount(0);
  await expect(
    card.getByRole("button", { name: "Record a lapse", exact: true }),
  ).toHaveCount(0);
  await expect(
    card.getByRole("button", { name: "Dismiss reminder", exact: true }),
  ).toHaveCount(0);
  await expectNoSeriousViolations(page, "Gentle goals");
  await gentle(page, false);
  await openView(page, "Goals & Counters");
  await expect(
    page.getByRole("button", { name: "Dismiss reminder", exact: true }),
  ).toBeVisible();
  await expect(page.locator(".goal-progress")).toBeVisible();
  const after = (await storedJournal(page)).journal;
  expect(after.goals).toEqual(goalsBefore);
  expect(after.keywords).toEqual(keywordsBefore);
});

test("Gentle view hides keyword metrics while preserving source navigation and both domains' records", async ({
  page,
}) => {
  const { goalsBefore } = await seedTracking(page);
  await gentle(page, true);
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword", exact: true })
    .selectOption({ label: "walk" });
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  const results = page.getByRole("region", { name: "Keyword results" });
  await expect(results.locator("mark")).toHaveText("Walk");
  await expect(page.locator(".keyword-stats, .keyword-days")).toHaveCount(0);
  await page.locator(".keyword-history > summary").click();
  await expect(page.locator(".keyword-history")).toContainText(
    "Gentle view hides historical counts",
  );
  await expectNoSeriousViolations(page, "Gentle keyword sources");
  const keywordsBefore = (await storedJournal(page)).journal.keywords;
  await results
    .getByRole("button", { name: "Read source in Book View", exact: true })
    .click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("Synthetic source");
  await expect(
    page.getByRole("complementary", { name: "Pinned goals" }),
  ).toHaveCount(0);

  await gentle(page, false);
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword", exact: true })
    .selectOption({ label: "walk" });
  await page.locator(".keyword-history > summary").click();
  await expect(page.locator(".keyword-history")).toContainText(
    /matches · .*words ·/,
  );
  const after = (await storedJournal(page)).journal;
  expect(after.goals).toEqual(goalsBefore);
  expect(after.keywords).toEqual(keywordsBefore);
});
