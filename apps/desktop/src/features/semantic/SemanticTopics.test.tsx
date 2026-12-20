import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
import { newKeyword } from "../../domain/keywords";
import type { SemanticModelReply } from "@through-the-days/contracts";
const TEXT = "🌱 I replayed the fictional meeting much less today.";
const answer: SemanticModelReply = {
  mode: "topics",
  matches: [
    { passageId: "passage-1", relation: "qualified", confidence: "supported" },
  ],
};
async function setup(respond = vi.fn(async () => answer), gentle = false) {
  const storage = createMemoryStorage();
  const api = createMemoryApi({
    storage,
    now: () => new Date("2026-12-11T12:00:00Z"),
    semanticTopics: { respond },
  });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-11", "morning", "Europe/Paris"),
    document: {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text: TEXT }] }],
    },
  });
  const keyword = (await api.saveKeyword(newKeyword("rumination"), 0))
    .keywords[0];
  if (gentle)
    await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  const user = userEvent.setup();
  render(<App api={api} initialView="keywords" />);
  await screen.findByRole("option", { name: "rumination" });
  await user.selectOptions(
    await screen.findByRole("combobox", { name: "Saved keyword" }),
    keyword.id,
  );
  await user.click(
    await screen.findByRole("button", { name: "Semantic topics (AI)" }),
  );
  return { api, user, respond, storage, entry, keyword };
}
async function chooseAndPreview(user: ReturnType<typeof userEvent.setup>) {
  const choices = await screen.findByRole("group", {
    name: "Choose journal fields to preview",
  });
  await user.click(await within(choices).findByRole("checkbox"));
  await user.click(
    screen.getByRole("button", { name: "Preview exact AI input" }),
  );
  return screen.findByRole("dialog", { name: "Preview semantic topic input" });
}
it("sends only after exact preview, saves without copied text, reviews separately and reconstructs source passages", async () => {
  const { api, user, respond, keyword } = await setup();
  const dialog = await chooseAndPreview(user);
  expect(respond).not.toHaveBeenCalled();
  expect(dialog).toHaveTextContent(TEXT);
  expect(dialog).toHaveTextContent("OpenAI");
  await user.click(
    within(dialog).getByRole("button", { name: "Send to OpenAI" }),
  );
  const unsaved = await screen.findByRole("region", {
    name: "Unsaved semantic result",
  });
  expect(unsaved).toHaveTextContent("Qualified or reduced reference");
  expect(await api.getSemanticRuns(keyword.id)).toHaveLength(0);
  await user.click(
    within(unsaved).getByRole("button", {
      name: "Save results for later review",
    }),
  );
  const saved = await screen.findByRole("region", {
    name: "Saved semantic run",
  });
  const reviewSpy = vi.spyOn(api, "reviewSemanticMatch");
  await user.selectOptions(
    within(saved).getByRole("combobox", { name: "Review association" }),
    "accepted",
  );
  await waitFor(() => expect(reviewSpy).toHaveBeenCalledOnce());
  await waitFor(() =>
    expect(saved).toHaveTextContent("1 accepted associations"),
  );
  const runs = await api.getSemanticRuns(keyword.id);
  expect(runs[0].counts?.acceptedAssociations).toBe(1);
  expect(JSON.stringify(runs[0].run)).not.toContain(TEXT);
  expect(await api.getGoals()).toHaveLength(0);
  await user.click(
    within(saved).getByRole("button", { name: "Read original source" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent(TEXT);
});
it("hides optional semantic metrics in Gentle view, then invalidates stale source quotations immediately", async () => {
  const { api, user, entry } = await setup(undefined, true);
  const dialog = await chooseAndPreview(user);
  await user.click(
    within(dialog).getByRole("button", { name: "Send to OpenAI" }),
  );
  await user.click(
    await screen.findByRole("button", {
      name: "Save results for later review",
    }),
  );
  const saved = await screen.findByRole("region", {
    name: "Saved semantic run",
  });
  expect(saved).toHaveTextContent(TEXT);
  expect(saved).not.toHaveTextContent("proposed passages ·");
  await api.saveEntry({ ...entry, includeInInsights: false });
  window.dispatchEvent(new Event("journal-changed"));
  await waitFor(() =>
    expect(
      screen.queryByText(TEXT, { selector: "blockquote" }),
    ).not.toBeInTheDocument(),
  );
  expect(
    await screen.findByText(/Sources or topic changed/),
  ).toBeInTheDocument();
});
it("discards a late reply after cancel without retaining a run or restoring the result", async () => {
  let resolve!: (reply: SemanticModelReply) => void;
  const respond = vi.fn(
    () =>
      new Promise<SemanticModelReply>((r) => {
        resolve = r;
      }),
  );
  const { api, user, keyword } = await setup(respond);
  const prepare = vi.spyOn(api, "prepareSemanticTopics");
  const dialog = await chooseAndPreview(user);
  await user.click(
    within(dialog).getByRole("button", { name: "Send to OpenAI" }),
  );
  await waitFor(() => expect(respond).toHaveBeenCalledOnce());
  const preview = await prepare.mock.results[0].value;
  await expect(api.sendSemanticTopics(preview.id)).rejects.toMatchObject({
    code: "aiNotReady",
  });
  await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
  resolve(answer);
  await waitFor(() =>
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
  );
  expect(
    screen.queryByRole("region", { name: "Unsaved semantic result" }),
  ).not.toBeInTheDocument();
  expect(await api.getSemanticRuns(keyword.id)).toHaveLength(0);
});
it("requires a fresh exact preview and consent after a failed send", async () => {
  const respond = vi
    .fn(async () => answer)
    .mockRejectedValueOnce({
      code: "aiTimedOut",
      message: "The synthetic request timed out.",
    });
  const { api, user } = await setup(respond);
  const prepare = vi.spyOn(api, "prepareSemanticTopics");
  const dialog = await chooseAndPreview(user);
  const first = await prepare.mock.results[0].value;
  await user.click(
    within(dialog).getByRole("button", { name: "Send to OpenAI" }),
  );
  await waitFor(() =>
    expect(
      screen.queryByRole("dialog", { name: "Preview semantic topic input" }),
    ).not.toBeInTheDocument(),
  );
  expect(
    screen.getByText("The synthetic request timed out."),
  ).toBeInTheDocument();
  await expect(api.sendSemanticTopics(first.id)).rejects.toMatchObject({
    code: "aiNotReady",
  });
  expect(respond).toHaveBeenCalledOnce();
  await user.click(
    screen.getByRole("button", { name: "Preview exact AI input" }),
  );
  const next = await screen.findByRole("dialog", {
    name: "Preview semantic topic input",
  });
  expect(next).toHaveTextContent(TEXT);
  expect(respond).toHaveBeenCalledOnce();
  await user.click(
    within(next).getByRole("button", { name: "Send to OpenAI" }),
  );
  expect(
    await screen.findByRole("region", { name: "Unsaved semantic result" }),
  ).toHaveTextContent("Qualified or reduced reference");
  expect(respond).toHaveBeenCalledTimes(2);
});
it("keeps production preview sending gated without its own evaluated provider", async () => {
  const api = createMemoryApi({ storage: createMemoryStorage() });
  expect((await api.semanticTopicStatus()).enabled).toBe(false);
  await expect(
    api.prepareSemanticTopics("anything", {
      keywordId: "synthetic",
      keywordRevision: 1,
      from: "2026-12-11",
      to: "2026-12-11",
      fields: [],
    }),
  ).rejects.toMatchObject({ code: "aiNotReady" });
});
it("drops a stale exact preview when the authority detects a source edit before dispatch", async () => {
  const { api, user, entry, respond } = await setup();
  const dialog = await chooseAndPreview(user);
  await api.saveEntry({ ...entry, title: "A later synthetic revision" });
  await user.click(
    within(dialog).getByRole("button", { name: "Send to OpenAI" }),
  );
  await waitFor(() =>
    expect(
      screen.queryByRole("dialog", { name: "Preview semantic topic input" }),
    ).not.toBeInTheDocument(),
  );
  expect(respond).not.toHaveBeenCalled();
  expect(
    screen.queryByRole("region", { name: "Unsaved semantic result" }),
  ).not.toBeInTheDocument();
});
