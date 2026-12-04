import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import { newDraft } from '../../domain/entry';
import { newActionPlan } from '../../domain/cbt';
import { flushAll, hasPending } from '../../state/flush';
import type { CbtAnalysisResult } from '../../api/practice-types';

async function analysisFixture() {
  const api = createTestApi(),
    user = userEvent.setup();
  const draft = newDraft('2026-11-22', 'morning', 'Europe/Paris');
  draft.document = {
    type: 'doc',
    content: [
      {
        type: 'paragraph',
        content: [{ type: 'text', text: 'I put the fictional draft aside.' }],
      },
    ],
  };
  const entry = await api.saveEntry(draft);
  vi.spyOn(api, 'cbtAnalysisStatus').mockResolvedValue({
    enabled: true,
    ready: true,
    model: 'synthetic-model',
    promptVersion: 'synthetic-prompt',
    schemaVersion: 'synthetic-schema',
  });
  vi.spyOn(api, 'prepareCbtJournalAnalysis').mockImplementation(async (model, selections) => ({
    id: 'synthetic-analysis',
    model,
    manifest: await api.cbtSourceManifest(selections),
  }));
  const result: CbtAnalysisResult = {
    id: 'synthetic-analysis',
    model: 'synthetic-model',
    promptVersion: 'synthetic-prompt',
    schemaVersion: 'synthetic-schema',
    acuteSupport: false,
    stance: 'explore',
    hypotheses: [
      {
        kind: 'avoidance',
        recurring: false,
        evidence: [{ source: 'source-1', quote: 'put the fictional draft aside' }],
        qualifying: [],
        cycle: {
          situation: null,
          thought: null,
          feeling: null,
          response: null,
          shortTerm: null,
          longerTerm: null,
        },
        exercises: ['smallAction'],
      },
    ],
  };
  const send = vi.spyOn(api, 'sendCbtJournalAnalysis').mockResolvedValue(result);
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Analyse journal for CBT or ACT' }));
  const checkbox = await screen.findByRole('checkbox', {
    name: '2026-11-22 · Morning · Writing',
  });
  await user.click(checkbox);
  return { api, user, entry, checkbox, send };
}

it('keeps unchanged selected analysis inputs on refresh and removes a changed revision', async () => {
  const { api, checkbox, entry } = await analysisFixture();
  fireEvent.focus(window);
  await waitFor(() =>
    expect(screen.getByRole('checkbox', { name: '2026-11-22 · Morning · Writing' })).toBeChecked(),
  );
  expect(checkbox.isConnected).toBe(true);
  await api.saveEntry({
    ...entry,
    document: {
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [{ type: 'text', text: 'A changed fictional draft.' }],
        },
      ],
    },
  });
  fireEvent.focus(window);
  await waitFor(() =>
    expect(
      screen.getByRole('checkbox', { name: '2026-11-22 · Morning · Writing' }),
    ).not.toBeChecked(),
  );
  expect(
    screen.getByText(/Some selected inputs changed or are no longer available/),
  ).toBeInTheDocument();
});

it('reads an analysis citation in place without losing the result or authored target', async () => {
  const { user, send } = await analysisFixture();
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await user.click(await screen.findByRole('button', { name: 'Choose this hypothesis' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'My reflection target' }), {
    target: { value: 'My own fictional target.' },
  });
  await user.click(screen.getByRole('button', { name: '2026-11-22 · Morning · Writing' }));
  const dialog = await screen.findByRole('dialog', {
    name: 'Selected journal input',
  });
  expect(within(dialog).getByText('I put the fictional draft aside.')).toBeInTheDocument();
  await user.click(within(dialog).getByRole('button', { name: 'Back to analysis' }));
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(
    'My own fictional target.',
  );
  expect(screen.getByRole('heading', { name: 'Possible connection 1' })).toBeInTheDocument();
  expect(send).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: 'Discard analysis' }));
});

it('keeps a new manual target visible on navigation and quit-flush without creating a path', async () => {
  // Multilingual fixture: preserve a French authored reflection target.
  const api = createTestApi(),
    user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'New practice path' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'New reflection target' }), {
    target: { value: 'Une réflexion fictive.' },
  });
  expect(hasPending()).toBe(true);
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByRole('textbox', { name: 'New reflection target' })).toHaveValue(
    'Une réflexion fictive.',
  );
  await user.click(screen.getByRole('button', { name: 'Thought records' }));
  expect(screen.getByRole('textbox', { name: 'New reflection target' })).toHaveValue(
    'Une réflexion fictive.',
  );
  await act(() => flushAll());
  expect(hasPending()).toBe(true);
  expect(await api.cbtPractices()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Cancel new path' }));
  expect(hasPending()).toBe(false);
});

