import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, it, vi } from 'vitest';
import { App } from '../../App';
import type { JournalApi } from '../../api/client';
import { createMemoryApi, createMemoryStorage, ERROR_MESSAGES } from '../../api/memory';
import { documentText, newDraft, newId } from '../../domain/entry';
import { discardAllSavers } from '../../state/autosave';
import { journalEditor, SAVE_TIMEOUT_MS, setPreferences, typeInEditor } from '../today/testing';

afterEach(() => {
  discardAllSavers();
});

it('suspends hidden score filters in Gentle view and restores them without changing the journal', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const saved = [];
  for (const [slot, mood, text] of [
    ['morning', 2, 'Synthetic quiet morning.'],
    ['evening', 8, 'Synthetic bright evening.'],
  ] as const) {
    saved.push(
      await api.saveEntry({
        ...newDraft('2026-11-22', slot, 'Europe/Paris'),
        mood,
        energy: 5,
        document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] },
      }),
    );
  }
  render(<App api={api} initialView="journal" />);
  const user = userEvent.setup();
  await user.click(await screen.findByText('More filters', { selector: 'summary' }));
  await user.selectOptions(screen.getByLabelText('Measure'), 'mood');
  fireEvent.change(screen.getByLabelText('Minimum score'), { target: { value: '8' } });
  await waitFor(() => expect(screen.queryByText('Synthetic quiet morning.')).not.toBeInTheDocument());
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  await user.click(await screen.findByRole('switch', { name: 'Gentle view' }));
  await user.click(screen.getByRole('button', { name: 'My Journal' }));
  expect(await screen.findByText('Synthetic quiet morning.')).toBeInTheDocument();
  expect(screen.getByText('Synthetic bright evening.')).toBeInTheDocument();
  expect(screen.queryByLabelText('Measure')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Minimum score')).not.toBeInTheDocument();
  expect(screen.queryByText(/2 saved entries/)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  await user.click(await screen.findByRole('switch', { name: 'Gentle view' }));
  await user.click(screen.getByRole('button', { name: 'My Journal' }));
  await user.click(await screen.findByText('More filters', { selector: 'summary' }));
  expect(screen.getByLabelText('Measure')).toHaveValue('mood');
  expect(screen.getByLabelText('Minimum score')).toHaveValue(8);
  await waitFor(() => expect(screen.queryByText('Synthetic quiet morning.')).not.toBeInTheDocument());
  expect(await api.listEntries()).toEqual(saved);
});

const EXERCISES = 'No CBT or ACT records dated in this week are included in insights.';

it('says scores are hidden in Settings, not by Gentle view, and keeps qualitative CBT source information', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  await setPreferences(api, { showScores: false, gentle: false });
  render(<App api={api} initialView="trends" />);
  const user = userEvent.setup();
  const coverage =
    'Scores are hidden in Settings, under Writing. Recorded dates stay visible; optional measures and counts are not shown.';
  expect(await screen.findByText(coverage)).toBeInTheDocument();
  expect(screen.queryByText(/Gentle view/)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Weekly Review' }));
  expect(await screen.findByText(coverage)).toBeInTheDocument();
  expect(screen.getByText(EXERCISES)).toBeInTheDocument();
  expect(screen.queryByText(/approved small/)).not.toBeInTheDocument();
  expect(screen.queryByText(/Gentle view/)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'The Path So Far' }));
  expect(
    await screen.findByText(
      'Scores are hidden in Settings, under Writing. Numeric tracking is not shown; your writing, wins and milestones stay accessible.',
    ),
  ).toBeInTheDocument();
  expect(screen.queryByText(/Gentle view/)).not.toBeInTheDocument();
});

it('names Gentle view when it hides the measures, and keeps qualitative CBT source information', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  await setPreferences(api, { gentle: true });
  render(<App api={api} initialView="weekly" />);
  const user = userEvent.setup();
  expect(
    await screen.findByText(
      'Gentle view keeps recorded dates visible and hides optional measures and counts.',
    ),
  ).toBeInTheDocument();
  expect(screen.getByText(EXERCISES)).toBeInTheDocument();
  expect(screen.queryByText(/approved small/)).not.toBeInTheDocument();
  expect(screen.queryByText(/Scores are hidden/)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'The Path So Far' }));
  expect(
    await screen.findByText(
      'Gentle view hides numeric tracking while keeping your writing, wins and milestones accessible.',
    ),
  ).toBeInTheDocument();
  expect(screen.queryByText(/Scores are hidden/)).not.toBeInTheDocument();
});

