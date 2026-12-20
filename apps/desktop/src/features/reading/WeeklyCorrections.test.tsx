import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import type { CorrectionsResult } from '../../api/types';

const WEEK = '2026-11-22';
// Deliberate multilingual fixture preserves blank lines and authored scripts.
const NOTES = 'I recieved teh parcel.\n\nUne note 日本語 🌿';
const PARTIAL = 'I recieved the parcel.\n\nUne note 日本語 🌿';
const CORRECTED = 'I received the parcel.\n\nUne note 日本語 🌿';

async function openNotes() {
  const api = createTestApi();
  await api.saveWeeklyNotes(WEEK, NOTES, 0);
  await api.generateWeeklySummary(WEEK);
  await api.saveAiKey('synthetic-weekly-corrections-key');
  render(<App api={api} initialView="weekly" />);
  const field = await screen.findByRole('textbox', { name: 'Your notes' });
  await waitFor(() => expect(field).toHaveValue(NOTES));
  return { api, field, user: userEvent.setup() };
}

it('previews only weekly notes, sends nothing on cancel, and saves accepted text through the notes revision', async () => {
  const { api, field, user } = await openNotes();
  const request = vi.spyOn(api, 'requestCorrections');
  const before = await api.weeklyReview(WEEK);
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  const dialog = screen.getByRole('dialog', { name: 'Send these weekly notes to Claude Opus 5.5?' });
  expect(dialog).toHaveTextContent('Only these weekly notes');
  expect(within(dialog).getByLabelText('Text that will be sent').textContent).toBe(NOTES);
  expect(dialog).not.toHaveTextContent(before.summary!);
  await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  expect(request).not.toHaveBeenCalled();
  expect(field).toHaveValue(NOTES);

  await user.click(screen.getByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  expect(request).toHaveBeenCalledWith({
    surface: 'weeklyNotes',
    model: 'claude-opus-5-5',
    segments: [NOTES],
  });
  expect(field).toHaveValue(NOTES);
  await user.click(within(review).getByRole('button', { name: 'Accept “teh” to “the”' }));
  await user.click(within(review).getByRole('button', { name: 'Reject “recieved” to “received”' }));
  await waitFor(async () =>
    expect(await api.weeklyReview(WEEK)).toMatchObject({
      notes: PARTIAL,
      revision: before.revision + 1,
      summary: before.summary,
    }),
  );
  expect(await api.listEntries()).toEqual([]);
});

it('undoes an accepted batch in one step and redoes it with review state and acceptance metadata intact', async () => {
  const { api, field, user } = await openNotes();
  const finish = vi.spyOn(api, 'finishCorrections');
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  const review = await screen.findByRole('region', { name: 'Suggested corrections' });
  await user.click(within(review).getByRole('button', { name: 'Accept all' }));
  await waitFor(async () => expect((await api.weeklyReview(WEEK)).notes).toBe(CORRECTED));
  await user.click(field);
  await user.keyboard('{Meta>}z{/Meta}');
  expect(field).toHaveValue(NOTES);
  expect(within(review).queryByText('Accepted')).not.toBeInTheDocument();
  expect(within(review).getByRole('button', { name: 'Accept all' })).toBeEnabled();
  await waitFor(async () => expect((await api.weeklyReview(WEEK)).notes).toBe(NOTES));
  await user.keyboard('{Meta>}{Shift>}z{/Shift}{/Meta}');
  expect(field).toHaveValue(CORRECTED);
  expect(within(review).getAllByText('Accepted')).toHaveLength(2);
  await waitFor(async () => expect((await api.weeklyReview(WEEK)).notes).toBe(CORRECTED));
  await user.click(within(review).getByRole('button', { name: 'Close review' }));
  expect(finish).toHaveBeenCalledWith('preview-request-1', 2);
});

it.each(['Load saved text', 'Keep my text'] as const)(
  'closes correction work on a notes conflict and honours %s before a fresh preview',
  async (choice) => {
    const { api, field, user } = await openNotes();
    const save = api.saveWeeklyNotes.bind(api);
    let raced = false;
    vi.spyOn(api, 'saveWeeklyNotes').mockImplementation(async (...args) => {
      if (!raced) {
        raced = true;
        await save(WEEK, 'Synthetic notes changed elsewhere.', args[2]);
      }
      return save(...args);
    });
    await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
    await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
    const review = await screen.findByRole('region', { name: 'Suggested corrections' });
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    await screen.findByText('These notes were changed elsewhere, so your text has not been saved.');
    expect(field).toHaveValue(CORRECTED);
    expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
    expect((await api.weeklyReview(WEEK)).notes).toBe('Synthetic notes changed elsewhere.');
    await user.click(screen.getByRole('button', { name: choice }));
    const expected = choice === 'Load saved text' ? 'Synthetic notes changed elsewhere.' : CORRECTED;
    await waitFor(() => expect(field).toHaveValue(expected));
    await waitFor(async () => expect((await api.weeklyReview(WEEK)).notes).toBe(expected));
    if (choice === 'Load saved text') {
      expect(screen.getByRole('button', { name: 'Undo notes edit' })).toBeDisabled();
      await user.click(field);
      await user.keyboard('{Meta>}z{/Meta}');
      expect(field).toHaveValue(expected);
    }
    await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
    expect(within(screen.getByRole('dialog')).getByLabelText('Text that will be sent').textContent).toBe(
      expected,
    );
    await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Cancel' }));
  },
);

it('cancels the old week request, ignores a late reply and starts the next week with separate undo history', async () => {
  const { api, field, user } = await openNotes();
  let answer!: (result: CorrectionsResult) => void;
  const result = new Promise<CorrectionsResult>((resolve) => {
    answer = resolve;
  });
  vi.spyOn(api, 'requestCorrections').mockReturnValue(result);
  const cancel = vi.spyOn(api, 'cancelAiRequest');
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  await screen.findByRole('button', { name: 'Cancel request' });
  await user.type(field, ' More.');
  await user.click(screen.getByRole('button', { name: 'Next week' }));
  await screen.findByRole('heading', { name: 'Monday 23 November 2026 to Sunday 29 November 2026' });
  const next = screen.getByRole('textbox', { name: 'Your notes' });
  expect(next).toHaveValue('');
  expect(screen.getByRole('button', { name: 'Undo notes edit' })).toBeDisabled();
  expect(cancel).toHaveBeenCalledOnce();
  await act(async () =>
    answer({
      requestId: 'synthetic-old-week',
      corrections: [{ segment: 0, start: 2, end: 10, original: 'recieved', replacement: 'received' }],
    }),
  );
  expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
  expect(next).toHaveValue('');
  expect((await api.weeklyReview(WEEK)).notes).toBe(NOTES + ' More.');
});

it('keeps the active notes caret and marks changed notes out of date when a result arrives', async () => {
  const { api, field, user } = await openNotes();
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
      requestId: 'synthetic-edited-notes',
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
  expect(field).toHaveValue(NOTES + ' More. Still writing.');
});

it('leaves refused notes unchanged and keeps normal writing and saving available', async () => {
  const { api, field, user } = await openNotes();
  vi.spyOn(api, 'requestCorrections').mockRejectedValue({
    code: 'aiRefused',
    message: 'The AI provider declined this request.',
  });
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Send' }));
  expect(await screen.findByRole('alert')).toHaveTextContent('The AI provider declined this request.');
  expect(field).toHaveValue(NOTES);
  await user.type(field, ' Kept.');
  await waitFor(async () => expect((await api.weeklyReview(WEEK)).notes).toBe(NOTES + ' Kept.'));
});

it('offers local support on request without a provider and never classifies distress or sends the notes', async () => {
  const api = createTestApi();
  const notes = 'Synthetic acute-distress fixture, kept as authored writing.';
  await api.saveWeeklyNotes(WEEK, notes, 0);
  const request = vi.spyOn(api, 'requestCorrections');
  render(<App api={api} initialView="weekly" />);
  const field = await screen.findByRole('textbox', { name: 'Your notes' });
  await waitFor(() => expect(field).toHaveValue(notes));
  expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
  const summary = screen.getByText('Human support · France');
  expect(summary.closest('details')).not.toHaveAttribute('open');
  await userEvent.setup().click(summary);
  expect(summary.closest('details')).toHaveAttribute('open');
  expect(screen.getByRole('link', { name: /support information/ })).toBeVisible();
  expect(request).not.toHaveBeenCalled();
  expect(field).toHaveValue(notes);
});
