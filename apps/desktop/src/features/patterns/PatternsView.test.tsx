import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
import { stepDays } from "../../domain/dates";

it("compares recorded Morning values and keeps source navigation separate from the calculation", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-14T12:00:00Z"),
  });
  for (const [from, energy] of [
    ["2026-11-03", 2],
    ["2026-12-01", 8],
  ] as const)
    for (let i = 0; i < 14; i++) {
      await api.saveEntry({
        ...newDraft(stepDays(from, i)!, "morning", "UTC"),
        energy,
        document: {
          type: "doc",
          content: [
            {
              type: "paragraph",
              content: [{ type: "text", text: "Synthetic comparison source." }],
            },
          ],
        },
      });
    }
  const before = await api.listEntries(),
    user = userEvent.setup();
  render(<App api={api} initialView="patterns" />);
  await screen.findByRole("heading", { name: "Personal Patterns" });
  await user.click(
    screen.getByRole("button", { name: "Compare recorded data" }),
  );
  const table = await screen.findByRole("table", {
    name: "Morning comparisons",
  });
  const energy = within(table).getByRole("row", { name: /Energy/ });
  expect(energy).toHaveTextContent("2.0");
  expect(energy).toHaveTextContent("8.0");
  expect(energy).toHaveTextContent("+6.0");
  expect(within(table).getByRole("row", { name: /Mood/ })).toHaveTextContent(
    "Not enough data",
  );
  await user.click(
    screen.getByRole("button", { name: "Read Morning entries in Period A" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent("Synthetic comparison source.");
  await user.click(
    screen.getByRole("button", { name: "Return to Personal Patterns" }),
  );
  expect(
    await screen.findByRole("heading", { name: "Personal Patterns" }),
  ).toBeVisible();
  expect(screen.getByLabelText("Period A from")).toHaveValue("2026-10-20");
  expect(await api.listEntries()).toEqual(before);
});

it("honours hidden metrics and Gentle view while preserving source reading", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-14T12:00:00Z"),
  });
  await api.saveEntry({
    ...newDraft("2026-12-01", "morning", "UTC"),
    energy: 0,
    mood: 6,
  });
  const preferences = await api.getPreferences();
  await api.setPreferences({ ...preferences, timelineMetrics: ["energy"] });
  const user = userEvent.setup();
  render(<App api={api} initialView="patterns" />);
  await user.click(
    await screen.findByRole("button", { name: "Compare recorded data" }),
  );
  const table = await screen.findByRole("table", {
    name: "Morning comparisons",
  });
  expect(
    within(table).queryByRole("row", { name: /Mood/ }),
  ).not.toBeInTheDocument();
  expect(within(table).getByRole("row", { name: /Energy/ })).toHaveTextContent(
    "0.0",
  );
  expect(table).toHaveTextContent("Not enough data");
  await user.click(screen.getByRole("button", { name: "Settings" }));
  await user.click(await screen.findByRole("button", { name: "Gentle view" }));
  await user.click(screen.getByRole("switch", { name: "Gentle view" }));
  await user.click(screen.getByRole("button", { name: "Personal Patterns" }));
  expect(
    await screen.findByText(/Gentle view keeps numerical comparisons hidden/),
  ).toBeVisible();
  expect(screen.queryByRole("table")).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Read Period A" })).toBeEnabled();
  expect((await api.listEntries())[0].energy).toBe(0);
});

it("keeps journal comparisons usable when optional choices cannot be read", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-14T12:00:00Z"),
  });
  api.patternOptions = vi
    .fn()
    .mockRejectedValue({
      code: "storage",
      message: "Synthetic optional read failed.",
    });
  const user = userEvent.setup();
  render(<App api={api} initialView="patterns" />);
  expect(
    await screen.findByText(/Optional choices could not be checked/),
  ).toBeVisible();
  await user.click(
    screen.getByRole("button", { name: "Compare recorded data" }),
  );
  expect(
    await screen.findByRole("table", { name: "Morning comparisons" }),
  ).toHaveTextContent("Not enough data");
});

it("discards an old comparison after source permission changes", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-14T12:00:00Z"),
  });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-01", "morning", "UTC"),
    energy: 4,
  });
  let release!: () => void;
  const held = new Promise<void>((resolve) => {
    release = resolve;
  });
  const original = api.personalPatterns;
  api.personalPatterns = vi.fn(async (request) => {
    const report = await original(request);
    await held;
    return report;
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="patterns" />);
  await user.click(
    await screen.findByRole("button", { name: "Compare recorded data" }),
  );
  await waitFor(() => expect(api.personalPatterns).toHaveBeenCalledOnce());
  await act(async () => {
    await api.saveEntry({ ...entry, includeInInsights: false });
    window.dispatchEvent(new Event("journal-changed"));
  });
  await act(async () => {
    release();
    await held;
  });
  expect(await screen.findByText(/Sources may have changed/)).toBeVisible();
  expect(screen.queryByRole("table")).not.toBeInTheDocument();
});
