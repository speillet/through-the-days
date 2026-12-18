import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import { newThoughtRecord } from '../../domain/cbt';
import { newDraft } from '../../domain/entry';
import type { CorrectionsResult } from '../../api/types';
import { act } from '@testing-library/react';

// Deliberate multilingual fixture preserves authored text and blank lines.
const ANSWER = 'I recieved teh parcel.\n\nUne pensée 日本語 🌿';
const CORRECTED = 'I received the parcel.\n\nUne pensée 日本語 🌿';

async function openAnswer({ step = 6, completed = false }: { step?: number; completed?: boolean } = {}) {
  const api = createTestApi();
  const source = await api.saveEntry({
    ...newDraft('2026-11-22', 'morning', 'Europe/Paris'),
    document: {
      type: 'doc',
      content: [
        { type: 'paragraph', content: [{ type: 'text', text: 'Source journal writing stays local.' }] },
      ],
    },
  });
  const record = newThoughtRecord('2026-11-22', source.id);
  record.step = step;
  record.status = completed ? 'completed' : 'inProgress';
  record.answers.forEach((answer, index) => {
    answer.text = `Another private answer at stage ${index}.`;
  });
  record.answers[step] = {
    text: ANSWER,
    intensity: [1, 6].includes(step) ? 4 : null,
    nextStep: step === 6 ? 'A separate possible action stays local.' : '',
  };
  record.retainedPrompts = [
    {
      id: crypto.randomUUID(),
      step,
      text: 'A retained prompt stays separate.',
      sourceQuote: 'Original source quote stays local.',
      model: 'synthetic-reflection',
      promptVersion: 'synthetic-v1',
      savedAt: 0,
    },
  ];
  const saved = await api.saveCbtSession(record);
  await api.saveAiKey('synthetic-answer-correction-key');
  render(<App api={api} initialView="cbt" />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole('button', { name: completed ? 'Open thought record' : 'Resume thought record' }),
  );
  const field = await screen.findByRole('textbox', { name: 'Your answer' });
  await waitFor(() => expect(field).toHaveValue(ANSWER));
  return { api, saved, source, field, user };
}

it.each([0, 1, 2, 3, 4, 5, 6])(
  'previews only stage %i and saves an accepted batch without changing other worksheet fields',
  async (step) => {
    const { api, saved, source, field, user } = await openAnswer({ step });
    const request = vi.spyOn(api, 'requestCorrections');
    await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
    const dialog = screen.getByRole('dialog', { name: 'Send this worksheet answer to Claude Opus 5.5?' });
    expect(within(dialog).getByLabelText('Text that will be sent').textContent).toBe(ANSWER);
    expect(dialog).not.toHaveTextContent(saved.answers[(step + 1) % 7].text);
    expect(dialog).not.toHaveTextContent(saved.retainedPrompts[0].text);
    expect(dialog).not.toHaveTextContent('Source journal writing stays local.');
    if (step === 6) expect(dialog).not.toHaveTextContent(saved.answers[6].nextStep);
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(request).not.toHaveBeenCalled();
    await user.click(screen.getByRole('button', { name: 'Check spelling and grammar' }));
    await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
    const review = await screen.findByRole('region', { name: 'Suggested corrections' });
    expect(request).toHaveBeenCalledWith({
      surface: 'cbtAnswer',
      model: 'claude-opus-5-5',
      segments: [ANSWER],
    });
    expect(field).toHaveValue(ANSWER);
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[step].text).toBe(CORRECTED));
    const after = await api.cbtSession(saved.id);
    expect(after.answers.filter((_, index) => index !== step)).toEqual(
      saved.answers.filter((_, index) => index !== step),
    );
    expect(after.answers[step]).toEqual({ ...saved.answers[step], text: CORRECTED });
    expect(after).toMatchObject({
      status: saved.status,
      completedAt: saved.completedAt,
      retainedPrompts: saved.retainedPrompts,
    });
    expect(await api.listEntries()).toEqual([source]);
  },
);

