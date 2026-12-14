import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newDraft } from "../../domain/entry";
it("previews the exact question and sources, retains only a chosen answer and opens its original journal", async () => {
  let sends = 0;
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-13T12:00:00Z"),
    journalQuestions: {
      respond: () => {
        sends++;
        return {
          mode: "answer",
          interpretations: [
            { kind: "recollection", passageIds: ["passage-1"] },
          ],
        };
      },
    },
  });
  const text = "Synthetic private garden report.";
  await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text }] }],
    },
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="questions" />);
  await screen.findByRole("heading", { name: "Ask My Journal" });
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "garden",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  expect(
    await screen.findByRole("region", { name: "Passages for your question" }),
  ).toHaveTextContent(text);
  await user.type(
    screen.getByRole("textbox", { name: "Your question" }),
    "What did I record?",
  );
  await user.click(
    screen.getByRole("button", { name: "Preview question and sources" }),
  );
  const preview = await screen.findByRole("dialog", {
    name: "Send this question to OpenAI?",
  });
  expect(preview).toHaveTextContent("What did I record?");
  expect(preview).toHaveTextContent(text);
  expect(sends).toBe(0);
  await user.click(within(preview).getByRole("button", { name: "Send once" }));
  await screen.findByRole("region", { name: "Temporary answer" });
  expect(sends).toBe(1);
  expect(await api.getQuestionAnswers()).toHaveLength(0);
  await user.click(
    screen.getByRole("button", { name: "Save selected answer" }),
  );
  const save = await screen.findByRole("dialog", { name: "Save this answer?" });
  await user.clear(within(save).getByRole("textbox", { name: "Answer title" }));
  await user.type(
    within(save).getByRole("textbox", { name: "Answer title" }),
    "A chosen answer title",
  );
  await user.click(within(save).getByRole("button", { name: "Save answer" }));
  const saved = await screen.findByRole("region", { name: "Saved answers" });
  expect(
    await within(saved).findByRole("heading", {
      name: "A chosen answer title",
    }),
  ).toBeInTheDocument();
  await user.click(
    within(saved).getByRole("button", { name: "Read original source" }),
  );
  expect(
    await screen.findByRole("article", { name: "Morning journal entry" }),
  ).toHaveTextContent(text);
  await user.click(
    screen.getByRole("button", { name: "Return to Ask My Journal" }),
  );
  expect(
    await screen.findByRole("textbox", { name: "Your question" }),
  ).toHaveValue("What did I record?");
});

it("keeps local evidence usable without a model and never sends an ordinary search", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-13T12:00:00Z"),
  });
  await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "Synthetic garden writing." }],
        },
      ],
    },
  });
  const send = vi.spyOn(api, "sendJournalQuestion");
  const user = userEvent.setup();
  render(<App api={api} initialView="questions" />);
  await screen.findByRole("heading", { name: "Ask My Journal" });
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "garden",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  expect(
    await screen.findByRole("region", { name: "Passages for your question" }),
  ).toHaveTextContent("Synthetic garden writing.");
  await user.type(
    screen.getByRole("textbox", { name: "Your question" }),
    "What did I record?",
  );
  expect(
    screen.getByRole("button", { name: "Preview question and sources" }),
  ).toBeDisabled();
  expect(send).not.toHaveBeenCalled();
});

