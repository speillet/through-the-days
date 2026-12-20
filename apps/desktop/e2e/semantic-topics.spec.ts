import {
  test,
  expect,
  seedJournal,
  openView,
  expectNoSeriousViolations,
} from "./fixtures";
import { savedFixture } from "./semantic-fixtures";
test("saved semantic associations retain distinct review state and source navigation while remote sending stays gated", async ({
  page,
}) => {
  const { source, keywords, saved } = await savedFixture();
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
  });
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword", exact: true })
    .selectOption(keywords.keywords[0].id);
  await page
    .getByRole("button", { name: "Semantic topics (AI)", exact: true })
    .click();
  const run = page.getByRole("region", { name: "Saved semantic run" });
  await expect(run).toContainText("Qualified or reduced reference");
  await expect(run.locator("blockquote")).toHaveText(
    "🌱 I replayed a fictional meeting much less today.",
  );
  await run.getByLabel("Review association").selectOption("accepted");
  await expect(run).toContainText("1 accepted associations");
  await expect(
    page.getByRole("button", { name: "Preview exact AI input" }),
  ).toBeDisabled();
  await expectNoSeriousViolations(page, "Semantic source review");
  await run.getByRole("button", { name: "Read original source" }).click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("fictional meeting");
  await page.getByRole("button", { name: "Return to Keywords & Tags" }).click();
  await page
    .getByRole("button", { name: "Semantic topics (AI)", exact: true })
    .click();
  await expect(
    page.getByRole("region", { name: "Saved semantic run" }),
  ).toContainText("1 accepted associations");
});
test("Gentle semantic review hides metrics and excluded sources cannot resurrect saved quotations", async ({
  page,
}) => {
  const { source, keywords, saved } = await savedFixture();
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
    preferences: { gentle: true },
  });
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword", exact: true })
    .selectOption(keywords.keywords[0].id);
  await page
    .getByRole("button", { name: "Semantic topics (AI)", exact: true })
    .click();
  const run = page.getByRole("region", { name: "Saved semantic run" });
  await expect(run.locator("blockquote")).toBeVisible();
  await expect(run).not.toContainText("proposed passages ·");
  await seedJournal(page, {
    active: [{ ...source, includeInInsights: false, revision: 2 }],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
    preferences: { gentle: true },
  });
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword", exact: true })
    .selectOption(keywords.keywords[0].id);
  await page
    .getByRole("button", { name: "Semantic topics (AI)", exact: true })
    .click();
  await expect(
    page.getByRole("region", { name: "Saved semantic run" }),
  ).toContainText("Sources or topic changed");
  await expect(page.locator(".semantic-topics blockquote")).toHaveCount(0);
  await page.getByRole("button", { name: "Delete saved run" }).click();
  await expect(
    page.getByRole("region", { name: "Saved semantic run" }),
  ).toHaveCount(0);
});