it('keeps a win excluded from insights out of weekly and timeline layers while retaining its original', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const draft = newDraft('2026-11-22', 'morning', 'Europe/Paris');
  draft.wins = [
    { id: newId(), text: 'Synthetic visible win.', origin: 'manual', includeInInsights: true },
    { id: newId(), text: 'Synthetic excluded win.', origin: 'manual', includeInInsights: false },
  ];
  await api.saveEntry(draft);
  render(<App api={api} initialView="weekly" />);
  const user = userEvent.setup();
  expect(await screen.findByText(/1 approved small win/)).toBeInTheDocument();
  expect(screen.queryByText('Synthetic excluded win.')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'The Path So Far' }));
  expect(await screen.findAllByText('Synthetic visible win.')).not.toHaveLength(0);
  expect(screen.queryByText('Synthetic excluded win.')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Calendar' }));
  expect(await screen.findByText('Synthetic excluded win.')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Read Morning in Book View' }));
  expect(await screen.findByText('Synthetic excluded win.')).toBeInTheDocument();
});

it('filters timeline sources by included wins without treating an excluded win as insight evidence', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  for (const [slot, includeInInsights, text] of [
    ['morning', false, 'Synthetic source with an excluded win.'],
    ['evening', true, 'Synthetic source with an included win.'],
  ] as const) {
    await api.saveEntry({
      ...newDraft('2026-11-22', slot, 'Europe/Paris'),
      mood: slot === 'morning' ? 8 : 2,
      document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] },
      wins: [{ id: newId(), text: 'Synthetic win.', origin: 'manual', includeInInsights }],
    });
  }
  render(<App api={api} initialView="path" />);
  const user = userEvent.setup();
  await user.click(await screen.findByText('More filters', { selector: 'summary' }));
  await user.selectOptions(screen.getByLabelText('Small wins'), 'true');
  expect(await screen.findByText('Synthetic source with an included win.')).toBeInTheDocument();
  await waitFor(() => expect(screen.queryByText('Opening recorded moments…')).not.toBeInTheDocument());
  expect(screen.queryByText('Synthetic source with an excluded win.')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Read Evening in Book View' }));
  expect(await screen.findByRole('article', { name: 'Evening journal entry' })).toHaveTextContent(
    'Synthetic source with an included win.',
  );
  expect(screen.getByRole('button', { name: 'Previous entry' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Next entry' })).toBeDisabled();
  await user.click(screen.getByRole('button', { name: 'Return to The Path So Far' }));
  await user.click(await screen.findByText('More filters', { selector: 'summary' }));
  await user.selectOptions(screen.getByLabelText('Small wins'), 'false');
  expect(await screen.findByText('Synthetic source with an excluded win.')).toBeInTheDocument();
  expect(screen.queryByText('Synthetic source with an included win.')).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Read Morning in Book View' }));
  expect(await screen.findByRole('article', { name: 'Morning journal entry' })).toHaveTextContent(
    'Synthetic source with an excluded win.',
  );
  expect(screen.getByRole('button', { name: 'Next entry' })).toBeDisabled();
  await user.click(screen.getByRole('button', { name: 'Return to The Path So Far' }));
  await user.click(await screen.findByText('More filters', { selector: 'summary' }));
  await user.selectOptions(screen.getByLabelText('Small wins'), 'true');
  await user.click(screen.getByRole('button', { name: 'Trends' }));
  expect(await screen.findByText('Mean 2/10, n=1')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'My Journal' }));
  expect(await screen.findByText('Synthetic source with an excluded win.')).toBeInTheDocument();
});

const WAITING_WRITING = 'Synthetic saved words. Synthetic words written on a full disk.';
/** Today autosaves after its usual pause here; a busy machine gets as long as for a save. */
const APP_WAIT = { timeout: SAVE_TIMEOUT_MS };