it("removes deselected text from exact consent and lets a person reject an interpretation without changing the source", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-13T12:00:00Z"),
    journalQuestions: {
      respond: () => ({
        mode: "answer",
        interpretations: [{ kind: "recollection", passageIds: ["passage-1"] }],
      }),
    },
  });
  const first = await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "Synthetic morning garden." }],
        },
      ],
    },
  });
  await api.saveEntry({
    ...newDraft("2026-12-13", "evening", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [
            { type: "text", text: "Synthetic private evening garden." },
          ],
        },
      ],
    },
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="questions" />);
  await screen.findByRole("heading", { name: "Ask My Journal" });
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "garden",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  await user.click(
    await screen.findByRole("checkbox", { name: /Use source from.*Evening/ }),
  );
  await user.type(
    screen.getByRole("textbox", { name: "Your question" }),
    "What did I record?",
  );
  await user.click(
    screen.getByRole("button", { name: "Preview question and sources" }),
  );
  const preview = await screen.findByRole("dialog", {
    name: "Send this question to OpenAI?",
  });
  expect(preview).toHaveTextContent("Synthetic morning garden.");
  expect(preview).not.toHaveTextContent("Synthetic private evening garden.");
  await user.click(within(preview).getByRole("button", { name: "Cancel" }));
  expect(
    screen.queryByRole("region", { name: "Temporary answer" }),
  ).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Preview question and sources" }),
  );
  await user.click(
    within(
      await screen.findByRole("dialog", {
        name: "Send this question to OpenAI?",
      }),
    ).getByRole("button", { name: "Send once" }),
  );
  const result = await screen.findByRole("region", {
    name: "Temporary answer",
  });
  await user.click(
    within(result).getByRole("button", { name: "That's not how I see it" }),
  );
  expect(
    within(result).queryByRole("article", { name: "AI interpretation" }),
  ).not.toBeInTheDocument();
  expect(result).toHaveTextContent("It is not treated as your belief.");
  expect(
    (await api.listEntries()).find((e) => e.id === first.id)?.revision,
  ).toBe(first.revision);
});

it("does not display a delayed response after a selected source is excluded", async () => {
  let release!: (
    value: import("@through-the-days/contracts").QuestionModelReply,
  ) => void;
  const held = new Promise<
    import("@through-the-days/contracts").QuestionModelReply
  >((resolve) => {
    release = resolve;
  });
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-13T12:00:00Z"),
    journalQuestions: { respond: () => held },
  });
  const entry = await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "Synthetic private garden." }],
        },
      ],
    },
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="questions" />);
  await screen.findByRole("heading", { name: "Ask My Journal" });
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "garden",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  await user.type(
    screen.getByRole("textbox", { name: "Your question" }),
    "What did I record?",
  );
  await user.click(
    screen.getByRole("button", { name: "Preview question and sources" }),
  );
  await user.click(
    within(
      await screen.findByRole("dialog", {
        name: "Send this question to OpenAI?",
      }),
    ).getByRole("button", { name: "Send once" }),
  );
  await api.saveEntry({ ...entry, includeInInsights: false });
  act(() => {
    window.dispatchEvent(new Event("journal-changed"));
  });
  await act(async () => {
    release({
      mode: "answer",
      interpretations: [{ kind: "recollection", passageIds: ["passage-1"] }],
    });
    await held;
  });
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: "Temporary answer" }),
    ).not.toBeInTheDocument(),
  );
  expect(
    screen.queryByText("Synthetic private garden."),
  ).not.toBeInTheDocument();
  expect(await api.getQuestionAnswers()).toHaveLength(0);
});

it("prioritises existing human support without showing extended interpretations", async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-13T12:00:00Z"),
    journalQuestions: {
      respond: () => ({ mode: "urgentHumanSupport", interpretations: [] }),
    },
  });
  await api.saveEntry({
    ...newDraft("2026-12-13", "morning", "UTC"),
    document: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "Synthetic garden." }],
        },
      ],
    },
  });
  const user = userEvent.setup();
  render(<App api={api} initialView="questions" />);
  await screen.findByRole("heading", { name: "Ask My Journal" });
  await user.type(
    screen.getByRole("searchbox", { name: "Words to find" }),
    "garden",
  );
  await user.click(screen.getByRole("button", { name: "Find passages" }));
  await user.type(
    screen.getByRole("textbox", { name: "Your question" }),
    "Synthetic immediate danger fixture.",
  );
  await user.click(
    screen.getByRole("button", { name: "Preview question and sources" }),
  );
  await user.click(
    within(
      await screen.findByRole("dialog", {
        name: "Send this question to OpenAI?",
      }),
    ).getByRole("button", { name: "Send once" }),
  );
  expect(
    await screen.findByRole("alert", { name: "Human support" }),
  ).toHaveFocus();
  expect(
    screen.queryByRole("article", { name: "AI interpretation" }),
  ).not.toBeInTheDocument();
  expect(
    screen.queryByRole("button", { name: "Save selected answer" }),
  ).not.toBeInTheDocument();
  expect(await api.getQuestionAnswers()).toHaveLength(0);
});
