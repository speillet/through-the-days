import {
  test,
  expect,
  seedJournal,
  openView,
  storedJournal,
  expectNoSeriousViolations,
  expectNoHorizontalOverflow,
} from "./fixtures";
import { savedFixture } from "./semantic-fixtures";

async function fixture() {
  const data = await savedFixture();
  data.saved.run.matches[0].review = "accepted";
  return data;
}
async function choose(page: import("@playwright/test").Page, id: string) {
  await openView(page, "Looking Back");
  await page.getByText("Find by reviewed topic", { exact: true }).click();
  await page
    .getByRole("combobox", { name: "Saved reviewed topic", exact: true })
    .selectOption(id);
  await page
    .getByRole("button", { name: "Find reviewed passages", exact: true })
    .click();
  return page.getByRole("region", { name: "Reviewed topic passages" });
}
test("compiled local topic recall preserves original writing and Book return without a provider", async ({
  page,
}) => {
  const { source, keywords, saved } = await fixture();
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
  });
  const before = (await storedJournal(page)).journal;
  const result = await choose(page, keywords.keywords[0].id);
  await expect(result.locator("blockquote")).toHaveText(
    "🌱 I replayed a fictional meeting much less today.",
  );
  await expect(result).toContainText("selected saved analyses");
  await result.getByRole("button", { name: "Read original source" }).click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("fictional meeting");
  await page.getByRole("button", { name: "Return to Looking Back" }).click();
  await expect(
    page.getByRole("combobox", { name: "Saved reviewed topic" }),
  ).toHaveValue(keywords.keywords[0].id);
  await expect(page.getByLabel("Topic from", { exact: true })).toHaveValue(
    "2026-10-24",
  );
  expect((await storedJournal(page)).journal).toEqual(before);
});
test("unreviewed and rejected interpretations cannot become retrieved accepted evidence", async ({
  page,
}) => {
  const { source, keywords, saved } = await savedFixture();
  const rejected = structuredClone(saved.run);
  rejected.id = crypto.randomUUID();
  rejected.matches[0].review = "rejected";
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run, rejected],
    semanticIds: [saved.run.id, rejected.id],
  });
  const result = await choose(page, keywords.keywords[0].id);
  await expect(result).toContainText(
    "No current reviewed passage is available",
  );
  await expect(result.locator("blockquote")).toHaveCount(0);
});
test("overlapping runs show one passage and retain separate method provenance", async ({
  page,
}) => {
  const { source, keywords, saved } = await fixture(),
    other = structuredClone(saved.run);
  other.id = crypto.randomUUID();
  other.method.promptVersion = "synthetic-other-version";
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run, other],
    semanticIds: [saved.run.id, other.id],
  });
  const result = await choose(page, keywords.keywords[0].id);
  await expect(
    result.getByRole("article", { name: "Reviewed topic passage" }),
  ).toHaveCount(1);
  await expect(result.getByLabel("Reviewed topic coverage")).toContainText(
    "1 distinct matching passage",
  );
  await result
    .getByText("Accepted associations and methods", { exact: true })
    .click();
  await expect(result).toContainText("semantic-topics-1");
  await expect(result).toContainText("synthetic-other-version");
  expect((await storedJournal(page)).journal.semanticRuns).toEqual([
    saved.run,
    other,
  ]);
});
test("excluded original sources and hidden topics cannot expose retained quotations", async ({
  page,
}) => {
  const { source, keywords, saved } = await fixture();
  source.includeInInsights = false;
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
  });
  const result = await choose(page, keywords.keywords[0].id);
  await expect(result).toContainText(
    "Some saved analyses have changed or unavailable sources",
  );
  await expect(result.locator("blockquote")).toHaveCount(0);
  source.includeInInsights = true;
  keywords.keywords[0].hidden = true;
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
  });
  await openView(page, "Looking Back");
  await page.getByText("Find by reviewed topic", { exact: true }).click();
  await expect(
    page.getByRole("option", { name: "rumination", exact: true }),
  ).toHaveCount(0);
});
test("Gentle view keeps topic sources and methods while hiding optional counts", async ({
  page,
}) => {
  const { source, keywords, saved } = await fixture();
  await seedJournal(page, {
    active: [source],
    keywords,
    semanticRuns: [saved.run],
    semanticIds: [saved.run.id],
    preferences: { gentle: true },
  });
  const result = await choose(page, keywords.keywords[0].id);
  await expect(result.locator("blockquote")).toBeVisible();
  await expect(result.getByLabel("Reviewed topic coverage")).toHaveCount(0);
  await result
    .getByText("Accepted associations and methods", { exact: true })
    .click();
  await expect(result).toContainText("semantic-topics-1");
  await result.getByRole("button", { name: "Read original source" }).click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("fictional meeting");
});
for (const theme of ["light", "dark"] as const)
  test(`reviewed topic recall stays accessible in ${theme} at a smaller window`, async ({
    page,
  }) => {
    const { source, keywords, saved } = await fixture();
    await seedJournal(page, {
      active: [source],
      keywords,
      semanticRuns: [saved.run],
      semanticIds: [saved.run.id],
      preferences: { theme },
    });
    await page.setViewportSize({ width: 800, height: 650 });
    const result = await choose(page, keywords.keywords[0].id);
    await result
      .getByText("Accepted associations and methods", { exact: true })
      .click();
    await expectNoHorizontalOverflow(page, `reviewed topics ${theme}`);
    await expectNoSeriousViolations(page, `reviewed topics ${theme}`);
  });
