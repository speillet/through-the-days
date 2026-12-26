import { fireEvent, render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import type { JournalApi } from '../../api/client';
import type { WeeklyReview } from '../../api/types';
import { createMemoryApi, createMemoryStorage, ERROR_MESSAGES } from '../../api/memory';
import { newDraft, promotePride } from '../../domain/entry';

it('preserves a zero-based ordered list when reading the saved entry in Book View', async () => {
  const api = createMemoryApi({ storage: createMemoryStorage(), now: () => new Date('2026-11-22T12:00:00Z') });
  await api.saveEntry({ ...newDraft('2026-11-22', 'morning', 'Europe/Paris'), document: {
    type: 'doc', content: [{ type: 'orderedList', attrs: { start: 0 }, content: [
      { type: 'listItem', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Synthetic first item.' }] }] },
    ] }],
  } });
  render(<App api={api} initialView="book" />);
  const item = await screen.findByText('Synthetic first item.');
  expect(item.closest('ol')).toHaveAttribute('start', '0');
});

it('opens both calendar slots and reads a complete long entry once in Book View', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const draft = newDraft('2026-11-22', 'morning', 'Europe/Paris');
  draft.mood = 5;
  draft.energy = 3;
  draft.document = {
    type: 'doc',
    content: Array.from({ length: 140 }, (_, index) => ({
      type: 'paragraph',
      content: [{ type: 'text', text: `Synthetic passage ${index + 1}.` }],
    })),
  };
  await api.saveEntry(draft);
  await api.saveEntry({ ...newDraft('2026-11-22', 'evening', 'Europe/Paris'), mood: 7, energy: 6 });
  render(<App api={api} initialView="calendar" />);
  const user = userEvent.setup();
  expect(await screen.findByRole('heading', { name: 'Calendar' })).toBeInTheDocument();
  expect(await screen.findByText('Mood 5/10 (neutral)')).toBeInTheDocument();
  const preview = within(screen.getByRole('region', { name: 'Selected date' }));
  expect(preview.getByText('Mood 7/10')).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Read Morning in Book View' }));
  const article = await screen.findByRole('article', { name: 'Morning journal entry' });
  expect(within(article).getByText('Synthetic passage 1.')).toBeInTheDocument();
  expect(within(article).getAllByText('Synthetic passage 140.')).toHaveLength(1);
  await user.click(screen.getByRole('button', { name: 'Next entry' }));
  expect(await screen.findByRole('article', { name: 'Evening journal entry' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Return to Calendar' }));
  expect(await screen.findByRole('heading', { name: 'Calendar' })).toBeInTheDocument();
});

it('retains weekly notes across a failed save and view changes, then retries without data loss', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const control = { failing: true };
  const save = api.saveWeeklyNotes.bind(api);
  vi.spyOn(api, 'saveWeeklyNotes').mockImplementation((...args) =>
    control.failing ? Promise.reject({ code: 'storage', message: 'Synthetic note save failed.' }) : save(...args),
  );
  render(<App api={api} initialView="weekly" />);
  const user = userEvent.setup();
  await screen.findByRole('heading', { name: 'Monday 16 November 2026 to Sunday 22 November 2026' });
  await user.type(
    screen.getByRole('textbox', { name: 'Your notes' }),
    'Synthetic weekly reflection to keep.',
  );
  expect(await screen.findByRole('alert')).toHaveTextContent('Synthetic note save failed.');
  // Another view waits for the notes: their save is tried again and fails, so the week stays open.
  await user.click(screen.getByRole('button', { name: 'Calendar' }));
  expect(await screen.findByText(/These notes have changes that are not saved yet/)).toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'Your notes' })).toHaveValue('Synthetic weekly reflection to keep.');
  control.failing = false;
  await user.click(screen.getByRole('button', { name: 'Retry saving notes' }));
  await waitFor(async () =>
    expect((await api.weeklyReview('2026-11-22')).notes).toBe('Synthetic weekly reflection to keep.'),
  );
  await user.click(screen.getByRole('button', { name: 'Calendar' }));
  expect(await screen.findByRole('grid', { name: 'November 2026' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Weekly Review' }));
  expect(await screen.findByRole('textbox', { name: 'Your notes' })).toHaveValue(
    'Synthetic weekly reflection to keep.',
  );
});

it('adds, edits and removes a private milestone through the long-range view', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  render(<App api={api} initialView="path" />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Add milestone' }));
  await user.type(screen.getByRole('textbox', { name: 'Title' }), 'Synthetic meaningful pause');
  await user.click(screen.getByRole('button', { name: 'Save milestone' }));
  expect(await screen.findByRole('heading', { name: 'Synthetic meaningful pause' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Edit milestone' }));
  await user.type(screen.getByRole('textbox', { name: 'Title' }), ' revisited');
  await user.click(screen.getByRole('button', { name: 'Save milestone' }));
  expect(
    await screen.findByRole('heading', { name: 'Synthetic meaningful pause revisited' }),
  ).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Delete milestone' }));
  await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete milestone' }));
  await waitFor(() =>
    expect(
      screen.queryByRole('heading', { name: 'Synthetic meaningful pause revisited' }),
    ).not.toBeInTheDocument(),
  );
  expect(await api.listMilestones()).toEqual([]);
});

it('combines local search with slot filters and opens the exact saved source', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  // Deliberate multilingual synthetic fixture.
  const entry = {
    ...newDraft('2026-11-21', 'evening', 'Europe/Paris'),
    document: {
      type: 'doc',
      content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Synthetic journée paisible 🌿' }] }],
    },
  };
  await api.saveEntry(entry);
  render(<App api={api} initialView="journal" />);
  const user = userEvent.setup();
  await user.type(await screen.findByRole('searchbox', { name: 'Search journal' }), 'journee');
  expect(await screen.findByText('Synthetic journée paisible 🌿')).toBeInTheDocument();
  await user.selectOptions(screen.getByRole('combobox', { name: 'Slot filter' }), 'morning');
  await waitFor(() => expect(screen.queryByText('Synthetic journée paisible 🌿')).not.toBeInTheDocument());
  await user.selectOptions(screen.getByRole('combobox', { name: 'Slot filter' }), '');
  await user.click(await screen.findByRole('button', { name: 'Edit Evening entry from 21 November 2026' }));
  expect(await screen.findByRole('textbox', { name: /Evening journal/ })).toHaveTextContent(
    'Synthetic journée paisible 🌿',
  );
});

it('finds a partly bold word by the whole word and shows its excerpt without added line breaks', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const excerpt = 'Synthetic peaceful afternoon. I felt calm today.';
  await api.saveEntry({
    ...newDraft('2026-11-21', 'evening', 'Europe/Paris'),
    document: {
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [
            { type: 'text', text: 'Synthetic peaceful ' },
            { type: 'text', text: 'after', marks: [{ type: 'bold' }] },
            { type: 'text', text: 'noon. I felt ' },
            { type: 'text', text: 'calm', marks: [{ type: 'bold' }] },
            { type: 'text', text: ' today.' },
          ],
        },
      ],
    },
  });
  render(<App api={api} initialView="journal" />);
  const user = userEvent.setup();
  const search = await screen.findByRole('searchbox', { name: 'Search journal' });
  // Pasting sends each query whole: no partial or empty query can show the entry in between.
  await user.click(search);
  await user.paste('after');
  expect(await screen.findByText('No entries match these filters.')).toBeInTheDocument();
  await user.paste('noon');
  expect(search).toHaveValue('afternoon');
  expect((await screen.findByText(excerpt)).textContent).toBe(excerpt);
});

it('keeps reported activities distinct from plans, wins and scores, and restores measures after focus', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const morning = newDraft('2026-11-20', 'morning', 'Europe/Paris');
  morning.mood = 2;
  morning.pride = 8;
  morning.actions = [
    { id: 'synthetic-rest', text: 'Synthetic rest', category: 'rest' },
    { id: 'synthetic-walk', text: 'Synthetic walk', category: 'other' },
  ];
  await api.saveEntry(morning);
  const evening = newDraft('2026-11-20', 'evening', 'Europe/Paris');
  evening.reflection.intention = 'Synthetic plan to read tomorrow.';
  evening.reflection.proudOf = 'Synthetic pride.';
  await api.saveEntry(promotePride(evening));
  await api.saveEntry({
    ...newDraft('2026-11-21', 'morning', 'Europe/Paris'),
    actions: [{ id: 'synthetic-private', text: 'Synthetic activity', category: 'rest' }],
    includeInInsights: false,
  });
  const user = userEvent.setup();
  const mounted = render(<App api={api} initialView="trends" />);
  const list = within(await screen.findByRole('list', { name: 'Recorded days and gaps' }));
  const activities = screen.getByRole('checkbox', { name: 'Logged activities' });
  expect(activities).not.toBeChecked();
  await user.click(activities);
  expect(await list.findByText('Activities 2')).toBeVisible();
  expect(list.getByText('Activities —')).toBeVisible();
  expect(list.getByText('Mood 2/10')).toBeVisible();
  expect(list.getByText('Pride 8/10')).toBeVisible();
  expect(screen.getByText('2 activities, n=1')).toBeVisible();
  expect(list.getAllByText('No entry')).toHaveLength(13);
  await user.click(screen.getByRole('checkbox', { name: 'Pride' }));
  const focus = screen.getByRole('button', { name: 'See what moved forward' });
  await user.click(focus);
  expect(list.queryByText('Mood 2/10')).toBeNull();
  expect(list.getByText('Pride 8/10')).toBeVisible();
  await user.click(focus);
  expect(list.queryByText('Pride 8/10')).toBeNull();
  expect(list.getByText('Mood 2/10')).toBeVisible();
  await waitFor(async () => expect((await api.getPreferences()).timelineMetrics).toContain('activities'));
  mounted.unmount();
  render(<App api={api} initialView="calendar" />);
  const recent = within(await screen.findByRole('region', { name: 'Recent journal days' }));
  expect(await recent.findByText('Activities 2')).toBeVisible();
  await user.click(recent.getByRole('button', { name: /Friday 20 November 2026/ }));
  expect(await screen.findByRole('heading', { name: 'Friday 20 November 2026' })).toBeVisible();
});

it('counts two activity slots on one date and recalculates totals for the chosen slot', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  await api.setPreferences({ ...(await api.getPreferences()), timelineMetrics: ['activities'] });
  for (const slot of ['morning', 'evening'] as const) {
    await api.saveEntry({
      ...newDraft('2026-11-22', slot, 'Europe/Paris'),
      actions: [{ id: `synthetic-rest-${slot}`, text: 'Synthetic rest', category: 'rest' }],
    });
  }
  render(<App api={api} initialView="trends" />);
  expect(await screen.findByText('2 activities, n=2')).toBeVisible();
  expect(screen.getByText('1 recorded day of 14', { selector: 'span' })).toBeVisible();
  expect(screen.getAllByText('Activities 1')).toHaveLength(2);
  await userEvent.setup().selectOptions(screen.getByRole('combobox', { name: 'Slot filter' }), 'evening');
  expect(await screen.findByText('1 activity, n=1')).toBeVisible();
  const timeline = within(screen.getByRole('list', { name: 'Recorded days and gaps' }));
  expect(timeline.getByText('Evening')).toBeVisible();
  expect(timeline.queryByText('Morning')).toBeNull();
  expect(timeline.getByText('Activities 1')).toBeVisible();
});

