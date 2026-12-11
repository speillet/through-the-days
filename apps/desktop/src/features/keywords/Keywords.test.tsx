import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
import { newKeyword } from "../../domain/keywords";
import { newTag } from "../../domain/tags";
import type { KeywordReport } from "@through-the-days/contracts";
const preview = () =>
  createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-10T12:00:00Z"),
  });
const source = () => ({
  ...newDraft("2026-12-10", "morning", "Europe/Paris"),
  document: {
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: [
          { type: "text", text: "Walk walking walked. Synthetic source." },
        ],
      },
    ],
  },
});
it("analyses on request, preserves separate denominators and opens the exact source in Book View", async () => {
  const api = preview();
  const entry = await api.saveEntry(source());
  const analyse = vi.spyOn(api, "analyseKeywords");
  render(<App api={api} initialView="keywords" />);
  const user = userEvent.setup();
  await user.type(
    await screen.findByRole("textbox", { name: "Word or phrase" }),
    "walk",
  );
  expect(analyse).not.toHaveBeenCalled();
  await user.click(screen.getByRole("button", { name: "Last 7 days" }));
  await user.click(screen.getByRole("button", { name: "Analyse locally" }));
  const results = await screen.findByRole("region", {
    name: "Keyword results",
  });
  expect(within(results).getByText("Exact matches")).toBeInTheDocument();
  expect(
    within(results).getByText("1 of 7 dates · 1 entry"),
  ).toBeInTheDocument();
  expect(
    within(results).getByText("Walk", { selector: "mark" }),
  ).toBeInTheDocument();
  await user.click(
    within(results).getByRole("button", { name: "Read source in Book View" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent("Synthetic source.");
  await user.click(
    screen.getByRole("button", { name: "Return to Keywords & Tags" }),
  );
  expect(
    await screen.findByRole("textbox", { name: "Word or phrase" }),
  ).toHaveValue("walk");
  expect((await api.listEntries())[0].id).toBe(entry.id);
});
it("saves only explicitly approved forms and keeps local tag suggestions pending until approved", async () => {
  const api = preview();
  await api.saveEntry(source());
  const tag = newTag("Reading");
  await api.changeTags({ action: "save", tag }, 0);
  render(<App api={api} initialView="keywords" />);
  const user = userEvent.setup();
  await user.type(
    await screen.findByRole("textbox", { name: "Word or phrase" }),
    "walk",
  );
  await waitFor(() =>
    expect(
      screen.getByRole("button", { name: "Save to keyword list" }),
    ).toBeEnabled(),
  );
  await user.click(
    screen.getByRole("button", { name: "Save to keyword list" }),
  );
  const dialog = await screen.findByRole("dialog", { name: "Save keyword" });
  await user.type(
    within(dialog).getByRole("textbox", {
      name: "Approved related forms, one per line",
    }),
    "walking\nwalked",
  );
  await user.selectOptions(
    within(dialog).getByRole("combobox", {
      name: "Optional tag suggestion rule",
    }),
    tag.id,
  );
  await user.click(
    within(dialog).getByRole("button", { name: "Save approved terms" }),
  );
  await waitFor(() => expect(dialog).not.toBeInTheDocument());
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Counting method" }),
    "lexicalFamily",
  );
  await user.click(screen.getByRole("button", { name: "Analyse locally" }));
  const pending = await screen.findByRole("region", {
    name: "Pending tag suggestions",
  });
  expect((await api.getTags()).annotations).toHaveLength(0);
  await user.click(
    within(pending).getByRole("button", { name: "Approve tag suggestion" }),
  );
  await waitFor(async () =>
    expect((await api.getTags()).annotations[0].origin).toBe("lexicalRule"),
  );
});
it("clears stale passages immediately and ignores an older pending response after a source edit", async () => {
  const api = preview();
  const entry = await api.saveEntry(source());
  const actual = await api.analyseKeywords({
    from: entry.date,
    to: entry.date,
    selection: { kind: "text", term: "walk", caseSensitive: false },
  });
  let finish!: (report: KeywordReport) => void;
  vi.spyOn(api, "analyseKeywords").mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  render(<App api={api} initialView="keywords" />);
  const user = userEvent.setup();
  await user.type(
    await screen.findByRole("textbox", { name: "Word or phrase" }),
    "walk",
  );
  await user.click(screen.getByRole("button", { name: "Analyse locally" }));
  window.dispatchEvent(new Event("journal-changed"));
  finish(actual);
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: "Keyword results" }),
    ).not.toBeInTheDocument(),
  );
  expect(
    await screen.findByText(
      "Sources or definitions changed. Run local analysis again to see current passages.",
    ),
  ).toBeInTheDocument();
});
it("hides a saved keyword and its historical results until explicitly shown for editing", async () => {
  const api = preview();
  await api.saveEntry(source());
  const keyword = newKeyword("walk");
  await api.saveKeyword(keyword, 0);
  await api.analyseKeywords({
    from: "2026-12-10",
    to: "2026-12-10",
    selection: { kind: "saved", id: keyword.id, method: "exact" },
  });
  const library = await api.getKeywordLibrary();
  await api.saveKeyword(
    { ...library.keywords[0], hidden: true },
    library.revision,
  );
  render(<App api={api} initialView="keywords" />);
  const user = userEvent.setup();
  const selected = await screen.findByRole("combobox", {
    name: "Saved keyword",
  });
  await waitFor(() =>
    expect(
      within(selected).queryByRole("option", { name: "walk" }),
    ).not.toBeInTheDocument(),
  );
  await user.click(
    screen.getByRole("checkbox", { name: "Show hidden keywords for editing" }),
  );
  await user.selectOptions(selected, keyword.id);
  expect(
    screen.getByRole("button", { name: "Analyse locally" }),
  ).toBeDisabled();
  expect(screen.queryByText(/Previous runs/)).not.toBeInTheDocument();
});

