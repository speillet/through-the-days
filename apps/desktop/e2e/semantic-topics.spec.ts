import {
  test,
  expect,
  seedJournal,
  entry,
  openView,
  expectNoSeriousViolations,
} from "./fixtures";
import type {
  SemanticRun,
  SemanticSelection,
} from "@through-the-days/contracts";
import {
  newKeyword,
  KEYWORD_OFFSETS,
  KEYWORD_TOKENIZATION,
} from "../src/domain/keywords";
async function savedFixture() {
  const text = "🌱 I replayed a fictional meeting much less today.";
  const source = entry("2026-11-22", "morning", text);
  const keyword = { ...newKeyword("rumination"), revision: 1 };
  const selection: SemanticSelection = {
    keywordId: keyword.id,
    keywordRevision: 1,
    from: source.date,
    to: source.date,
    fields: [{ entryId: source.id, revision: 1, field: "writing" }],
  };
  const sources = [
    {
      id: "source-1",
      choice: {
        selection: selection.fields[0],
        date: source.date,
        slot: source.slot,
        label: "Writing",
        bytes: new TextEncoder().encode(text).length,
        words: 8,
        preview: text,
      },
      text,
    },
  ];
  // Frozen synthetic preview identity, not a production SHA-256 or model result.
  const serialized = JSON.stringify([selection, keyword.term, sources]);
  let hash = 0x811c9dc5;
  for (let i = 0; i < serialized.length; i++)
    hash = Math.imul(hash ^ serialized.charCodeAt(i), 0x01000193) >>> 0;
  const run: SemanticRun = {
    id: crypto.randomUUID(),
    revision: 1,
    createdAt: 1795338000,
    method: {
      model: "gpt-5.4-mini-2026-03-17",
      promptVersion: "semantic-topics-1",
      schemaVersion: "semantic-topics-schema-1",
    },
    selection,
    fingerprint: hash.toString(16).padStart(8, "0").repeat(8),
    catalogueVersion: "semantic-passages-v1",
    tokenization: KEYWORD_TOKENIZATION,
    offsets: KEYWORD_OFFSETS,
    mode: "topics",
    matches: [
      {
        interpretation: {
          passageId: "passage-1",
          relation: "qualified",
          confidence: "supported",
        },
        review: "unreviewed",
      },
    ],
  };
  return {
    source,
    keywords: { revision: 1, keywords: [keyword], runs: [] },
    saved: { run },
  };
}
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