it.each([{ gentle: true }, { showScores: false }])('hides activity counts and focus with %o', async (setting) => {
  const api = createMemoryApi({ storage: createMemoryStorage(), now: () => new Date('2026-11-22T12:00:00Z') });
  await api.setPreferences({ ...(await api.getPreferences()), ...setting, timelineMetrics: ['activities'] });
  await api.saveEntry({
    ...newDraft('2026-11-22', 'morning', 'Europe/Paris'),
    actions: [{ id: 'synthetic-rest', text: 'Synthetic rest', category: 'rest' }],
  });
  render(<App api={api} initialView="trends" />);
  expect(await screen.findByText('Recorded')).toBeVisible();
  expect(screen.queryByText(/Activities 1|Logged activities|See what moved forward|1 activity/i)).toBeNull();
  expect((await api.getPreferences()).timelineMetrics).toEqual(['activities']);
});

it('keeps historical timeline ranges, slot values and gaps, and remembers every hidden series', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  await api.saveEntry({ ...newDraft('2026-11-20', 'morning', 'Europe/Paris'), mood: 2, energy: 3 });
  await api.saveEntry({ ...newDraft('2026-11-20', 'evening', 'Europe/Paris'), mood: 7, energy: 6 });
  const mounted = render(<App api={api} initialView="trends" />);
  const user = userEvent.setup();
  fireEvent.change(await screen.findByLabelText('Ending on'), { target: { value: '2026-11-20' } });
  const timeline = await screen.findByRole('list', { name: 'Recorded days and gaps' });
  await waitFor(() => expect(within(timeline).getAllByRole('listitem')).toHaveLength(14));
  expect(timeline.querySelector('time')).toHaveAttribute('datetime', '2026-11-07');
  expect(within(timeline).getByText('Mood 2/10')).toBeInTheDocument();
  expect(within(timeline).getByText('Mood 7/10')).toBeInTheDocument();
  expect(within(timeline).getAllByText('Pride —')).toHaveLength(2);
  expect(within(timeline).getAllByText('No entry')).toHaveLength(13);
  await user.click(screen.getByRole('button', { name: '7 days' }));
  await waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Recorded days and gaps' })).getAllByRole('listitem'),
    ).toHaveLength(7),
  );
  await user.click(screen.getByRole('button', { name: '30 days' }));
  await waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Recorded days and gaps' })).getAllByRole('listitem'),
    ).toHaveLength(30),
  );
  for (const name of ['Mood', 'Energy', 'Pride', 'Perceived progress']) {
    await user.click(screen.getByRole('checkbox', { name }));
  }
  await waitFor(async () => expect((await api.getPreferences()).timelineMetrics).toEqual([]));
  mounted.unmount();
  render(<App api={api} initialView="trends" />);
  fireEvent.change(await screen.findByLabelText('Ending on'), { target: { value: '2026-11-20' } });
  for (const name of ['Mood', 'Energy', 'Pride', 'Perceived progress']) {
    expect(await screen.findByRole('checkbox', { name })).not.toBeChecked();
  }
  const restored = await screen.findByRole('list', { name: 'Recorded days and gaps' });
  expect(within(restored).getAllByRole('listitem')).toHaveLength(30);
  expect(restored.querySelector('time')).toHaveAttribute('datetime', '2026-10-22');
  expect(within(restored).queryByText(/Mood \d/)).not.toBeInTheDocument();
  const days = within(restored).getAllByRole('listitem');
  within(days[days.length - 1])
    .getByRole('button')
    .focus();
  await user.keyboard('{Enter}');
  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Friday 20 November 2026');
});