it('cannot undo back into discarded local text after loading an external record with the same visible answer', async () => {
  const { api, saved, field, user } = await openAnswer();
  const save = api.saveCbtSession.bind(api);
  let raced = false;
  vi.spyOn(api, 'saveCbtSession').mockImplementation(async (record) => {
    if (!raced) {
      raced = true;
      const external = {
        ...saved,
        answers: saved.answers.map((answer, index) => ({
          ...answer,
          text: index === 6 ? CORRECTED : index === 0 ? 'External answer stays authoritative.' : answer.text,
        })),
      };
      await save(external);
    }
    return save(record);
  });
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  await user.click(within(review).getByRole('button', { name: 'Accept all' }));
  await screen.findByRole('button', { name: 'Load saved text' });
  expect(field).toHaveValue(CORRECTED);
  expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Load saved text' }));
  await waitFor(() =>
    expect(screen.queryByRole('button', { name: 'Load saved text' })).not.toBeInTheDocument(),
  );
  expect(screen.getByRole('button', { name: 'Undo answer edit' })).toBeDisabled();
  const loaded = screen.getByRole('textbox', { name: 'Your answer' });
  await user.click(loaded);
  await user.keyboard('{Meta>}z{/Meta}');
  expect(loaded).toHaveValue(CORRECTED);
  expect((await api.cbtSession(saved.id)).answers[0].text).toBe('External answer stays authoritative.');
});

it('keeps completed status, original completion time and provenance through batch undo and redo', async () => {
  const { api, saved, field, user } = await openAnswer({ completed: true });
  const finish = vi.spyOn(api, 'finishCorrections');
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  await user.click(within(review).getByRole('button', { name: 'Accept all' }));
  await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[6].text).toBe(CORRECTED));
  await user.click(field);
  await user.keyboard('{Meta>}z{/Meta}');
  expect(field).toHaveValue(ANSWER);
  expect(within(review).getByRole('button', { name: 'Accept all' })).toBeVisible();
  await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[6].text).toBe(ANSWER));
  await user.keyboard('{Meta>}{Shift>}z{/Shift}{/Meta}');
  expect(field).toHaveValue(CORRECTED);
  await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[6].text).toBe(CORRECTED));
  expect(await api.cbtSession(saved.id)).toMatchObject({
    status: 'completed',
    completedAt: saved.completedAt,
    retainedPrompts: saved.retainedPrompts,
  });
  await user.click(within(review).getByRole('button', { name: 'Close review' }));
  expect(finish).toHaveBeenCalledWith('preview-request-1', 2);
});

