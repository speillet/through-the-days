import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  test,
} from "./fixtures";

test("independent goals retain periods after a confirmed lapse and audit undo", async ({
  page,
}) => {
  await seedJournal(page, {
    active: [
      entry(
        "2026-11-22",
        "morning",
        "Synthetic countdown request, urge and intrusive thought.",
      ),
    ],
  });
  await openView(page, "Goals & Counters");
  for (const title of ["Synthetic first goal", "Synthetic second goal"]) {
    await page.getByRole("button", { name: "New goal", exact: true }).click();
    const dialog = page.getByRole("dialog", { name: "New goal" });
    await dialog.getByLabel("Goal title").fill(title);
    await dialog.getByLabel("Start date and time").fill("2026-11-01T10:00");
    await expectNoSeriousViolations(page, "Goal settings");
    await dialog.getByRole("button", { name: "Save goal" }).click();
    await expect(dialog).toHaveCount(0);
  }
  const first = page.getByRole("article", { name: "Synthetic first goal" }),
    second = page.getByRole("article", { name: "Synthetic second goal" });
  await expect(first).toContainText("21 completed 24-hour intervals");
  await first
    .getByRole("button", { name: "Record a lapse", exact: true })
    .click();
  const confirmation = page.getByRole("dialog", { name: "Record a lapse" });
  await expect(
    confirmation.getByRole("button", { name: "Confirm lapse" }),
  ).toBeDisabled();
  await confirmation
    .getByLabel("Date and time (Europe/Paris)")
    .fill("2026-11-15T10:00");
  await confirmation
    .getByRole("checkbox", { name: "I confirm this lapse for this goal." })
    .check();
  await confirmation.getByRole("button", { name: "Confirm lapse" }).click();
  await expect(confirmation).toHaveCount(0);
  await expect(first).toContainText("7 completed 24-hour intervals");
  await expect(second).toContainText("21 completed 24-hour intervals");
  await first.getByText("Overall journey & history", { exact: true }).click();
  await expect(first).toContainText("Previous period: 14");
  await first.getByRole("button", { name: "Undo event", exact: true }).click();
  await expect(first).toContainText("21 completed 24-hour intervals");
  await expect(first).toContainText("undone");
  await expectNoSeriousViolations(page, "Goal journey");
  await page.reload();
  await openView(page, "Goals & Counters");
  await expect(
    page.getByRole("article", { name: "Synthetic first goal" }),
  ).toContainText("21 completed 24-hour intervals");
});

test("pinned goal visibility is independent in Today Calendar and Book View", async ({
  page,
}) => {
  await seedJournal(page, {
    active: [entry("2026-11-22", "morning", "Synthetic preserved writing.")],
  });
  await openView(page, "Goals & Counters");
  await page.getByRole("button", { name: "New goal", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "New goal" });
  await dialog.getByLabel("Goal title").fill("Synthetic pinned goal");
  await dialog.getByLabel("Start date and time").fill("2026-11-01T10:00");
  await dialog.getByRole("checkbox", { name: "Today", exact: true }).check();
  await dialog.getByRole("checkbox", { name: "Calendar", exact: true }).check();
  await dialog
    .getByRole("checkbox", { name: "Book View", exact: true })
    .check();
  await dialog.getByRole("button", { name: "Save goal" }).click();
  await expect(dialog).toHaveCount(0);
  for (const view of ["Today", "Calendar", "Book View"] as const) {
    await openView(page, view);
    await expect(
      page.getByRole("complementary", { name: "Pinned goals" }),
    ).toContainText("Synthetic pinned goal");
  }
  await openView(page, "Goals & Counters");
  await page.getByRole("button", { name: "Edit goal", exact: true }).click();
  const edit = page.getByRole("dialog", { name: "Edit goal" });
  for (const name of ["Calendar", "Book View"] as const) {
    await edit.getByRole("checkbox", { name, exact: true }).uncheck();
  }
  await edit.getByRole("button", { name: "Save goal" }).click();
  await expect(edit).toHaveCount(0);
  for (const view of ["Calendar", "Book View"] as const) {
    await openView(page, view);
    await expect(
      page.getByRole("complementary", { name: "Pinned goals" }),
    ).toHaveCount(0);
  }
  await openView(page, "Today");
  await expect(
    page.getByRole("complementary", { name: "Pinned goals" }),
  ).toContainText("Synthetic pinned goal");
});

test("reduce and build use their own targets and retain dated reports", async ({
  page,
}) => {
  await seedJournal(page, {});
  await openView(page, "Goals & Counters");
  for (const mode of ["reduce", "build"] as const) {
    await page.getByRole("button", { name: "New goal", exact: true }).click();
    const dialog = page.getByRole("dialog", { name: "New goal" });
    await dialog.getByLabel("Goal title").fill(`Synthetic ${mode}`);
    await dialog.getByLabel("Tracking mode").selectOption(mode);
    await dialog.getByLabel("Start date and time").fill("2026-11-01T10:00");
    await dialog
      .getByLabel(
        mode === "reduce"
          ? "Target maximum occurrences"
          : "Target minimum activity days",
      )
      .fill("2");
    await dialog.getByRole("button", { name: "Save goal" }).click();
    await expect(dialog).toHaveCount(0);
    const card = page.getByRole("article", { name: `Synthetic ${mode}` });
    await card
      .getByRole("button", {
        name: mode === "reduce" ? "Record occurrences" : "Record activity",
        exact: true,
      })
      .click();
    const event = page.getByRole("dialog");
    await event
      .getByLabel("Date and time (Europe/Paris)")
      .fill("2026-11-21T12:00");
    if (mode === "reduce")
      await event.getByLabel("Occurrences", { exact: true }).fill("3");
    await event.getByRole("button", { name: "Save event" }).click();
    await expect(event).toHaveCount(0);
    await expect(card).toContainText(
      mode === "reduce"
        ? "3 reported occurrences · target at most 2"
        : "1 activity day · target at least 2",
    );
    await expect(card).not.toContainText("completed 24-hour intervals");
  }
  await expectNoSeriousViolations(page, "Reduce and build goals");
});
