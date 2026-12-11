import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  storedJournal,
  test,
} from "./fixtures";

test("Gentle view hides local tracking and restores the same goal and keyword records", async ({
  page,
}) => {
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
  await page.getByRole("textbox",{name:"Word or phrase",exact:true}).fill("walk");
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
  await openView(page, "Settings");
  const gentle = page.getByRole("switch", { name: "Gentle view", exact: true });
  await page.locator("label.toggle").filter({ has: gentle }).click();
  await expect(gentle).toBeChecked();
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
  await openView(page, "Settings");
  await page
    .locator("label.toggle")
    .filter({
      has: page.getByRole("switch", { name: "Gentle view", exact: true }),
    })
    .click();
  await expect(
    page.getByRole("switch", { name: "Gentle view", exact: true }),
  ).not.toBeChecked();
  await openView(page, "Goals & Counters");
  await expect(
    page.getByRole("button", { name: "Dismiss reminder", exact: true }),
  ).toBeVisible();
  await expect(page.locator(".goal-progress")).toBeVisible();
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