it("hides current and historical keyword metrics in Gentle view while preserving sources and saved runs", async () => {
  const api = preview(),
    user = userEvent.setup();
  await api.saveEntry(source());
  let library = await api.saveKeyword(newKeyword("walk"), 0);
  const keyword = library.keywords[0];
  const request = {
    from: "2026-12-10",
    to: "2026-12-10",
    selection: {
      kind: "saved" as const,
      id: keyword.id,
      method: "exact" as const,
    },
  };
  await api.analyseKeywords(request);
  library = await api.getKeywordLibrary();
  const { setPreferences } = await import("../today/testing");
  await setPreferences(api, { gentle: true });
  render(<App api={api} initialView="keywords" />);
  await screen.findByRole("option", { name: "walk" });
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Saved keyword" }),
    keyword.id,
  );
  await user.click(screen.getByRole("button", { name: "Analyse locally" }));
  const results = await screen.findByRole("region", {
    name: "Keyword results",
  });
  expect(
    within(results).getByRole("button", { name: "Read source in Book View" }),
  ).toBeInTheDocument();
  expect(
    within(results).queryByText("Occurrences", { exact: true }),
  ).not.toBeInTheDocument();
  expect(
    within(results).queryByRole("list", {
      name: "Recorded dates and missing observations",
    }),
  ).not.toBeInTheDocument();
  expect(within(results).queryByText(/^Passages \d/)).not.toBeInTheDocument();
  await user.click(screen.getByText(/Previous runs/, { selector: "summary" }));
  const history = document.querySelector(".keyword-history") as HTMLElement;
  expect(history).not.toHaveTextContent(/matches · .*words ·/);
  const retained = await api.getKeywordLibrary();
  await user.click(screen.getByRole("button", { name: "Settings" }));
  await user.click(await screen.findByRole("switch", { name: "Gentle view" }));
  await user.click(screen.getByRole("button", { name: "Keywords & Tags" }));
  await screen.findByRole("option", { name: "walk" });
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Saved keyword" }),
    keyword.id,
  );
  await user.click(screen.getByText(/Previous runs/, { selector: "summary" }));
  expect(document.querySelector(".keyword-history")).toHaveTextContent(
    /matches · .*words ·/,
  );
  expect(await api.getKeywordLibrary()).toEqual(retained);
  expect(retained.runs.length).toBe(library.runs.length + 1);
});
