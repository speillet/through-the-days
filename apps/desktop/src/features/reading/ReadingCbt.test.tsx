import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import { newActionPlan, newThoughtRecord } from '../../domain/cbt';
import { newDraft, newId } from '../../domain/entry';

it('reviews distinct CBT evidence, follows its saved source and preserves notes after deletion', async () => {
  const api = createTestApi();
  const user = userEvent.setup();
  const entry = await api.saveEntry({ ...newDraft('2026-11-20', 'morning', 'Europe/Paris'),
    actions: [{ id: newId(), text: 'One synthetic reported action.', category: '' }],
    wins: [{ id: newId(), text: 'One approved synthetic win.', origin: 'manual', includeInInsights: true }],
  });
  const worksheet = await api.saveCbtSession({ ...newThoughtRecord('2026-11-20', entry.id), answers: newThoughtRecord('2026-11-20').answers.map((answer, index) => ({ ...answer, text: index === 0 ? 'A fictional weekly situation.' : '' })) });
  await api.saveCbtSession({ ...newThoughtRecord('2026-11-21'), status: 'completed' });
  const plan = await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris', worksheet.id), step: 'A fictional weekly small step.', outcome: 'notYet', lesson: 'A fictional lesson to revisit.' });
  await api.saveWeeklyNotes('2026-11-20', 'Keep my synthetic weekly notes.', 0);
  await api.generateWeeklySummary('2026-11-20');
  render(<App api={api} initialView="weekly" />);
  const cbt = await screen.findByRole('region', { name: 'CBT and ACT reflection' });
  expect(cbt).toHaveTextContent('2 exercises started, 1 completed');
  expect(cbt).toHaveTextContent('1 action plan');
  expect(cbt).toHaveTextContent('Not yet');
  expect(screen.getByText('1 approved small win and 1 reported action.')).toBeInTheDocument();
  await user.click(within(cbt).getByRole('button', { name: 'Open action plan' }));
  await waitFor(() => expect(screen.getByLabelText('What small step would you like to try?')).toHaveValue('A fictional weekly small step.'));
  await user.click(screen.getByRole('button', { name: 'Weekly Review' }));
  await screen.findByRole('region', { name: 'CBT and ACT reflection' });
  await act(async () => { await api.trashCbtActionPlan(plan.id, plan.revision); window.dispatchEvent(new Event('journal-changed')); });
  await waitFor(() => expect(screen.queryByText('A fictional weekly small step.')).not.toBeInTheDocument());
  expect(screen.getByRole('textbox', { name: 'Your notes' })).toHaveValue('Keep my synthetic weekly notes.');
  expect(screen.getByText(/Sources changed/)).toBeInTheDocument();
  expect(await api.listEntries()).toEqual([entry]);
});

it('adds an optional CBT timeline layer, preserves it on return, and removes excluded sources', async () => {
  const api = createTestApi();
  const user = userEvent.setup();
  const worksheet = await api.saveCbtSession(newThoughtRecord('2026-11-20'));
  const plan = await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris', worksheet.id), step: 'A synthetic timeline step.', outcome: 'notYet' });
  render(<App api={api} initialView="path" />);
  const layer = await screen.findByRole('checkbox', { name: 'CBT and ACT exercises and action plans' });
  expect(layer).not.toBeChecked();
  expect(screen.queryByText('A synthetic timeline step.')).not.toBeInTheDocument();
  await user.click(layer);
  await screen.findByText('A synthetic timeline step.');
  await user.click(screen.getByRole('button', { name: 'Open action plan' }));
  await screen.findByRole('heading', { name: 'A small action, then a chance to learn' });
  await user.click(screen.getByRole('button', { name: 'Save and return to exercises' }));
  await screen.findByRole('button', { name: 'Review small action' });
  await user.click(screen.getByRole('button', { name: 'The Path So Far' }));
  expect(await screen.findByRole('checkbox', { name: 'CBT and ACT exercises and action plans' })).toBeChecked();
  await screen.findByText('A synthetic timeline step.');
  await act(async () => { await api.saveCbtSession({ ...worksheet, includeInInsights: false }); window.dispatchEvent(new Event('journal-changed')); });
  await waitFor(() => expect(screen.queryByText('A synthetic timeline step.')).not.toBeInTheDocument());
  expect((await api.cbtActionPlan(plan.id)).outcome).toBe('notYet');
});