it('keeps an edited analysis target visible until saving or explicit discard', async () => {
  // Multilingual fixture: independently authored French target text stays unchanged.
  const { user, api } = await analysisFixture();
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await user.click(await screen.findByRole('button', { name: 'Choose this hypothesis' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'My reflection target' }), {
    target: { value: 'Mon point de départ fictif.' },
  });
  expect(hasPending()).toBe(true);
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(
    'Mon point de départ fictif.',
  );
  await user.click(screen.getByRole('button', { name: 'Practice paths' }));
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(
    'Mon point de départ fictif.',
  );
  await act(() => flushAll());
  expect(hasPending()).toBe(true);
  expect(await api.cbtPractices()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Discard analysis' }));
  expect(hasPending()).toBe(false);
});

it('explains why saved AI material cannot be cleared while path edits remain unsaved', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  await api.createCbtPractice({
    operationId: crypto.randomUUID(),
    target: 'A fictional target.',
    date: '2026-11-22',
    exercise: 'thoughtRecord',
  });
  vi.spyOn(api, 'saveCbtPractice').mockRejectedValue({
    code: 'storage',
    message: 'Synthetic failed save.',
  });
  const clear = vi.spyOn(api, 'clearCbtPracticeAnalysis');
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'Open practice path' }));
  fireEvent.change(await screen.findByRole('textbox', { name: 'My review notes' }), {
    target: { value: 'My fictional pending note.' },
  });
  await user.click(screen.getByText('Saved AI material', { selector: 'summary' }));
  await user.click(screen.getByRole('button', { name: 'Clear saved AI material' }));
  await user.click(screen.getByRole('button', { name: 'Clear AI material' }));
  expect(
    await screen.findByText('Save your current edits before clearing AI material.'),
  ).toBeInTheDocument();
  expect(clear).not.toHaveBeenCalled();
});

it('does not consume an off-screen reminder and preserves it when Gentle view hides prompts', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  await api.saveCbtActionPlan({
    ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris'),
    step: 'A fictional small step.',
    reviewLocalTime: '2026-11-21T09:00',
    reminderEnabled: true,
  });
  const dismiss = vi.spyOn(api, 'dismissCbtReviewReminder');
  let notify!: IntersectionObserverCallback;
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      constructor(callback: IntersectionObserverCallback) {
        notify = callback;
      }
      observe() {}
      disconnect() {}
      unobserve() {}
    },
  );
  // Settle the fixture's immediate startup reads and React commits before checking the reminder.
  // Its visibility behavior must not depend on a busy runner finishing whole-App startup in 1 s.
  let first!: ReturnType<typeof render>;
  await act(async () => {
    first = render(<App api={api} />);
  });
  expect(screen.getByRole('heading', { name: 'Did you try that small step?' })).toBeInTheDocument();
  expect(dismiss).not.toHaveBeenCalled();
  first.unmount();
  expect((await api.cbtActionPlans())[0].reminderConsumedAt).toBeNull();
  await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  let gentle!: ReturnType<typeof render>;
  await act(async () => {
    gentle = render(<App api={api} />);
  });
  expect(screen.getByRole('heading', { name: /Morning journal/ })).toBeInTheDocument();
  expect(
    screen.queryByRole('heading', { name: 'Did you try that small step?' }),
  ).not.toBeInTheDocument();
  expect(dismiss).not.toHaveBeenCalled();
  gentle.unmount();
  await api.setPreferences({ ...(await api.getPreferences()), gentle: false });
  await act(async () => {
    render(<App api={api} />);
  });
  const reminder = screen.getByRole('complementary', {
    name: 'Optional small-action review',
  });
  act(() =>
    notify(
      [
        {
          isIntersecting: true,
          intersectionRatio: 1,
          target: reminder,
          boundingClientRect: reminder.getBoundingClientRect(),
          intersectionRect: reminder.getBoundingClientRect(),
          rootBounds: null,
          time: 0,
        },
      ],
      {} as IntersectionObserver,
    ),
  );
  await waitFor(() => expect(dismiss).toHaveBeenCalledTimes(1));
  await user.click(screen.getByRole('button', { name: 'Skip review' }));
  expect((await api.cbtActionPlans())[0].outcome).toBeNull();
});

it('offers manual next steps when repeated journal inputs are detected after returning', async () => {
  const { api, user, send } = await analysisFixture();
  vi.mocked(api.prepareCbtJournalAnalysis).mockRejectedValue({
    code: 'aiRepeated',
    message: 'No new information.',
  });
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  expect(
    await screen.findByText(/These inputs have already been explored here/),
  ).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeDisabled();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  expect(send).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Start a manual thought record' }));
  expect(await screen.findByRole('textbox', { name: 'Your answer' })).toBeInTheDocument();
});

