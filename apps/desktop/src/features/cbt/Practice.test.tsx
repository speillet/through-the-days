import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import { createMemoryStorage } from '../../api/memory';
import { newDraft } from '../../domain/entry';
import type { CbtAnalysisResult } from '../../api/practice-types';

it('keeps separate dated attempts and authored review notes across an offline reopen', async () => {
  const storage = createMemoryStorage(),
    api = createTestApi({ storage }),
    user = userEvent.setup();
  const first = await api.createCbtPractice({
    operationId: crypto.randomUUID(),
    target: 'A fictional draft situation.',
    date: '2026-11-24',
    exercise: 'smallAction',
  });
  await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  const plan = first.attempt.plan!;
  plan.outcome = 'notYet';
  plan.prediction = 'Opening this draft might be difficult.';
  await api.saveCbtActionPlan(plan);
  const view = render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'Open practice path' }));
  fireEvent.change(await screen.findByRole('textbox', { name: 'My review notes' }), {
    target: { value: 'My own fictional observation.' },
  });
  await user.click(screen.getByRole('button', { name: 'Save now' }));
  const notes = screen.getByRole('textbox', { name: 'My review notes' });
  await user.click(notes);
  fireEvent.focus(window);
  await waitFor(() => expect(notes).toHaveFocus());
  fireEvent.change(screen.getByLabelText('Attempt date'), {
    target: { value: '2026-11-27' },
  });
  await user.click(screen.getByRole('button', { name: 'Start another attempt' }));
  await screen.findByRole('heading', {
    name: 'A small action, then a chance to learn',
  });
  expect((await api.cbtActionPlan(plan.id)).outcome).toBe('notYet');
  expect(await api.cbtPracticeAttempts(first.practice.id)).toHaveLength(2);
  view.unmount();
  const reopened = createTestApi({ storage });
  render(<App api={reopened} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'Open practice path' }));
  await waitFor(() =>
    expect(screen.getByRole('textbox', { name: 'My review notes' })).toHaveValue(
      'My own fictional observation.',
    ),
  );
  expect(await reopened.listEntries()).toEqual([]);
});

it('analyses only selected fields after fresh consent and creates a path only after edited approval', async () => {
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
  draft.reflection.difficulty = 'An unselected fictional difficulty.';
  const entry = await api.saveEntry(draft);
  vi.spyOn(api, 'cbtAnalysisStatus').mockResolvedValue({
    enabled: true,
    ready: true,
    model: 'synthetic-model',
    promptVersion: 'journal-cbt-1',
    schemaVersion: 'journal-cbt-schema-1',
  });
  const prepare = vi
    .spyOn(api, 'prepareCbtJournalAnalysis')
    .mockImplementation(async (model, selections) => ({
      id: 'synthetic-analysis',
      model,
      manifest: await api.cbtSourceManifest(selections),
    }));
  const result: CbtAnalysisResult = {
    id: 'synthetic-analysis',
    model: 'synthetic-model',
    promptVersion: 'journal-cbt-1',
    schemaVersion: 'journal-cbt-schema-1',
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
  // The public native boundary is simulated here; real approved-content retention is tested in SQLite.
  const accept = vi.spyOn(api, 'acceptCbtJournalAnalysis').mockImplementation(async (request) =>
    api.createCbtPractice({
      operationId: request.operationId,
      target: request.target,
      date: request.date,
      exercise: request.exercise,
    }),
  );
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Analyse journal for CBT or ACT' }));
  await user.click(
    await screen.findByRole('checkbox', {
      name: '2026-11-22 · Morning · Writing',
    }),
  );
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await screen.findByRole('heading', { name: 'Review before sending' });
  expect(send).not.toHaveBeenCalled();
  expect(await api.cbtPractices()).toEqual([]);
  expect(prepare.mock.calls[0][1]).toEqual([
    { entryId: entry.id, revision: entry.revision, field: 'writing' },
  ]);
  expect(screen.queryByText('An unselected fictional difficulty.')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Cancel send preview' }));
  expect(send).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await screen.findByRole('heading', { name: 'Possible connection 1' });
  expect(await api.cbtPractices()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Choose this hypothesis' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'My reflection target' }), {
    target: { value: 'My own corrected fictional target.' },
  });
  fireEvent.focus(window);
  await waitFor(() =>
    expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(
      'My own corrected fictional target.',
    ),
  );
  await waitFor(() =>
    expect(screen.getByRole('button', { name: 'Save practice path' })).toBeVisible(),
  );
  expect(send).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: 'Save practice path' }));
  await screen.findByRole('heading', {
    name: 'A small action, then a chance to learn',
  });
  expect(accept.mock.calls[0][0]).toMatchObject({
    id: 'synthetic-analysis',
    candidate: 0,
    target: 'My own corrected fictional target.',
    exercise: 'smallAction',
  });
  expect(await api.cbtPractices()).toHaveLength(1);
  expect(await api.entriesOn(entry.date)).toEqual([entry]);
});