it('reviews three scored drafts on two dates as two days and keeps weekly notes outside the counts', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const morning = newDraft('2026-11-20', 'morning', 'Europe/Paris');
  morning.mood = 2;
  morning.energy = 3;
  morning.pride = 9;
  morning.reflection.proudOf = 'Synthetic: made room for rest.';
  morning.actions = [{ id: 'synthetic-rest', text: 'Synthetic rest', category: 'rest' }];
  await api.saveEntry(promotePride(promotePride(morning)));
  await api.saveEntry({ ...newDraft('2026-11-20', 'evening', 'Europe/Paris'), mood: 7, progress: 8 });
  await api.saveEntry({ ...newDraft('2026-11-22', 'morning', 'Europe/Paris'), mood: 6, energy: 9 });
  await api.saveEntry(newDraft('2026-11-23', 'morning', 'Europe/Paris'));
  render(<App api={api} initialView="weekly" />);
  const user = userEvent.setup();
  expect(await screen.findByText(/2 recorded days of 7; 3 saved entries/)).toBeInTheDocument();
  expect(screen.getByText('Mean 5/10, n=3')).toBeInTheDocument();
  expect(screen.getByText('Mean 6/10, n=2')).toBeInTheDocument();
  expect(screen.getByText('Mean 5/10, n=3').closest('dd')).toHaveTextContent('2 recorded days of 7');
  expect(screen.getByText('Mean 9/10, n=1').closest('dd')).toHaveTextContent('1 recorded day of 7');
  expect(screen.getByText(/1 approved small win and 1 reported action/)).toBeInTheDocument();
  expect(screen.getByText('No CBT or ACT records dated in this week are included in insights.')).toBeInTheDocument();
  await user.type(screen.getByRole('textbox', { name: 'Your notes' }), 'Synthetic weekly notes.');
  await user.click(screen.getByRole('button', { name: 'Save notes' }));
  await waitFor(async () =>
    expect((await api.weeklyReview('2026-11-22')).notes).toBe('Synthetic weekly notes.'),
  );
  expect(screen.getByText(/2 recorded days of 7; 3 saved entries/)).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Previous week' }));
  expect(await screen.findByText(/0 recorded days of 7; 0 saved entries/)).toBeInTheDocument();
  expect(screen.getByText(/No recorded entries in this week/)).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Next week' }));
  expect(await screen.findByRole('textbox', { name: 'Your notes' })).toHaveValue('Synthetic weekly notes.');
});