it('offers pause or manual follow-up instead of an error for a repeated worksheet answer', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  vi.spyOn(api, 'openaiStatus').mockResolvedValue({
    provider: 'openai',
    keySaved: true,
    check: 'accepted',
    models: [{ id: 'synthetic-model', name: 'Synthetic model' }],
    selectedModel: 'synthetic-model',
    modelUnavailable: false,
    ready: true,
  });
  vi.spyOn(api, 'requestCbtSuggestions').mockRejectedValue({
    code: 'aiRepeated',
    message: 'No new information.',
  });
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New thought record' }));
  fireEvent.change(await screen.findByRole('textbox', { name: 'Your answer' }), {
    target: { value: 'A fictional situation already explored.' },
  });
  await user.click(screen.getByRole('button', { name: 'Preview AI reflection' }));
  await user.click(await screen.findByRole('button', { name: 'Send this answer' }));
  expect(await screen.findByText(/There is no new information in this answer/)).toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Preview AI reflection' })).toBeDisabled();
  await user.click(screen.getByRole('button', { name: 'Pause' }));
});

it('preserves an authored analysis target when its source becomes unavailable', async () => {
  const { api, entry, user } = await analysisFixture();
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await user.click(await screen.findByRole('button', { name: 'Choose this hypothesis' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'My reflection target' }), {
    target: { value: 'My independently authored fictional target.' },
  });
  await api.saveEntry({ ...entry, includeInInsights: false });
  fireEvent.focus(window);
  await screen.findByRole('region', { name: 'Edited reflection target' });
  expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(
    'My independently authored fictional target.',
  );
  expect(hasPending()).toBe(true);
  await user.click(screen.getByRole('button', { name: 'Save as a manual practice path' }));
  await screen.findByRole('heading', {
    name: 'A small action, then a chance to learn',
  });
  const [path] = await api.cbtPractices();
  expect(path).toMatchObject({
    target: 'My independently authored fictional target.',
    targetOrigin: 'person',
    analysis: null,
  });
});

it('keeps the entry preselected by Explore with CBT when focus returns', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  const entry = newDraft('2026-11-22', 'morning', 'Europe/Paris');
  entry.document = {
    type: 'doc',
    content: [
      { type: 'paragraph', content: [{ type: 'text', text: 'A fictional saved starting point.' }] },
    ],
  };
  await api.saveEntry(entry);
  render(<App api={api} />);
  await user.click(await screen.findByRole('button', { name: 'Explore with CBT or ACT' }));
  expect(
    await screen.findByRole('checkbox', { name: '2026-11-22 · Morning · Writing' }),
  ).toBeChecked();
  fireEvent.focus(window);
  await waitFor(() =>
    expect(screen.getByRole('checkbox', { name: '2026-11-22 · Morning · Writing' })).toBeChecked(),
  );
});

it.each(['smallAction', 'problemSolving'] as const)(
  'uses the preference zone for a %s plan started inside a practice path',
  async (exercise) => {
    const api = createTestApi(),
      user = userEvent.setup();
    await api.setPreferences({ ...(await api.getPreferences()), timeZone: 'Europe/Paris' });
    const created = await api.createCbtPractice({
      operationId: crypto.randomUUID(),
      target: 'A fictional target.',
      date: '2026-11-22',
      exercise,
    });
    render(<App api={api} initialView="cbt" />);
    await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
    await user.click(await screen.findByRole('button', { name: 'Open practice path' }));
    await user.click(await screen.findByRole('button', { name: 'Open saved attempt' }));
    await screen.findByRole('heading', { name: 'A small action, then a chance to learn' });
    expect(
      screen.getByText(
        'In Europe/Paris. A clock-change time that is ambiguous or does not exist needs a different choice.',
      ),
    ).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Optional review time'), {
      target: { value: '2026-12-03T09:00' },
    });
    fireEvent.change(screen.getByLabelText('When might you try it? Optional'), {
      target: { value: '2026-12-03T09:00' },
    });
    await user.click(screen.getByRole('button', { name: 'Save now' }));
    const plan = await api.cbtActionPlan(created.attempt.plan!.id);
    expect(plan.reviewTimeZone).toBe('Europe/Paris');
    expect(plan.plannedTimeZone).toBe('Europe/Paris');
    expect(plan.reviewAt).toBe(Date.parse('2026-12-03T08:00:00Z') / 1000);
    expect(plan.plannedAt).toBe(Date.parse('2026-12-03T08:00:00Z') / 1000);
  },
);

it('uses the current preference zone when first scheduling an older empty UTC plan', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  await api.setPreferences({ ...(await api.getPreferences()), timeZone: 'America/New_York' });
  const original = await api.saveCbtActionPlan(newActionPlan('2026-11-22', 'activation', 'UTC'));
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Small actions' }));
  await user.click(await screen.findByRole('button', { name: 'Review small action' }));
  expect(
    await screen.findByText(
      'In America/New_York. A clock-change time that is ambiguous or does not exist needs a different choice.',
    ),
  ).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Optional review time'), {
    target: { value: '2026-12-03T09:00' },
  });
  await user.click(screen.getByRole('button', { name: 'Save now' }));
  const saved = await api.cbtActionPlan(original.id);
  expect(saved.reviewTimeZone).toBe('America/New_York');
  expect(saved.reviewAt).toBe(Date.parse('2026-12-03T14:00:00Z') / 1000);
});