it('cancels correction work on a stage change and ignores its late answer in the new stage', async () => {
  const { api, saved, field, user } = await openAnswer();
  let answer!: (result: CorrectionsResult) => void;
  vi.spyOn(api, 'requestCorrections').mockReturnValue(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  const cancel = vi.spyOn(api, 'cancelAiRequest');
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  await screen.findByRole('button', { name: 'Cancel request' });
  await user.type(field, ' Kept in this stage.');
  await user.click(screen.getByRole('button', { name: /^Previous$/ }));
  await screen.findByRole('heading', { name: 'What balanced thought feels believable to you?' });
  const next = screen.getByRole('textbox', { name: 'Your answer' });
  expect(next).toHaveValue(saved.answers[5].text);
  expect(cancel).toHaveBeenCalledOnce();
  expect(screen.getByRole('button', { name: 'Undo answer edit' })).toBeDisabled();
  await act(async () =>
    answer({
      requestId: 'synthetic-old-stage',
      corrections: [{ segment: 0, start: 2, end: 10, original: 'recieved', replacement: 'received' }],
    }),
  );
  expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
  expect(next).toHaveValue(saved.answers[5].text);
  expect((await api.cbtSession(saved.id)).answers[6].text).toBe(ANSWER + ' Kept in this stage.');
});

it('cancels old work when a stage change fails to save and keeps the unsaved answer available for retry', async () => {
  const { api, field, user } = await openAnswer();
  let answer!: (result: CorrectionsResult) => void;
  vi.spyOn(api, 'requestCorrections').mockReturnValue(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  const cancel = vi.spyOn(api, 'cancelAiRequest');
  const save = vi
    .spyOn(api, 'saveCbtSession')
    .mockRejectedValue({ code: 'storage', message: 'Synthetic answer save failure.' });
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  await user.type(field, ' Unsaved text.');
  await user.click(screen.getByRole('button', { name: /^Previous$/ }));
  await screen.findByText(/Synthetic answer save failure/);
  expect(field).toHaveValue(ANSWER + ' Unsaved text.');
  expect(screen.getByText('Step 7 of 7 · every answer is optional')).toBeInTheDocument();
  expect(cancel).toHaveBeenCalledOnce();
  await act(async () =>
    answer({
      requestId: 'synthetic-failed-move',
      corrections: [{ segment: 0, start: 2, end: 10, original: 'recieved', replacement: 'received' }],
    }),
  );
  expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
  expect(field).toHaveValue(ANSWER + ' Unsaved text.');
  save.mockRestore();
  await user.click(screen.getByRole('button', { name: 'Retry saving' }));
  await screen.findByText('Saved', { exact: true });
});

it('retains accepted local text until the person explicitly keeps it over a conflicting external revision', async () => {
  const { api, saved, field, user } = await openAnswer();
  const save = api.saveCbtSession.bind(api);
  let raced = false;
  vi.spyOn(api, 'saveCbtSession').mockImplementation(async (record) => {
    if (!raced) {
      raced = true;
      await save({
        ...saved,
        answers: saved.answers.map((answer, index) =>
          index === 6 ? { ...answer, text: 'External text stays saved until my choice.' } : answer,
        ),
      });
    }
    return save(record);
  });
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  await user.click(within(review).getByRole('button', { name: 'Accept all' }));
  await screen.findByRole('button', { name: 'Keep my text' });
  expect(field).toHaveValue(CORRECTED);
  expect((await api.cbtSession(saved.id)).answers[6].text).toBe('External text stays saved until my choice.');
  expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Keep my text' }));
  await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[6].text).toBe(CORRECTED));
  expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  expect(within(screen.getByRole('dialog')).getByLabelText('Text that will be sent').textContent).toBe(
    CORRECTED,
  );
});

it('keeps the active answer caret and refuses an outdated result after further typing', async () => {
  const { api, field, user } = await openAnswer();
  let answer!: (result: CorrectionsResult) => void;
  vi.spyOn(api, 'requestCorrections').mockReturnValue(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  await user.type(field, ' More.');
  await act(async () =>
    answer({
      requestId: 'synthetic-edited-answer',
      corrections: [{ segment: 0, start: 2, end: 10, original: 'recieved', replacement: 'received' }],
    }),
  );
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  expect(field).toHaveFocus();
  expect(
    within(review).getByText('Out of date: this passage changed since the request.'),
  ).toBeInTheDocument();
  expect(within(review).queryByRole('button', { name: 'Accept all' })).not.toBeInTheDocument();
  await user.keyboard(' Still writing.');
  expect(field).toHaveValue(ANSWER + ' More. Still writing.');
});

it('leaves a refused answer unchanged and keeps manual saving available', async () => {
  const { api, saved, field, user } = await openAnswer();
  vi.spyOn(api, 'requestCorrections').mockRejectedValue({
    code: 'aiRefused',
    message: 'The provider declined the synthetic correction.',
  });
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  await screen.findByText('The provider declined the synthetic correction.');
  expect(field).toHaveValue(ANSWER);
  await user.type(field, ' Kept.');
  await user.click(screen.getByRole('button', { name: 'Save now' }));
  await waitFor(async () => expect((await api.cbtSession(saved.id)).answers[6].text).toBe(ANSWER + ' Kept.'));
});

it('keeps the worksheet and a single local support disclosure available without a correction model', async () => {
  const api = createTestApi();
  render(<App api={api} initialView="cbt" />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'New thought record' }));
  const field = await screen.findByRole('textbox', { name: 'Your answer' });
  expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
  expect(screen.getAllByText('Human support · France')).toHaveLength(1);
  const support = screen.getByText('Human support · France');
  expect(support.closest('details')).not.toHaveAttribute('open');
  await user.click(support);
  expect(support.closest('details')).toHaveAttribute('open');
  await user.type(field, 'Manual answer without a model.');
  await user.click(screen.getByRole('button', { name: 'Save now' }));
  await waitFor(async () =>
    expect((await api.cbtSessions())[0].answers[0].text).toBe('Manual answer without a model.'),
  );
});
