import type { QuestionAnswer } from "@through-the-days/contracts";
import { fnv1a } from "../src/api/reading-preview";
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
const TEXT = "Synthetic private garden report.";
const digest = (s: string) => fnv1a(s).toString(16).padStart(8, "0").repeat(8);
function fixture() {
  const source = entry("2026-11-22", "morning", TEXT);
  const answer: QuestionAnswer = {
    id: crypto.randomUUID(),
    revision: 1,
    createdAt: 1795338000,
    title: "A chosen journal answer",
    from: source.date,
    to: source.date,
    slot: null,
    method: {
      model: "gpt-5.4-mini-2026-03-17",
      promptVersion: "journal-questions-1",
      schemaVersion: "journal-questions-schema-1",
    },
    contextVersion: "journal-question-context-v1",
    offsets: "utf16-code-units-half-open-field-v1",
    scopeFingerprint: digest(JSON.stringify([[source.id, source.revision]])),
    fingerprint: "a".repeat(64),
    coverage: {
      calendarDays: 1,
      eligibleEntries: 1,
      recordedDates: 1,
      matchingFields: 1,
    },
    sources: [
      {
        id: "passage-1",
        source: {
          entryId: source.id,
          entryRevision: 1,
          field: "writing",
          startOffset: 0,
          endOffset: TEXT.length,
          fingerprint: digest(TEXT),
        },
        date: source.date,
        slot: source.slot,
      },
    ],
    interpretations: [
      {
        interpretation: { kind: "recollection", passageIds: ["passage-1"] },
        review: "unreviewed",
      },
    ],
  };
  return {
    source,
    questionAnswers: [answer],
    questionIds: { [answer.id]: "a".repeat(64) },
  };
}
test("local question evidence works without a model and no ordinary search sends text", async ({
  page,
}) => {
  await seedJournal(page, { active: [entry("2026-11-22", "morning", TEXT)] });
  await openView(page, "Ask My Journal");
  await page.getByRole("searchbox", { name: "Words to find" }).fill("garden");
  await page.getByRole("button", { name: "Find passages" }).click();
  await expect(
    page.getByRole("region", { name: "Passages for your question" }),
  ).toContainText(TEXT);
  await page
    .getByRole("textbox", { name: "Your question" })
    .fill("What did I record?");
  await expect(
    page.getByRole("button", { name: "Preview question and sources" }),
  ).toBeDisabled();
  expect(
    (await storedJournal(page)).journal.questionAnswers ?? [],
  ).toHaveLength(0);
});
test("exact question consent excludes deselected passages and cancellation makes no request", async ({
  page,
}) => {
  await seedJournal(page, {
    active: [
      entry("2026-11-22", "morning", TEXT),
      entry("2026-11-22", "evening", "Synthetic private evening garden."),
    ],
  });
  await page.goto("/e2e/question-harness.html");
  await page.getByRole("searchbox", { name: "Words to find" }).fill("garden");
  await page.getByRole("button", { name: "Find passages" }).click();
  await page
    .getByRole("checkbox", { name: /Use source from.*Evening/ })
    .uncheck();
  await page
    .getByRole("textbox", { name: "Your question" })
    .fill("Synthetic question harness: what did I record?");
  await page
    .getByRole("button", { name: "Preview question and sources" })
    .click();
  const preview = page.getByRole("dialog", {
    name: "Send this question to OpenAI?",
  });
  await expect(preview).toContainText(TEXT);
  await expect(preview).not.toContainText("Synthetic private evening garden.");
  await preview.getByRole("button", { name: "Cancel", exact: true }).click();
  expect(
    await page.locator("html").getAttribute("data-question-fixture-calls"),
  ).toBe("0");
  await expect(
    page.getByRole("region", { name: "Temporary answer" }),
  ).toHaveCount(0);
});
test("a compiled question answer persists only after an explicit selection and title", async ({
  page,
}) => {
  await seedJournal(page, { active: [entry("2026-11-22", "morning", TEXT)] });
  await page.goto("/e2e/question-harness.html");
  await page.getByRole("searchbox", { name: "Words to find" }).fill("garden");
  await page.getByRole("button", { name: "Find passages" }).click();
  await page
    .getByRole("textbox", { name: "Your question" })
    .fill("Synthetic question harness: what did I record?");
  await page
    .getByRole("button", { name: "Preview question and sources" })
    .click();
  await page
    .getByRole("dialog", { name: "Send this question to OpenAI?" })
    .getByRole("button", { name: "Send once" })
    .click();
  await expect(
    page.getByRole("region", { name: "Temporary answer" }),
  ).toBeVisible();
  expect(
    (await storedJournal(page)).journal.questionAnswers ?? [],
  ).toHaveLength(0);
  await page.getByRole("button", { name: "Save selected answer" }).click();
  const save = page.getByRole("dialog", { name: "Save this answer?" });
  await save
    .getByRole("textbox", { name: "Answer title" })
    .fill("A choice to retain");
  await save.getByRole("button", { name: "Save answer", exact: true }).click();
  await expect(
    page
      .getByRole("region", { name: "Saved answers" })
      .getByRole("heading", { name: "A choice to retain" }),
  ).toBeVisible();
  const records = (await storedJournal(page)).journal.questionAnswers!;
  expect(records).toHaveLength(1);
  expect(JSON.stringify(records)).not.toContain(TEXT);
  expect(JSON.stringify(records)).not.toContain("Synthetic question harness:");
});
test("saved answer evidence opens its source, preserves feedback and can be removed without editing the journal", async ({
  page,
}) => {
  const f = fixture();
  await seedJournal(page, { ...f, active: [f.source] });
  await openView(page, "Ask My Journal");
  const saved = page.getByRole("region", { name: "Saved answers" });
  await saved
    .getByRole("button", { name: "Read original source", exact: true })
    .click();
  await expect(
    page.getByRole("article", { name: "Morning journal entry" }),
  ).toContainText(TEXT);
  await page.getByRole("button", { name: "Return to Ask My Journal" }).click();
  await saved.getByRole("button", { name: "That's not how I see it" }).click();
  await expect(
    saved.getByRole("article", { name: "AI interpretation" }),
  ).toHaveCount(0);
  await expect(saved).toContainText("It is not treated as your belief.");
  await saved.getByRole("button", { name: "Delete saved answer" }).click();
  await page
    .getByRole("dialog", { name: "Delete this saved answer?" })
    .getByRole("button", { name: "Delete answer", exact: true })
    .click();
  await expect(
    saved.getByRole("heading", { name: "A chosen journal answer" }),
  ).toHaveCount(0);
  expect((await storedJournal(page)).journal.entries[0].entry).toEqual(
    f.source,
  );
});
test("excluded question sources show no old interpretation or quotation and Gentle hides coverage", async ({
  page,
}) => {
  const f = fixture();
  await seedJournal(page, {
    ...f,
    active: [{ ...f.source, includeInInsights: false, revision: 2 }],
    preferences: { gentle: true },
  });
  await openView(page, "Ask My Journal");
  const saved = page.getByRole("region", { name: "Saved answers" });
  await expect(saved).toContainText("Sources changed or unavailable");
  await expect(saved.locator("blockquote")).toHaveCount(0);
  await expect(
    saved.getByRole("article", { name: "AI interpretation" }),
  ).toHaveCount(0);
  await expect(page.getByLabel("Question coverage")).toHaveCount(0);
});
for (const theme of ["light", "dark"] as const) {
  test(
    "question reading and confirmation remain accessible in " + theme,
    async ({ page }) => {
      const f = fixture();
      await page.setViewportSize({ width: 800, height: 650 });
      await seedJournal(page, {
        ...f,
        active: [f.source],
        preferences: { theme },
      });
      await openView(page, "Ask My Journal");
      await expect(
        page.getByRole("heading", { name: "A chosen journal answer" }),
      ).toBeVisible();
      await expectNoHorizontalOverflow(page, "Question view " + theme);
      await expectNoSeriousViolations(page, "Question view " + theme);
      await page.getByRole("button", { name: "Delete saved answer" }).click();
      await expect(
        page.getByRole("dialog", { name: "Delete this saved answer?" }),
      ).toBeVisible();
      await expectNoSeriousViolations(
        page,
        "Question delete confirmation " + theme,
      );
      await page.keyboard.press("Escape");
    },
  );
}