/**
 * Writing added to today's saved Morning entry fails to save, as on a full disk, then Today
 * itself fails while it is shown, and the person opens Calendar, whose preview still shows the
 * saved version. (Chosen while the entry is shown, another view waits for it instead.) Saves
 * keep failing until `free()`.
 */
async function writingWaitingInCalendar() {
  // React also reports the view failure on the console; these tests read the screen.
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const journal = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const saved = await journal.saveEntry({
    ...newDraft('2026-11-22', 'morning', 'Europe/Paris'),
    document: {
      type: 'doc',
      content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Synthetic saved words.' }] }],
    },
  });
  const disk = { full: false, refusals: 0 };
  const timeline = { failing: false };
  const api: JournalApi = {
    ...journal,
    saveEntry(entry) {
      if (!disk.full) return journal.saveEntry(entry);
      disk.refusals += 1;
      return Promise.reject({ code: 'storage', message: ERROR_MESSAGES.storage });
    },
    readingReport(request) {
      if (timeline.failing) throw new Error('Synthetic view failure');
      return journal.readingReport(request);
    },
  };
  render(<App api={api} />);
  const user = userEvent.setup();
  expect(await screen.findByRole('textbox', { name: /^Morning journal, / }, APP_WAIT)).toHaveTextContent(
    'Synthetic saved words.',
  );
  disk.full = true;
  await typeInEditor(user, ' Synthetic words written on a full disk.');
  expect(await screen.findByText("Couldn't save", {}, APP_WAIT)).toBeInTheDocument();
  // Today fails while refreshing its timeline; its entry, still unsaved, is tried once more.
  timeline.failing = true;
  act(() => {
    window.dispatchEvent(new Event('focus'));
  });
  expect(await screen.findByText("This view couldn't be shown.", {}, APP_WAIT)).toBeInTheDocument();
  timeline.failing = false;
  await waitFor(() => expect(disk.refusals).toBe(2), APP_WAIT);
  await user.click(screen.getByRole('button', { name: 'Calendar' }));
  const preview = await screen.findByRole(
    'region',
    { name: 'Morning entry from 22 November 2026' },
    APP_WAIT,
  );
  return {
    journal,
    saved,
    user,
    include: within(preview).getByRole('checkbox', { name: 'Include in insights and timelines' }),
    free: () => {
      disk.full = false;
    },
  };
}

async function openToday(user: ReturnType<typeof userEvent.setup>) {
  await user.click(
    within(screen.getByRole('navigation', { name: 'Main' })).getByRole('button', { name: 'Today' }),
  );
  await waitFor(() => expect(journalEditor()).toHaveTextContent(WAITING_WRITING), APP_WAIT);
  expect(await screen.findByText('Saved', {}, APP_WAIT)).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Reload saved version' })).not.toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
}

it('saves an insights change together with writing whose save failed, so its retry cannot conflict', async () => {
  const { journal, saved, user, include, free } = await writingWaitingInCalendar();
  free();
  await user.click(include);
  await waitFor(
    async () =>
      expect(await journal.listEntries()).toMatchObject([{ id: saved.id, includeInInsights: false, revision: 2 }]),
    APP_WAIT,
  );
  const [stored] = await journal.listEntries();
  expect(documentText(stored.document)).toBe(WAITING_WRITING);
  await openToday(user);
});

it('withdraws an insights change that could not be saved with the waiting writing', async () => {
  const { journal, saved, user, include, free } = await writingWaitingInCalendar();
  await user.click(include);
  const preview = screen.getByRole('region', { name: 'Morning entry from 22 November 2026' });
  expect(await within(preview).findByRole('alert', {}, APP_WAIT)).toHaveTextContent(ERROR_MESSAGES.storage);
  expect(include).toBeChecked();
  expect(await journal.listEntries()).toMatchObject([{ id: saved.id, includeInInsights: true, revision: 1 }]);

  // Today's retry saves the writing alone: the failed change did not stay behind with it.
  free();
  await openToday(user);
  const [stored] = await journal.listEntries();
  expect(stored).toMatchObject({ id: saved.id, includeInInsights: true, revision: 2 });
  expect(documentText(stored.document)).toBe(WAITING_WRITING);
});
