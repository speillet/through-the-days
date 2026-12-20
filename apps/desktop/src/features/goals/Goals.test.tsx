import {
  act,
  render,
  screen,
  within,
  waitFor,
  fireEvent,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { App } from "../../App";
import { createMemoryApi, createMemoryStorage } from "../../api/memory";
import { newGoal } from "../../domain/goals";
const preview = () =>
  createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date("2026-12-11T12:00:00Z"),
  });
it("requires explicit lapse confirmation, supports undo and keeps the other goal intact", async () => {
  const api = preview(),
    user = userEvent.setup();
  const d = { ...newGoal("2026-12-01T10:00", "UTC"), title: "Synthetic goal" };
  await api.changeGoal({ action: "save", definition: d, revision: 0 });
  await api.changeGoal({
    action: "save",
    definition: { ...d, id: crypto.randomUUID(), title: "Other goal" },
    revision: 0,
  });
  render(<App api={api} initialView="goals" />);
  const card = await screen.findByRole("article", { name: d.title });
  await user.click(
    within(card).getByRole("button", { name: "Record a lapse" }),
  );
  const dialog = screen.getByRole("dialog", { name: "Record a lapse" });
  expect(
    within(dialog).getByRole("button", { name: "Confirm lapse" }),
  ).toBeDisabled();
  // The test clock is deliberately independent of the system clock; choose a synthetic past time.
  const field = within(dialog).getByLabelText("Date and time (UTC)");
  fireEvent.change(field, { target: { value: "2026-12-08T10:00" } });
  await user.click(
    within(dialog).getByRole("checkbox", {
      name: "I confirm this lapse for this goal.",
    }),
  );
  await user.click(
    within(dialog).getByRole("button", { name: "Confirm lapse" }),
  );
  await waitFor(() =>
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
  );
  await user.click(within(card).getByText("Overall journey & history"));
  expect(within(card).getByText(/Previous period: 7/)).toBeInTheDocument();
  await user.click(within(card).getByRole("button", { name: "Undo event" }));
  await waitFor(() =>
    expect(
      within(card).queryByText(/Previous period:/),
    ).not.toBeInTheDocument(),
  );
  expect(
    (await api.getGoals()).find((g) => g.definition.title === "Other goal")
      ?.events,
  ).toEqual([]);
  expect(
    (await api.getGoals()).find((g) => g.definition.title === d.title)?.audit,
  ).toHaveLength(3);
});
it("creates a local goal and hides its progress while keeping visibility editable", async () => {
  const api = preview(),
    user = userEvent.setup(),
    change = vi.spyOn(api, "changeGoal");
  render(<App api={api} initialView="goals" />);
  await user.click(await screen.findByRole("button", { name: "New goal" }));
  const form = screen.getByRole("dialog", { name: "New goal" });
  await user.type(
    within(form).getByRole("textbox", { name: "Goal title" }),
    "Synthetic private goal",
  );
  await user.click(within(form).getByRole("checkbox", { name: "Goals page" }));
  expect(change).not.toHaveBeenCalled();
  await user.click(within(form).getByRole("button", { name: "Save goal" }));
  await waitFor(() =>
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
  );
  expect(
    screen.queryByRole("article", { name: "Synthetic private goal" }),
  ).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("checkbox", { name: "Manage hidden goals" }),
  );
  const card = screen.getByRole("article", { name: "Synthetic private goal" });
  expect(
    within(card).getByText(/Hidden on the Goals page/),
  ).toBeInTheDocument();
  expect(
    within(card).queryByRole("button", { name: "Record a lapse" }),
  ).not.toBeInTheDocument();
});
it("blocks leaving an edited creation form and does not create an event on background flush", async () => {
  const api = preview(),
    user = userEvent.setup(),
    change = vi.spyOn(api, "changeGoal");
  render(<App api={api} initialView="goals" />);
  await user.click(await screen.findByRole("button", { name: "New goal" }));
  const dialog = screen.getByRole("dialog", { name: "New goal" });
  await user.type(
    within(dialog).getByRole("textbox", { name: "Goal title" }),
    "Unconfirmed draft",
  );
  const { flushAll, hasPending } = await import("../../state/flush");
  expect(hasPending()).toBe(true);
  await act(async () => {
    await flushAll(100, "background");
  });
  expect(change).not.toHaveBeenCalled();
  await act(async () => {
    await flushAll(100, "explicit");
  });
  expect(
    within(dialog).getByText(
      "Save this goal or cancel the form before leaving.",
    ),
  ).toBeInTheDocument();
  await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
  await waitFor(() => expect(hasPending()).toBe(false));
  expect(await api.getGoals()).toEqual([]);
});
it("cannot revive a hidden summary from a late report", async () => {
  const api = preview(),
    definition = {
      ...newGoal("2026-12-01T10:00", "UTC"),
      title: "Late private goal",
    };
  definition.visibility.today = true;
  await api.changeGoal({ action: "save", definition, revision: 0 });
  const old = await api.goalReports("today");
  let deliver!: (value: typeof old) => void;
  const report = vi
    .spyOn(api, "goalReports")
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          deliver = resolve;
        }),
    )
    .mockResolvedValue([]);
  const { ApiProvider } = await import("../../api/client");
  const { GoalSummary } = await import("./GoalSummary");
  const { PreferencesProvider } = await import("../../state/preferences");
  render(
    <ApiProvider api={api}>
      <PreferencesProvider>
        <GoalSummary surface="today" />
      </PreferencesProvider>
    </ApiProvider>,
  );
  await waitFor(() => expect(report).toHaveBeenCalledTimes(1));
  await act(async () => {
    window.dispatchEvent(new Event("goals-changed"));
  });
  await waitFor(() => expect(report).toHaveBeenCalledTimes(2));
  await act(async () => {
    deliver(old);
  });
  expect(screen.queryByText(/Late private goal/)).not.toBeInTheDocument();
});

