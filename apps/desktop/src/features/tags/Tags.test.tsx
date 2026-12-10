import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
import { newTag } from "../../domain/tags";

const preview = () =>
  createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-10T12:00:00Z"),
  });
it("creates, assigns and removes a tag on a saved journal entry", async () => {
  const api = preview();
  const entry = await api.saveEntry(
    newDraft("2026-12-10", "morning", "Europe/Paris"),
  );
  render(<App api={api} initialView="book" />);
  const user = userEvent.setup();
  await user.click(await screen.findByText(/^Tags/, { selector: "summary" }));
  await user.type(
    await screen.findByRole("combobox", { name: "Find or create a tag" }),
    "Reading",
  );
  await user.click(screen.getByRole("button", { name: "Create and add tag" }));
  expect(
    await screen.findByRole("button", {
      name: "Remove Reading from this entry",
    }),
  ).toBeInTheDocument();
  expect((await api.getTags()).annotations).toEqual([
    {
      tagId: expect.any(String),
      origin: "manual",
      target: { kind: "entry", id: entry.id },
    },
  ]);
  await user.click(
    screen.getByRole("button", { name: "Remove Reading from this entry" }),
  );
  await waitFor(async () =>
    expect((await api.getTags()).annotations).toHaveLength(0),
  );
});

it("filters dates by annotations, opens their exact source and retains them through rename and merge", async () => {
  const api = preview();
  const entry = await api.saveEntry({
    ...newDraft("2026-12-10", "morning", "Europe/Paris"),
    title: "Synthetic tagged writing",
  });
  await api.saveEntry({
    ...newDraft("2026-12-09", "morning", "Europe/Paris"),
    title: "Synthetic untagged writing",
  });
  const work = newTag("Work");
  const project = newTag("Project");
  await api.changeTags({ action: "save", tag: work }, 0);
  await api.changeTags({ action: "save", tag: project }, 1);
  await api.changeTags(
    {
      action: "assign",
      tagId: project.id,
      target: { kind: "date", date: entry.date },
      assigned: true,
    },
    2,
  );
  render(<App api={api} initialView="journal" />);
  const user = userEvent.setup();
  await waitFor(() =>
    expect(screen.getByRole("combobox", { name: "Tag filter" })).toBeEnabled(),
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Tag filter" }),
    project.id,
  );
  await waitFor(() =>
    expect(
      screen.queryByText("Synthetic untagged writing"),
    ).not.toBeInTheDocument(),
  );
  await user.click(
    await screen.findByRole("button", { name: /Read Morning in Book View/ }),
  );
  expect(
    await screen.findByRole("heading", { name: entry.title }),
  ).toBeInTheDocument();
  await user.click(screen.getByText(/^Tags/, { selector: "summary" }));
  await user.click(screen.getByRole("button", { name: "Manage tags" }));
  const dialog = await screen.findByRole("dialog", { name: "Manage tags" });
  await user.selectOptions(
    within(dialog).getByRole("combobox", { name: "Tag to edit" }),
    project.id,
  );
  await user.clear(within(dialog).getByRole("textbox", { name: "Tag name" }));
  await user.type(
    within(dialog).getByRole("textbox", { name: "Tag name" }),
    "Projects",
  );
  await user.click(within(dialog).getByRole("button", { name: "Save tag" }));
  await waitFor(async () =>
    expect(
      (await api.getTags()).tags.find((tag) => tag.id === project.id)?.name,
    ).toBe("Projects"),
  );
  expect(
    within(dialog).getByRole("combobox", { name: "Tag to edit" }),
  ).toHaveFocus();
  await user.selectOptions(
    within(dialog).getByRole("combobox", { name: "Tag to edit" }),
    project.id,
  );
  await user.selectOptions(
    within(dialog).getByRole("combobox", { name: "Merge into" }),
    work.id,
  );
  await user.click(
    within(dialog).getByRole("button", { name: "Confirm merge" }),
  );
  await waitFor(async () =>
    expect(
      (await api.searchEntries({ tagId: work.id })).map((source) => source.id),
    ).toEqual([entry.id]),
  );
  expect((await api.getTags()).annotations[0].tagId).toBe(project.id);
});

it("keeps unsaved tag edits after a failed save and retries explicitly", async () => {
  const api = preview();
  await api.saveEntry(newDraft("2026-12-10", "morning", "Europe/Paris"));
  const work = newTag("Work");
  await api.changeTags({ action: "save", tag: work }, 0);
  render(<App api={api} initialView="book" />);
  const user = userEvent.setup();
  await user.click(await screen.findByText(/^Tags/, { selector: "summary" }));
  await user.click(screen.getByRole("button", { name: "Manage tags" }));
  const dialog = await screen.findByRole("dialog", { name: "Manage tags" });
  await user.selectOptions(
    within(dialog).getByRole("combobox", { name: "Tag to edit" }),
    work.id,
  );
  const name = within(dialog).getByRole("textbox", { name: "Tag name" });
  await user.clear(name);
  await user.type(name, "Quiet work");
  vi.spyOn(api, "changeTags").mockRejectedValueOnce({
    code: "storage",
    message: "Synthetic save failed.",
  });
  await user.click(within(dialog).getByRole("button", { name: "Save tag" }));
  expect(await within(dialog).findByRole("alert")).toHaveTextContent(
    "Synthetic save failed.",
  );
  expect(name).toHaveValue("Quiet work");
  await user.click(within(dialog).getByRole("button", { name: "Save tag" }));
  await waitFor(async () =>
    expect((await api.getTags()).tags[0].name).toBe("Quiet work"),
  );
});

it("uses an alias to add a favourite tag to both slots of a chosen date", async () => {
  const api = preview();
  await api.saveEntry(newDraft("2026-12-10", "morning", "Europe/Paris"));
  await api.saveEntry(newDraft("2026-12-10", "evening", "Europe/Paris"));
  const tag = { ...newTag("Work"), aliases: ["Office"], favourite: true };
  await api.changeTags({ action: "save", tag }, 0);
  render(<App api={api} initialView="book" />);
  const user = userEvent.setup();
  await user.click(await screen.findByText(/^Tags/, { selector: "summary" }));
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Tag applies to" }),
    "date",
  );
  await user.type(
    screen.getByRole("combobox", { name: "Find or create a tag" }),
    "Office",
  );
  await user.click(screen.getByRole("button", { name: "Add tag" }));
  expect(
    await screen.findByRole("button", { name: "Remove Work from this date" }),
  ).toBeInTheDocument();
  expect(await api.searchEntries({ tagId: tag.id })).toHaveLength(2);
  expect((await api.getTags()).annotations[0].target).toEqual({
    kind: "date",
    date: "2026-12-10",
  });
});
