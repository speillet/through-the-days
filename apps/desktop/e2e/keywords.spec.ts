import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  storedJournal,
  test,
} from "./fixtures";

test("local keyword exploration counts eligible writing and opens the exact original source", async ({
  page,
}) => {
  const source = entry(
    "2026-11-22",
    "morning",
    "🌿 Walk walk. Synthetic writing.",
  );
  await seedJournal(page, {
    active: [
      source,
      entry("2026-11-22", "evening", "walk private writing", {
        includeInInsights: false,
      }),
    ],
  });
  await openView(page, "Keywords & Tags");
  await page.getByRole("textbox", { name: "Word or phrase" }).fill("walk");
  await page.getByRole("button", { name: "Last 7 days", exact: true }).click();
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  const result = page.getByRole("region", { name: "Keyword results" });
  await expect(
    result.getByText("1 of 7 dates · 1 entry", { exact: true }),
  ).toBeVisible();
  await expect(result.locator("mark")).toHaveCount(2);
  await expect(
    result.getByText("walk private writing", { exact: true }),
  ).toHaveCount(0);
  await expectNoSeriousViolations(page, "Keyword results");
  await result
    .getByRole("button", { name: "Read source in Book View" })
    .first()
    .click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("Synthetic writing.");
  await page.getByRole("button", { name: "Return to Keywords & Tags" }).click();
  await expect(
    page.getByRole("textbox", { name: "Word or phrase" }),
  ).toHaveValue("walk");
});

test("explicit approved families retain versions, stay local and keep tag proposals separate", async ({
  page,
}) => {
  const source = entry(
    "2026-11-22",
    "morning",
    "Walk walking walked, walkway.",
  );
  await seedJournal(page, { active: [source] });
  await openView(page, "Book View");
  await page.locator(".entry-tags > summary").click();
  await page
    .getByRole("combobox", { name: "Find or create a tag" })
    .fill("Movement");
  await page
    .getByRole("button", { name: "Create and add tag", exact: true })
    .click();
  await page
    .getByRole("button", { name: "Remove Movement from this entry" })
    .click();
  await openView(page, "Keywords & Tags");
  await page.getByRole("textbox", { name: "Word or phrase" }).fill("walk");
  await page.getByRole("button", { name: "Save to keyword list" }).click();
  const editor = page.getByRole("dialog", { name: "Save keyword" });
  await editor
    .getByRole("textbox", { name: "Approved related forms, one per line" })
    .fill("walking\nwalked");
  await editor
    .getByRole("combobox", { name: "Optional tag suggestion rule" })
    .selectOption({ label: "Movement" });
  await expectNoSeriousViolations(page, "Keyword editor");
  await editor.getByRole("button", { name: "Save approved terms" }).click();
  await expect(editor).toHaveCount(0);
  await page
    .getByRole("combobox", { name: "Counting method" })
    .selectOption("lexicalFamily");
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  await expect(
    page.getByRole("region", { name: "Keyword results" }).locator("mark"),
  ).toHaveCount(3);
  expect((await storedJournal(page)).journal.tags?.annotations).toHaveLength(0);
  await page.getByRole("button", { name: "Approve tag suggestion" }).click();
  await expect
    .poll(
      async () =>
        (await storedJournal(page)).journal.tags?.annotations[0]?.origin,
    )
    .toBe("lexicalRule");
  await page.reload();
  await openView(page, "Keywords & Tags");
  await page
    .getByRole("combobox", { name: "Saved keyword" })
    .selectOption({ label: "walk" });
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  await expect(
    page.getByRole("region", { name: "Keyword results" }).locator("mark"),
  ).toHaveCount(1);
  const saved = (await storedJournal(page)).journal.keywords!;
  expect(saved.runs.map((r) => r.method)).toEqual(["lexicalFamily", "exact"]);
});

test("a word selected in Book View becomes an explicit local analysis input", async ({
  page,
}) => {
  await seedJournal(page, {
    active: [entry("2026-11-22", "morning", "Synthetic selected phrase.")],
  });
  await openView(page, "Book View");
  await page
    .getByText("Synthetic selected phrase.", { exact: true })
    .selectText();
  await page
    .getByRole("button", {
      name: "Analyse selected text: “Synthetic selected phrase.”",
    })
    .click();
  await expect(
    page.getByRole("heading", { name: "Keywords & Tags" }),
  ).toBeVisible();
  await expect(
    page.getByRole("textbox", { name: "Word or phrase" }),
  ).toHaveValue("Synthetic selected phrase.");
  await expect(
    page.getByRole("region", { name: "Keyword results" }),
  ).toHaveCount(0);
  await page
    .getByRole("button", { name: "Analyse locally", exact: true })
    .click();
  await expect(
    page.getByRole("region", { name: "Keyword results" }).locator("mark"),
  ).toHaveCount(1);
});
