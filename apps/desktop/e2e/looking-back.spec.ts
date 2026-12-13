import type { MemoryCard } from "@through-the-days/contracts";
import { fnv1a } from "../src/api/reading-preview";
import {
  test, expect, entry, seedJournal, openView, storedJournal,
  expectNoSeriousViolations, expectNoHorizontalOverflow,
} from "./fixtures";

// Multilingual fixture: preserve original-language journal input.
const TEXT = "🌱 Synthetic journée paisible in a fictional garden.";
function fixture() {
  const source = entry("2026-11-22", "morning", TEXT);
  const card: MemoryCard = {
    id: crypto.randomUUID(), revision: 1, createdAt: 1795338000,
    title: "A moment I chose", hidden: false,
    source: {
      entryId: source.id, entryRevision: source.revision, field: "writing",
      startOffset: 0, endOffset: TEXT.length,
      fingerprint: fnv1a(TEXT).toString(16).padStart(8, "0").repeat(8),
    },
    date: source.date, slot: source.slot,
    method: "source-linked-memory-v1",
    offsets: "utf16-code-units-half-open-field-v1",
  };
  return { source, card, memoryCards: [card], memoryIds: { [card.id]: "a".repeat(64) } };
}
test("literal original passages become memories only after an explicit pin and survive reload", async ({ page }) => {
  const source = entry("2026-11-22", "morning", TEXT);
  await seedJournal(page, { active: [source] });
  await openView(page, "Looking Back");
  await page.getByRole("searchbox", { name: "Words to find" }).fill("journee");
  await page.getByRole("button", { name: "Find passages" }).click();
  const result = page.getByRole("region", { name: "Matching passages" });
  await expect(result.locator("blockquote")).toHaveText(TEXT);
  expect((await storedJournal(page)).journal.memoryCards ?? []).toHaveLength(0);
  await result.getByRole("button", { name: "Pin this moment" }).click();
  const dialog = page.getByRole("dialog", { name: "Pin a moment" });
  await dialog.getByRole("textbox", { name: "Memory title" }).fill("My chosen moment");
  await dialog.getByRole("button", { name: "Pin memory" }).click();
  const pins = page.getByRole("region", { name: "Pinned memories" });
  await expect(pins.getByRole("heading", { name: "My chosen moment" })).toBeVisible();
  await pins.getByRole("button", { name: "Read original source" }).click();
  await expect(page.getByRole("article", { name: "Morning journal entry" })).toContainText(TEXT);
  await page.getByRole("button", { name: "Return to Looking Back" }).click();
  await expect(page.getByRole("searchbox", { name: "Words to find" })).toHaveValue("journee");
  await page.reload();
  await openView(page, "Looking Back");
  await expect(pins.locator("blockquote")).toHaveText(TEXT);
  const saved = (await storedJournal(page)).journal;
  expect(saved.memoryCards?.[0].title).toBe("My chosen moment");
  expect(JSON.stringify(saved.memoryCards)).not.toContain(TEXT);
  expect(saved.entries[0].entry.revision).toBe(source.revision);
});

test("card title, visibility and removal stay independent of the original journal", async ({ page }) => {
  const f = fixture();
  await seedJournal(page, { active: [f.source], ...f });
  await openView(page, "Looking Back");
  const pins = page.getByRole("region", { name: "Pinned memories" });
  await pins.getByRole("button", { name: "Edit title" }).click();
  const dialog = page.getByRole("dialog", { name: "Edit memory title" });
  await dialog.getByRole("textbox", { name: "Memory title" }).fill("A title of my own");
  await dialog.getByRole("button", { name: "Save title" }).click();
  await pins.getByRole("button", { name: "Hide card" }).click();
  await expect(pins.locator("blockquote")).toHaveCount(0);
  await pins.getByRole("checkbox", { name: "Show hidden cards" }).check();
  await expect(pins).toContainText("This card is hidden.");
  await pins.getByRole("button", { name: "Show card" }).click();
  await expect(pins.locator("blockquote")).toHaveText(TEXT);
  await pins.getByRole("button", { name: "Remove card" }).click();
  await page.getByRole("dialog", { name: "Remove this memory card?" }).getByRole("button", { name: "Remove memory" }).click();
  await expect(pins.getByRole("article")).toHaveCount(0);
  const saved = (await storedJournal(page)).journal;
  expect(saved.entries[0].entry).toEqual(f.source);
  expect(saved.memoryCards).toHaveLength(0);
});

test("excluded sources reveal no quote and Gentle keeps a chosen title without coverage counts", async ({ page }) => {
  const f = fixture();
  await seedJournal(page, {
    ...f, active: [{ ...f.source, includeInInsights: false, revision: 2 }],
    preferences: { gentle: true },
  });
  await openView(page, "Looking Back");
  const pins = page.getByRole("region", { name: "Pinned memories" });
  await expect(pins).toContainText("A moment I chose");
  await expect(pins).toContainText("Source changed or unavailable");
  await expect(pins.locator("blockquote")).toHaveCount(0);
  await page.getByRole("searchbox", { name: "Words to find" }).fill("journee");
  await page.getByRole("button", { name: "Find passages" }).click();
  await expect(page.getByRole("region", { name: "Matching passages" })).toContainText("This does not mean the experience was absent.");
  await expect(page.getByLabel("Search coverage")).toHaveCount(0);
});

for (const theme of ["light", "dark"] as const) {
  test("Looking Back and its title dialog are accessible in " + theme, async ({ page }) => {
    const f = fixture();
    await page.setViewportSize({ width: 800, height: 650 });
    await seedJournal(page, { ...f, active: [f.source], preferences: { theme } });
    await openView(page, "Looking Back");
    await expect(page.getByRole("heading", { name: "A moment I chose" })).toBeVisible();
    await expectNoHorizontalOverflow(page, "Looking Back " + theme);
    await expectNoSeriousViolations(page, "Looking Back " + theme);
    await page.getByRole("button", { name: "Edit title" }).click();
    await expect(page.getByRole("textbox", { name: "Memory title" })).toBeFocused();
    await expectNoSeriousViolations(page, "Memory title dialog " + theme);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
}
