import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createMemoryStorage } from '../../api/memory';
import { createTestApi } from '../../test/render';
import { CBT_TEMPLATES, newGuidedExercise } from '../../domain/guided';

it('keeps an unavailable reflection uneditable while the original manual worksheet stays usable', async () => {
  const api = createTestApi(), user = userEvent.setup();
  const unsupported = { ...newGuidedExercise(CBT_TEMPLATES[0], '2026-12-17'), templateId: 'cbt.coping-estimate.v999' };
  vi.spyOn(api, 'guidedExercises').mockResolvedValue([unsupported]);
  const save = vi.spyOn(api, 'saveGuidedExercise');
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Exercise library' }));
  await user.click(screen.getByRole('button', { name: 'Resume CBT reflection' }));
  const unavailable = await screen.findByRole('region', { name: 'Unsupported reflection' });
  expect(unavailable).toHaveTextContent('Its saved answers have not been changed');
  expect(within(unavailable).queryByRole('textbox')).toBeNull();
  expect(save).not.toHaveBeenCalled();
  await user.click(within(unavailable).getByRole('button', { name: 'Back to exercises' }));
  await user.click(screen.getByRole('button', { name: 'New thought record' }));
  await screen.findByRole('heading', { name: 'What happened, and when and where?' });
  expect((await api.cbtSessions())[0].answers).toHaveLength(7);
});

it.each([
  ['Coping estimate', 'cbt.coping-estimate.v1', 5],
  ['Positive evidence journal', 'cbt.positive-evidence.v1', 4],
] as const)('uses %s offline, preserving optional answers and the original version after restart', async (title, id, count) => {
  const storage = createMemoryStorage(), api = createTestApi({ storage });
  const send = vi.spyOn(api, 'sendCbtJournalAnalysis');
  const user = userEvent.setup();
  const app = render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Exercise library' }));
  await user.click(screen.getByRole('button', { name: `Preview ${title}` }));
  expect(await api.guidedExercises()).toEqual([]);
  expect(await api.cbtActionPlans()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Start CBT reflection' }));
  const reflection = await screen.findByRole('region', { name: 'CBT reflection' });
  // Deliberate multilingual synthetic authored text.
  fireEvent.change(within(reflection).getByRole('textbox', { name: 'Your CBT answer' }), { target: { value: 'Une observation fictive 日本語 🌿' } });
  await user.click(within(reflection).getByRole('button', { name: 'Pause' }));
  const saved = (await api.guidedExercises())[0];
  expect(saved).toMatchObject({ templateId: id, status: 'paused' });
  app.unmount();
  const reopened = createTestApi({ storage });
  render(<App api={reopened} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Exercise library' }));
  await user.click(await screen.findByRole('button', { name: 'Resume CBT reflection' }));
  const resumed = await screen.findByRole('region', { name: 'CBT reflection' });
  expect(within(resumed).getByRole('textbox', { name: 'Your CBT answer' })).toHaveValue('Une observation fictive 日本語 🌿');
  for (let index = 1; index < count; index++) await user.click(within(resumed).getByRole('button', { name: 'Skip' }));
  await user.click(within(resumed).getByRole('button', { name: 'Complete reflection' }));
  expect((await reopened.guidedExercises())[0]).toMatchObject({ id: saved.id, templateId: id, status: 'completed', answers: saved.answers });
  expect(await reopened.cbtActionPlans()).toEqual([]);
  expect(await reopened.listEntries()).toEqual([]);
  expect(send).not.toHaveBeenCalled();
});

it('reuses one existing experiment plan and the exact canonical ACT values definition', async () => {
  const api = createTestApi(), user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Exercise library' }));
  await user.click(screen.getByRole('button', { name: 'Preview Behavioural experiment' }));
  expect(await api.cbtActionPlans()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Start behavioural experiment' }));
  await screen.findByRole('textbox', { name: 'What do you predict might happen?' });
  expect(await api.cbtActionPlans()).toHaveLength(1);
  expect(await api.guidedExercises()).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Back to exercises' }));
  await user.click(screen.getByRole('button', { name: 'Exercise library' }));
  await user.click(screen.getByRole('button', { name: 'Preview Values-to-action reflection' }));
  await user.click(screen.getByRole('button', { name: 'Start ACT reflection' }));
  await screen.findByRole('heading', { name: 'What matters, one small step' });
  expect((await api.guidedExercises()).map(record => record.templateId)).toEqual(['act.values-action.v1']);
  expect(await api.cbtActionPlans()).toHaveLength(1);
});

it('retries a committed experiment creation after a lost reply without adding a second plan', async () => {
  const api = createTestApi(), user = userEvent.setup();
  const save = api.saveCbtActionPlan;
  vi.spyOn(api, 'saveCbtActionPlan').mockImplementationOnce(async input => {
    await save(input);
    throw { code: 'storage', message: 'Synthetic lost plan acknowledgement.' };
  }).mockImplementation(save);
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Exercise library' }));
  await user.click(screen.getByRole('button', { name: 'Preview Behavioural experiment' }));
  await user.click(screen.getByRole('button', { name: 'Start behavioural experiment' }));
  await screen.findByText('Synthetic lost plan acknowledgement.');
  const first = (await api.cbtActionPlans())[0];
  const edited = await save({ ...first, step: 'A later independently authored step.' });
  await user.click(screen.getByRole('button', { name: 'Start behavioural experiment' }));
  await screen.findByRole('textbox', { name: 'What do you predict might happen?' });
  expect(screen.getByRole('textbox', { name: 'What small step would you like to try?' })).toHaveValue(edited.step);
  expect(await api.cbtActionPlans()).toEqual([edited]);
  expect(await api.guidedExercises()).toEqual([]);
});
