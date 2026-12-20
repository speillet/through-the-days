import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import {
  createMemoryApi,
  createMemoryStorage,
  MEMORY_STORAGE_KEY,
} from "../../api/memory";
import { newDraft } from "../../domain/entry";
import { newKeyword } from "../../domain/keywords";

async function setup(gentle = false) {
  const respond = vi.fn(async () => ({
    mode: "topics" as const,
    matches: [
      {
        passageId: "passage-1",
        relation: "qualified" as const,
        confidence: "supported" as const,
      },
      {
        passageId: "passage-2",
        relation: "uncertain" as const,
        confidence: "tentative" as const,
      },
    ],
  }));
  const storage = createMemoryStorage(),
    api = createMemoryApi({
      storage,
      now: () => new Date("2026-12-12T12:00:00Z"),
      semanticTopics: { respond },
    });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-11", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [
            {
              type: "text",
              text: "Synthetic quiet pause. Unreviewed uncertain wording.",
            },
          ],
        },
      ],
    },
  });
  const keyword = (await api.saveKeyword(newKeyword("rest"), 0)).keywords[0];
  const preview = await api.prepareSemanticTopics("gpt-5.4-mini-2026-03-17", {
    keywordId: keyword.id,
    keywordRevision: keyword.revision,
    from: entry.date,
    to: entry.date,
    fields: [{ entryId: entry.id, revision: entry.revision, field: "writing" }],
  });
  await api.sendSemanticTopics(preview.id);
  const saved = await api.saveSemanticTopics(preview.id, crypto.randomUUID());
  await api.reviewSemanticMatch(
    saved.run.id,
    saved.run.revision,
    "passage-1",
    "accepted",
  );
  if (gentle)
    await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  return { api, storage, respond, entry, keyword, user: userEvent.setup() };
}
it("finds previously accepted topic passages locally and returns from Book with the chosen scope", async () => {
  const { api, storage, respond, keyword, user } = await setup();
  const before = storage.getItem(MEMORY_STORAGE_KEY);
  await act(async () => {
    render(<App api={api} initialView="lookingBack" />);
  });
  await user.click(
    screen.getByText("Find by reviewed topic", { selector: "summary" }),
  );
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Saved reviewed topic" }),
    keyword.id,
  );
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  const result = await screen.findByRole("region", {
    name: "Reviewed topic passages",
  });
  expect(result).toHaveTextContent("Synthetic quiet pause.");
  expect(result).not.toHaveTextContent("Unreviewed uncertain wording.");
  expect(result).toHaveTextContent("selected saved analyses");
  await user.click(
    within(result).getByRole("button", { name: "Read original source" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent("Synthetic quiet pause.");
  await user.click(
    screen.getByRole("button", { name: "Return to Looking Back" }),
  );
  expect(
    await screen.findByRole("combobox", { name: "Saved reviewed topic" }),
  ).toHaveValue(keyword.id);
  expect(screen.getByLabelText("Topic from")).toHaveValue("2026-11-13");
  expect(respond).toHaveBeenCalledTimes(1);
  expect(storage.getItem(MEMORY_STORAGE_KEY)).toBe(before);
});

it("keeps sources and methods in Gentle view, then withdraws a rejected association", async () => {
  const { api, keyword, user } = await setup(true);
  await act(async () => {
    render(<App api={api} initialView="lookingBack" />);
  });
  await user.click(
    screen.getByText("Find by reviewed topic", { selector: "summary" }),
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Saved reviewed topic" }),
    keyword.id,
  );
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  const result = await screen.findByRole("region", {
    name: "Reviewed topic passages",
  });
  expect(result).toHaveTextContent("Synthetic quiet pause.");
  expect(
    screen.queryByLabelText("Reviewed topic coverage"),
  ).not.toBeInTheDocument();
  await user.click(
    within(result).getByText("Accepted associations and methods", {
      selector: "summary",
    }),
  );
  expect(result).toHaveTextContent("semantic-topics-1");
  expect(
    within(result).getByRole("button", { name: "Read original source" }),
  ).toBeEnabled();
  const run = (await api.getSemanticRuns(keyword.id))[0];
  await api.reviewSemanticMatch(
    run.run.id,
    run.run.revision,
    "passage-1",
    "rejected",
  );
  await act(async () => {
    window.dispatchEvent(new Event("semantic-topics-changed"));
  });
  expect(
    screen.queryByRole("region", { name: "Reviewed topic passages" }),
  ).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  expect(
    await screen.findByText(/No current reviewed passage is available/),
  ).toBeInTheDocument();
  expect(
    screen.queryByText("Synthetic quiet pause.", { selector: "blockquote" }),
  ).not.toBeInTheDocument();
});

it("ignores a late result after source exclusion and rechecks the full saved analysis", async () => {
  const { api, entry, keyword, user } = await setup();
  const query = {
    keywordId: keyword.id,
    from: "2026-11-13",
    to: "2026-12-12",
    slot: null,
  };
  const old = await api.recallTopic(query);
  let finish!: (value: typeof old) => void;
  const read = vi.spyOn(api, "recallTopic").mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  await act(async () => {
    render(<App api={api} initialView="lookingBack" />);
  });
  await user.click(
    screen.getByText("Find by reviewed topic", { selector: "summary" }),
  );
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Saved reviewed topic" }),
    keyword.id,
  );
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  await waitFor(() => expect(read).toHaveBeenCalledTimes(1));
  const updated = await api.saveEntry({ ...entry, includeInInsights: false });
  await act(async () => {
    window.dispatchEvent(new Event("journal-changed"));
    finish(old);
  });
  expect(
    screen.queryByRole("region", { name: "Reviewed topic passages" }),
  ).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  expect(
    await screen.findByText(/Some saved analyses have changed/),
  ).toBeInTheDocument();
  expect(
    screen.queryByText("Synthetic quiet pause.", { selector: "blockquote" }),
  ).not.toBeInTheDocument();
  expect(await api.listEntries()).toEqual([updated]);
});

it("retries an unavailable topic list while preserving literal journal search", async () => {
  const { api, user, keyword } = await setup();
  vi.spyOn(api, "topicRecallOptions").mockRejectedValueOnce({
    code: "storage",
    message: "Synthetic unavailable list.",
  });
  await act(async () => {
    render(<App api={api} initialView="lookingBack" />);
  });
  await user.click(
    screen.getByText("Find by reviewed topic", { selector: "summary" }),
  );
  expect(
    screen.getByRole("searchbox", { name: "Words to find" }),
  ).toBeEnabled();
  await user.click(
    await screen.findByRole("button", { name: "Retry saved topics" }),
  );
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Saved reviewed topic" }),
    keyword.id,
  );
  await user.click(
    screen.getByRole("button", { name: "Find reviewed passages" }),
  );
  expect(
    await screen.findByRole("region", { name: "Reviewed topic passages" }),
  ).toHaveTextContent("Synthetic quiet pause.");
});