it('drops a cancelled late analysis and keeps all source writing unchanged', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  const draft = newDraft('2026-11-22', 'evening', 'Europe/Paris');
  draft.document = {
    type: 'doc',
    content: [
      {
        type: 'paragraph',
        content: [
          {
            type: 'text',
            text: 'A fictional concern still open to several interpretations.',
          },
        ],
      },
    ],
  };
  const entry = await api.saveEntry(draft);
  vi.spyOn(api, 'cbtAnalysisStatus').mockResolvedValue({
    enabled: true,
    ready: true,
    model: 'synthetic-model',
    promptVersion: 'journal-cbt-1',
    schemaVersion: 'journal-cbt-schema-1',
  });
  vi.spyOn(api, 'prepareCbtJournalAnalysis').mockImplementation(async (model, selections) => ({
    id: 'pending',
    model,
    manifest: await api.cbtSourceManifest(selections),
  }));
  let resolve!: (result: CbtAnalysisResult) => void;
  vi.spyOn(api, 'sendCbtJournalAnalysis').mockImplementation(
    () =>
      new Promise((answer) => {
        resolve = answer;
      }),
  );
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Analyse journal for CBT or ACT' }));
  await user.click(
    await screen.findByRole('checkbox', {
      name: '2026-11-22 · Evening · Writing',
    }),
  );
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await user.click(await screen.findByRole('button', { name: 'Cancel analysis' }));
  resolve({
    id: 'pending',
    model: 'synthetic-model',
    promptVersion: 'journal-cbt-1',
    schemaVersion: 'journal-cbt-schema-1',
    acuteSupport: false,
    stance: 'supported',
    hypotheses: [],
  });
  await waitFor(() =>
    expect(screen.getByRole('heading', { name: 'Start from your journal' })).toBeInTheDocument(),
  );
  expect(screen.queryByText(/Your selected account gives reasons/)).not.toBeInTheDocument();
  expect(await api.cbtPractices()).toEqual([]);
  expect(await api.entriesOn(entry.date)).toEqual([entry]);
});

it('keeps unsaved practice notes visible when saving and navigation fail', async () => {
  const api = createTestApi(),
    user = userEvent.setup();
  const created = await api.createCbtPractice({
    operationId: crypto.randomUUID(),
    target: 'A fictional practice target.',
    date: '2026-11-22',
    exercise: 'thoughtRecord',
  });
  const save = api.saveCbtPractice;
  vi.spyOn(api, 'saveCbtPractice').mockRejectedValue({
    code: 'storage',
    message: 'Synthetic path save failure.',
  });
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'Open practice path' }));
  fireEvent.change(await screen.findByRole('textbox', { name: 'My review notes' }), {
    target: { value: 'My fictional unsaved note.' },
  });
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  await screen.findByText(/Synthetic path save failure/);
  expect(screen.getByRole('textbox', { name: 'My review notes' })).toHaveValue(
    'My fictional unsaved note.',
  );
  vi.mocked(api.saveCbtPractice).mockImplementation(save);
  await user.click(screen.getByRole('button', { name: 'Retry saving' }));
  await waitFor(() => expect(screen.getByText('Saved', { exact: true })).toBeInTheDocument());
  expect((await api.cbtPractice(created.practice.id)).notes).toBe('My fictional unsaved note.');
});

it.each(['model', 'range'])(
  'invalidates an approved source preview after a %s change without sending',
  async (cause) => {
    const api = createTestApi(),
      user = userEvent.setup();
    const draft = newDraft('2026-11-22', 'morning', 'Europe/Paris');
    draft.reflection.difficulty = 'A fictional concern for selected reflection.';
    await api.saveEntry(draft);
    const status = {
      enabled: true,
      ready: true,
      model: 'synthetic-model',
      promptVersion: 'synthetic-prompt',
      schemaVersion: 'synthetic-schema',
    };
    const readStatus = vi.spyOn(api, 'cbtAnalysisStatus').mockResolvedValue(status);
    vi.spyOn(api, 'prepareCbtJournalAnalysis').mockImplementation(async (model, selections) => ({
      id: 'preview',
      model,
      manifest: await api.cbtSourceManifest(selections),
    }));
    const send = vi.spyOn(api, 'sendCbtJournalAnalysis');
    render(<App api={api} initialView="cbt" />);
    await user.click(await screen.findByRole('button', { name: 'Analyse journal for CBT or ACT' }));
    await user.click(
      await screen.findByRole('checkbox', { name: '2026-11-22 · Morning · Difficulty' }),
    );
    await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
    await screen.findByRole('heading', { name: 'Review before sending' });
    if (cause === 'model') {
      readStatus.mockResolvedValue({ ...status, model: 'another-synthetic-model' });
      fireEvent.focus(window);
    } else {
      await user.click(screen.getByRole('button', { name: 'Cancel send preview' }));
      fireEvent.change(screen.getByLabelText('Last source date'), {
        target: { value: '2026-11-21' },
      });
    }
    await waitFor(() =>
      expect(
        screen.queryByRole('button', { name: 'Send selected journal text' }),
      ).not.toBeInTheDocument(),
    );
    expect(send).not.toHaveBeenCalled();
    expect(await api.cbtPractices()).toEqual([]);
  },
);
