import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  test,
} from "./fixtures";

test("manual tags remain compact, keyboard accessible and source-linked after restart", async ({
  page,
}) => {
  const source = entry(
    "2026-11-22",
    "morning",
    "Synthetic source for a manual tag.",
  );
  await seedJournal(page, {
    active: [
      source,
      entry("2026-11-21", "morning", "Synthetic untagged source."),
    ],
  });
  await openView(page, "Calendar");
  await page.getByRole("button", { name: "Read Morning in Book View" }).click();
  await page
    .locator("summary")
    .filter({ hasText: /^Tags$/ })
    .click();
  const input = page.getByRole("combobox", { name: "Find or create a tag" });
  await input.fill("Reading");
  await page
    .getByRole("button", { name: "Create and add tag", exact: true })
    .click();
  await expect(
    page.getByRole("button", { name: "Remove Reading from this entry" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Manage tags" }).click();
  const dialog = page.getByRole("dialog", { name: "Manage tags" });
  await dialog
    .getByRole("combobox", { name: "Tag to edit" })
    .selectOption({ label: "Reading" });
  await dialog.getByRole("checkbox", { name: "Favourite" }).check();
  await dialog.getByRole("textbox", { name: "Tag name" }).fill("Quiet reading");
  await expectNoSeriousViolations(page, "Tag manager");
  await dialog.getByRole("button", { name: "Save tag" }).click();
  await expect(
    dialog.getByRole("combobox", { name: "Tag to edit" }),
  ).toHaveValue("");
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await page.reload();
  await openView(page, "My Journal");
  await page
    .getByRole("combobox", { name: "Tag filter" })
    .selectOption({ label: "★ Quiet reading" });
  await expect(
    page.getByText("Synthetic untagged source.", { exact: true }),
  ).toHaveCount(0);
  await page.getByRole("button", { name: "Read Morning in Book View" }).click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText("Synthetic source for a manual tag.");
  await page.locator("summary").filter({ hasText: /^Tags/ }).click();
  await expect(
    page.getByRole("button", { name: "Remove Quiet reading from this entry" }),
  ).toBeVisible();
  await expectNoSeriousViolations(page, "Tagged entry");
});