it('asks for a title instead of saving a milestone without one', async () => {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T12:00:00Z'),
  });
  const save = vi.spyOn(api, 'saveMilestone');
  render(<App api={api} initialView="path" />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Add milestone' }));
  const dialog = screen.getByRole('dialog', { name: 'Add milestone' });
  const title = within(dialog).getByRole('textbox', { name: 'Title' });
  for (const blank of ['', '   ']) {
    await user.clear(title);
    if (blank) await user.type(title, blank);
    await user.click(within(dialog).getByRole('button', { name: 'Save milestone' }));
    expect(within(dialog).getByRole('alert')).toHaveTextContent('Add a title before saving this milestone.');
    expect(title).toHaveFocus();
  }
  expect(screen.queryByText(ERROR_MESSAGES.document)).not.toBeInTheDocument();
  expect(save).not.toHaveBeenCalled();
  expect(await api.listMilestones()).toEqual([]);

  await user.type(title, 'Synthetic titled milestone');
  await user.click(within(dialog).getByRole('button', { name: 'Save milestone' }));
  expect(await screen.findByRole('heading', { name: 'Synthetic titled milestone' })).toBeInTheDocument();
  expect(save).toHaveBeenCalledTimes(1);
});

it('lists the sources of the week of 27 December 9999, which the journal ends on +10000-01-02', async () => {
  const journal = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('9999-12-31T12:00:00Z'),
  });
  const saved = await journal.saveEntry({
    ...newDraft('9999-12-31', 'evening', 'Europe/Paris'),
    mood: 6,
    document: {
      type: 'doc',
      content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Synthetic last-week source.' }] }],
    },
  });
  // The native journal's review of that week: the browser preview writes no five-digit year.
  const week = ['9999-12-27', '9999-12-28', '9999-12-29', '9999-12-30', '9999-12-31'];
  const none = { observations: 0, recordedDays: 0, mean: null };
  const review = vi.fn(async (): Promise<WeeklyReview> => ({
    cbt: { started: 0, completed: 0, worksheets: [], plans: [] },
    weekStart: '9999-12-27',
    weekEnd: '+10000-01-02',
    notes: '',
    revision: 0,
    summary: null,
    stale: false,
    report: {
      from: '9999-12-27',
      to: '+10000-01-02',
      calendarDays: 7,
      recordedDays: 1,
      entries: 1,
      wins: 0,
      actions: 0,
      mood: { observations: 1, recordedDays: 1, mean: 6 },
      energy: none,
      pride: none,
      progress: none,
      days: [...week, '+10000-01-01', '+10000-01-02'].map((date) => ({
        date,
        observations:
          date === saved.date
            ? [{ id: saved.id, slot: saved.slot, mood: 6, energy: null, pride: null, progress: null, activityCount: null }]
            : [],
      })),
    },
  }));
  const api: JournalApi = { ...journal, weeklyReview: review };
  render(<App api={api} initialView="weekly" />);
  expect(await screen.findByText(/^1 recorded day of 7; 1 saved entry/)).toBeInTheDocument();
  expect(await screen.findByText('Synthetic last-week source.')).toBeInTheDocument();
  expect(screen.queryByText(/No recorded entries in this week/)).not.toBeInTheDocument();
  expect(review).toHaveBeenCalledWith('9999-12-27');
});