it('hides CBT sources during a delayed refresh while weekly notes keep their text and focus', async () => {
  const api = createTestApi();
  const plan = await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris'), step: 'A synthetic private CBT excerpt.' });
  await api.saveWeeklyNotes('2026-11-20', 'Synthetic notes stay visible.', 0);
  await api.generateWeeklySummary('2026-11-20');
  render(<App api={api} initialView="weekly" />);
  await screen.findByText('A synthetic private CBT excerpt.');
  const original = api.weeklyReview;
  const waiting: Array<() => void> = [];
  vi.spyOn(api, 'weeklyReview').mockImplementation((date) => new Promise((resolve) => { waiting.push(() => { void original(date).then(resolve); }); }));
  const notes = screen.getByRole('textbox', { name: 'Your notes' });
  notes.focus();
  await act(async () => { await api.saveCbtActionPlan({ ...plan, includeInInsights: false }); window.dispatchEvent(new Event('journal-changed')); });
  expect(screen.queryByText('A synthetic private CBT excerpt.')).not.toBeInTheDocument();
  expect(notes).toHaveFocus();expect(notes).toHaveValue('Synthetic notes stay visible.');
  await act(async () => { waiting.forEach((release) => release()); });
  await waitFor(() => expect(screen.getByText(/Sources changed/)).toBeInTheDocument());
});

it('does not resurrect a removed timeline excerpt from an earlier delayed reply', async () => {
  const api = createTestApi();
  const user = userEvent.setup();
  const plan = await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris'), step: 'A synthetic excerpt that becomes private.' });
  render(<App api={api} initialView="path" />);
  await user.click(await screen.findByRole('checkbox', { name: 'CBT and ACT exercises and action plans' }));
  await screen.findByText('A synthetic excerpt that becomes private.');
  const read = api.cbtEvidence;
  const before = await read('2026-10-24', '2026-11-22');
  const waiting: Array<(value: typeof before) => void> = [];
  vi.spyOn(api, 'cbtEvidence').mockImplementation(() => new Promise((resolve) => waiting.push(resolve)));
  await act(async () => { await api.trashCbtActionPlan(plan.id, plan.revision); window.dispatchEvent(new Event('journal-changed')); });
  expect(screen.queryByText('A synthetic excerpt that becomes private.')).not.toBeInTheDocument();
  await act(async () => { window.dispatchEvent(new Event('journal-changed')); });
  await waitFor(() => expect(waiting).toHaveLength(2));
  await act(async () => { waiting[0](before); });
  expect(screen.queryByText('A synthetic excerpt that becomes private.')).not.toBeInTheDocument();
  await act(async () => { waiting[1](await read('2026-10-24', '2026-11-22')); });
  await screen.findByText(/No records in the selected layers/);
  expect(screen.queryByText('A synthetic excerpt that becomes private.')).not.toBeInTheDocument();
});

it('hides an already generated numeric CBT summary when score visibility is off and keeps qualitative sources', async () => {
  const api = createTestApi();
  await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris'), step: 'A qualitative synthetic action.', outcome: 'notYet' });
  await api.generateWeeklySummary('2026-11-21');
  await api.setPreferences({ ...(await api.getPreferences()), showScores: false, gentle: false });
  render(<App api={api} initialView="weekly" />);
  await screen.findByText('A qualitative synthetic action.');
  expect(screen.queryByRole('region', { name: 'Optional local summary' })).not.toBeInTheDocument();
  expect(screen.queryByText(/\d+ worksheets? started/)).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Open action plan' })).toBeInTheDocument();
});
