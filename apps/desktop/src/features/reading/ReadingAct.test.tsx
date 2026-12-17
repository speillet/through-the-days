import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it } from 'vitest';
import { App } from '../../App';
import { createTestApi } from '../../test/render';
import { newThoughtRecord } from '../../domain/cbt';
import { ACT_TEMPLATES, CBT_TEMPLATES, newGuidedExercise } from '../../domain/guided';
import { newDraft, newId } from '../../domain/entry';

// Deliberate multilingual synthetic fixture, authored by the fictional person.
const VALUE = 'Une direction choisie : être présent pour mes proches.';
const DATE = '2026-11-20';

it.each(CBT_TEMPLATES)('labels $id as CBT and returns to its original saved reflection', async template => {
  const api = createTestApi(), user = userEvent.setup();
  const draft = newGuidedExercise(template, DATE);
  const saved = await api.saveGuidedExercise({ ...draft, answers: { ...draft.answers, [template.steps[0].key]: 'A fictional concern with uncertainty.' } });
  await act(async () => { render(<App api={api} initialView="weekly" />); });
  const source = await screen.findByRole('article', { name: 'CBT reflection source' });
  expect(source).toHaveTextContent(`CBT · ${template.title}`);
  expect(source).toHaveTextContent('A fictional concern with uncertainty.');
  await user.click(within(source).getByRole('button', { name: 'Open CBT reflection' }));
  await screen.findByRole('region', { name: 'CBT reflection' });
  expect(screen.getByRole('textbox', { name: 'Your CBT answer' })).toHaveValue('A fictional concern with uncertainty.');
  await user.click(screen.getByRole('button', { name: 'Back to exercises' }));
  expect(screen.getByRole('heading', { name: 'Saved CBT reflections' })).toBeVisible();
  expect(await api.guidedExercise(saved.id)).toMatchObject({ templateId: template.id, answers: saved.answers });
});

async function seed(sourceEntryId: string | null = null, api = createTestApi()) {
  const initial = sourceEntryId
    ? newGuidedExercise(ACT_TEMPLATES.find((template) => template.exercise === 'actValuesAction')!, DATE, sourceEntryId)
    : (await api.createCbtPractice({ operationId: newId(), target: 'My fictional direction to revisit.', date: DATE, exercise: 'actValuesAction' })).attempt.guided!;
  const guided = await api.saveGuidedExercise({ ...initial, sourceEntryId, step: 'value', status: 'completed',
    answers: { ...initial.answers, context: 'A first answer, not the value.', value: VALUE, action: 'A fictional short call.' } });
  const plan = await api.createActionFromGuided({ guidedId: guided.id, revision: guided.revision, operationId: newId(), step: 'A fictional short call.' });
  return { api, guided, plan };
}

it('projects ACT by its template/value and chosen date without duplicating path, action or win counts', async () => {
  const { api, guided } = await seed();
  await api.saveCbtSession(newThoughtRecord(DATE));
  const user = userEvent.setup();
  await act(async () => { render(<App api={api} initialView="weekly" />); });
  const reflection = await screen.findByRole('region', { name: 'CBT and ACT reflection' });
  expect(reflection).toHaveTextContent('2 exercises started, 1 completed');
  expect(reflection).toHaveTextContent('1 action plan');
  expect(reflection).toHaveTextContent('Not reviewed');
  const source = within(reflection).getByRole('article', { name: 'ACT reflection source' });
  expect(source).toHaveTextContent('ACT · What matters, one small step');
  expect(source).toHaveTextContent(VALUE);
  expect(source).not.toHaveTextContent('A first answer, not the value.');
  expect(screen.getByText('0 approved small wins and 0 reported actions.')).toBeVisible();
  await user.click(within(source).getByRole('button', { name: 'Open ACT reflection' }));
  await waitFor(() => expect(screen.getByRole('textbox', { name: 'Your ACT answer' })).toHaveValue(VALUE));
  expect((await api.guidedExercise(guided.id)).templateId).toBe('act.values-action.v1');
});

it('hides transitive ACT evidence after an outside-week source exclusion while preserving authored values, plans and focused notes', async () => {
  const api = createTestApi();
  const parent = await api.saveEntry({ ...newDraft('2026-11-02', 'morning', 'Europe/Paris'),
    document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'A fictional parent outside the week.' }] }] } });
  const { guided, plan } = await seed(parent.id, api);
  const user = userEvent.setup();
  await act(async () => { render(<App api={api} initialView="weekly" />); });
  await screen.findByText(VALUE);
  const notes = screen.getByRole('textbox', { name: 'Your notes' });
  fireEvent.change(notes, { target: { value: 'My independent notes remain here.' } });
  await user.click(notes);
  await act(async () => { await api.saveEntry({ ...parent, includeInInsights: false }); window.dispatchEvent(new Event('journal-changed')); });
  await waitFor(() => expect(screen.queryByText(VALUE)).not.toBeInTheDocument());
  expect(notes).toHaveValue('My independent notes remain here.');
  expect(notes).toHaveFocus();
  expect((await api.guidedExercise(guided.id)).answers.value).toBe(VALUE);
  expect((await api.cbtActionPlan(plan.id)).step).toBe('A fictional short call.');
});

it('keeps the ACT timeline layer explicit and qualitative in Gentle view, with exact source navigation and return context', async () => {
  const { api } = await seed();
  await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  const user = userEvent.setup();
  await act(async () => { render(<App api={api} initialView="path" />); });
  const layer = await screen.findByRole('checkbox', { name: 'CBT and ACT exercises and action plans' });
  expect(layer).not.toBeChecked();
  expect(screen.queryByText(VALUE)).not.toBeInTheDocument();
  await user.click(layer);
  const source = await screen.findByRole('article', { name: 'ACT reflection source' });
  expect(source).toHaveTextContent(VALUE);
  expect(source).not.toHaveTextContent(/intensity|alignment score/i);
  await user.click(within(source).getByRole('button', { name: 'Open ACT reflection' }));
  await screen.findByRole('textbox', { name: 'Your ACT answer' });
  await user.click(screen.getByRole('button', { name: 'The Path So Far' }));
  expect(await screen.findByRole('checkbox', { name: 'CBT and ACT exercises and action plans' })).toBeChecked();
  expect(await screen.findByText(VALUE)).toBeVisible();
  await user.click(screen.getByRole('button', { name: 'Weekly Review' }));
  const weekly = await screen.findByRole('region', { name: 'CBT and ACT reflection' });
  expect(weekly).toHaveTextContent(VALUE);
  expect(weekly).not.toHaveTextContent(/\d+ exercises? started/);
});