it("applies Gentle view across pinned goals and restores history and reminders without changing goal data", async () => {
  const api = preview(),
    user = userEvent.setup();
  const definition = {
    ...newGoal("2026-12-01T10:00", "UTC"),
    title: "Synthetic quiet goal",
    reason: "A synthetic personal reason.",
    reminderLocalTime: "2026-12-10T10:00",
  };
  definition.visibility.today = true;
  definition.visibility.calendar = true;
  definition.visibility.book = true;
  await api.changeGoal({ action: "save", definition, revision: 0 });
  const { newDraft } = await import("../../domain/entry");
  await api.saveEntry({
    ...newDraft("2026-12-11", "morning", "UTC"),
    title: "Synthetic source",
  });
  const before = await api.getGoals();
  const mutate = vi.spyOn(api, "changeGoal");
  render(<App api={api} initialView="today" />);
  expect(
    await screen.findByRole("complementary", { name: "Pinned goals" }),
  ).toHaveTextContent(definition.title);
  await user.click(screen.getByRole("button", { name: "Settings" }));
  await user.click(await screen.findByRole("switch", { name: "Gentle view" }));
  for (const name of ["Today", "Calendar", "Book View"]) {
    await user.click(screen.getByRole("button", { name }));
    await screen.findByRole("heading", {
      level: 1,
      name: name === "Today" ? /Today/ : name,
    });
    expect(
      screen.queryByRole("complementary", { name: "Pinned goals" }),
    ).not.toBeInTheDocument();
  }
  await user.click(screen.getByRole("button", { name: "Goals & Counters" }));
  const card = await screen.findByRole("article", { name: definition.title });
  expect(within(card).getByText(definition.reason)).toBeInTheDocument();
  expect(within(card).queryByText("Current period")).not.toBeInTheDocument();
  expect(
    within(card).queryByText("Overall journey & history"),
  ).not.toBeInTheDocument();
  expect(
    within(card).queryByRole("button", { name: "Record a lapse" }),
  ).not.toBeInTheDocument();
  expect(
    within(card).queryByRole("button", { name: "Dismiss reminder" }),
  ).not.toBeInTheDocument();
  expect(
    within(card).getByRole("button", { name: "Edit goal" }),
  ).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Settings" }));
  await user.click(await screen.findByRole("switch", { name: "Gentle view" }));
  await user.click(screen.getByRole("button", { name: "Goals & Counters" }));
  expect(await screen.findByText("Current period")).toBeInTheDocument();
  expect(
    await screen.findByRole("button", { name: "Dismiss reminder" }),
  ).toBeInTheDocument();
  expect(mutate).not.toHaveBeenCalled();
  expect(await api.getGoals()).toEqual(before);
});
