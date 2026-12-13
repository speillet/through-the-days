import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
// Multilingual fixture: preserve original-language journal input.
const TEXT = "🌱 Synthetic journée paisible in a fictional garden.";
async function setup(gentle = false) {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-12T12:00:00Z"),
  });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-12", "morning", "Europe/Paris"),
    document: {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text: TEXT }] }],
    },
  });
  const user = userEvent.setup();
  if (gentle) await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  render(<App api={api} initialView="lookingBack" />);
  await screen.findByRole("heading", { name: /^Looking Back$/ });
  return { api, user, entry };
}
it("finds original passages, explicitly pins a titled memory and returns from its source with the same search", async () => {
  const { api, user, entry } = await setup();
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "journee",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  const results = await screen.findByRole("region", {
    name: "Matching passages",
  });
  expect(results).toHaveTextContent(TEXT);
  expect(await api.getMemoryCards(false)).toHaveLength(0);
  await user.click(
    within(results).getByRole("button", { name: "Pin this moment" }),
  );
  const dialog = await screen.findByRole("dialog", { name: "Pin a moment" });
  await user.clear(
    within(dialog).getByRole("textbox", { name: "Memory title" }),
  );
  await user.type(
    within(dialog).getByRole("textbox", { name: "Memory title" }),
    "A moment I chose",
  );
  await user.click(within(dialog).getByRole("button", { name: "Pin memory" }));
  const pins = await screen.findByRole("region", { name: "Pinned memories" });
  expect(
    await within(pins).findByRole("heading", { name: "A moment I chose" }),
  ).toBeInTheDocument();
  expect((await api.getMemoryCards(false))[0].excerpt?.quote).toBe(TEXT);
  expect((await api.listEntries())[0].revision).toBe(entry.revision);
  await user.click(
    within(pins).getByRole("button", { name: "Read original source" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent(TEXT);
  await user.click(
    screen.getByRole("button", { name: "Return to Looking Back" }),
  );
  expect(
    await screen.findByRole("searchbox", { name: "Words to find" }),
  ).toHaveValue("journee");
});

it("reports a failed card read without claiming an empty library and offers a retry", async () => {
  const api = createMemoryApi({ storage: createMemoryStorage() });
  vi.spyOn(api, "getMemoryCards").mockRejectedValueOnce({
    code: "storage",
    message: "Synthetic memory read failed.",
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="lookingBack" />);
  expect(
    await screen.findByText("Synthetic memory read failed."),
  ).toBeInTheDocument();
  expect(
    screen.queryByText(/^No memories pinned here/),
  ).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Retry pinned memories" }),
  );
  expect(
    await screen.findByText(/^No memories pinned here/),
  ).toBeInTheDocument();
});

it("keeps a failed pin title available and retries the same intentional creation without duplicating cards", async () => {
  const { api, user } = await setup();
  const pin = vi.spyOn(api, "pinMemory").mockRejectedValueOnce({ code: "storage", message: "Synthetic disk unavailable." });
  await user.type(screen.getByRole("searchbox", { name: "Words to find" }), "journee");
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  await user.click(within(await screen.findByRole("region", { name: "Matching passages" })).getByRole("button", { name: "Pin this moment" }));
  const dialog = await screen.findByRole("dialog", { name: "Pin a moment" });
  await user.clear(within(dialog).getByRole("textbox", { name: "Memory title" }));
  await user.type(within(dialog).getByRole("textbox", { name: "Memory title" }), "My retained draft");
  await user.click(within(dialog).getByRole("button", { name: "Pin memory" }));
  expect(await within(dialog).findByText("Synthetic disk unavailable.")).toBeInTheDocument();
  expect(within(dialog).getByRole("textbox", { name: "Memory title" })).toHaveValue("My retained draft");
  expect(await api.getMemoryCards(true)).toHaveLength(0);
  await user.click(within(dialog).getByRole("button", { name: "Pin memory" }));
  expect(await screen.findByRole("heading", { name: "My retained draft" })).toBeInTheDocument();
  expect(await api.getMemoryCards(true)).toHaveLength(1);
  expect(pin.mock.calls[0]).toEqual(pin.mock.calls[1]);
});

it("keeps chosen memories available in Gentle mode and lets the user rename, hide and show a card", async () => {
  const { user } = await setup(true);
  await user.type(screen.getByRole("searchbox", { name: "Words to find" }), "journee");
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  const results = await screen.findByRole("region", { name: "Matching passages" });
  expect(results).toHaveTextContent(TEXT);
  expect(screen.queryByLabelText("Search coverage")).not.toBeInTheDocument();
  await user.click(within(results).getByRole("button", { name: "Pin this moment" }));
  await user.click(within(await screen.findByRole("dialog", { name: "Pin a moment" })).getByRole("button", { name: "Pin memory" }));
  const pins = await screen.findByRole("region", { name: "Pinned memories" });
  await user.click(await within(pins).findByRole("button", { name: "Edit title" }));
  const editor = await screen.findByRole("dialog", { name: "Edit memory title" });
  await user.clear(within(editor).getByRole("textbox", { name: "Memory title" }));
  await user.type(within(editor).getByRole("textbox", { name: "Memory title" }), "My chosen title");
  await user.click(within(editor).getByRole("button", { name: "Save title" }));
  expect(await within(pins).findByRole("heading", { name: "My chosen title" })).toBeInTheDocument();
  await user.click(within(pins).getByRole("button", { name: "Hide card" }));
  await waitFor(() => expect(within(pins).queryByRole("heading", { name: "My chosen title" })).not.toBeInTheDocument());
  await user.click(within(pins).getByRole("checkbox", { name: "Show hidden cards" }));
  expect(await within(pins).findByText("This card is hidden.")).toBeInTheDocument();
  expect(within(pins).queryByText(TEXT)).not.toBeInTheDocument();
  await user.click(within(pins).getByRole("button", { name: "Show card" }));
  expect(await within(pins).findByText(TEXT)).toBeInTheDocument();
});

it("drops excluded source quotes immediately and ignores an older card refresh before removing only the card", async () => {
  const { api, user, entry } = await setup();
  await user.type(screen.getByRole("searchbox", { name: "Words to find" }), "journee");
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  const results = await screen.findByRole("region", { name: "Matching passages" });
  await user.click(within(results).getByRole("button", { name: "Pin this moment" }));
  await user.click(within(await screen.findByRole("dialog", { name: "Pin a moment" })).getByRole("button", { name: "Pin memory" }));
  const pins = await screen.findByRole("region", { name: "Pinned memories" });
  await within(pins).findByText(TEXT);
  const previous = await api.getMemoryCards(false);
  let release!: (value: typeof previous) => void;
  const delayed = new Promise<typeof previous>((resolve) => { release = resolve; });
  vi.spyOn(api, "getMemoryCards").mockImplementationOnce(() => delayed);
  act(() => { window.dispatchEvent(new Event("focus")); });
  await api.saveEntry({ ...entry, includeInInsights: false });
  act(() => { window.dispatchEvent(new Event("journal-changed")); });
  expect(await within(pins).findByText(/Source changed or unavailable/)).toBeInTheDocument();
  await act(async () => { release(previous); await delayed; });
  expect(within(pins).queryByText(TEXT)).not.toBeInTheDocument();
  expect(screen.queryByRole("region", { name: "Matching passages" })).not.toBeInTheDocument();
  await user.click(within(pins).getByRole("button", { name: "Remove card" }));
  await user.click(within(await screen.findByRole("dialog", { name: "Remove this memory card?" })).getByRole("button", { name: "Remove memory" }));
  await waitFor(async () => expect(await api.getMemoryCards(true)).toHaveLength(0));
  expect(await api.listEntries()).toHaveLength(1);
});
