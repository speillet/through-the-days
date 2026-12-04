import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createMemoryStorage } from '../../api/memory';
import { ACT_TEMPLATES, newGuidedExercise } from '../../domain/guided';
import { createTestApi } from '../../test/render';

async function openCatalogue(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await screen.findByRole('button', { name: 'New ACT reflection' }));
  return screen.getByRole('region', { name: 'Manual ACT exercises' });
}
async function start(user: ReturnType<typeof userEvent.setup>, index = 0) {
  const catalogue = await openCatalogue(user);
  await user.click(within(catalogue).getByRole('button', { name: `Preview ${ACT_TEMPLATES[index].title}` }));
  await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
  return screen.findByRole('region', { name: 'ACT reflection' });
}

describe('manual ACT reflection through the application', () => {
  it.each(ACT_TEMPLATES)('previews and completes every optional step of $id offline without inventing actions', async (template) => {
    const api = createTestApi();
    const request = vi.spyOn(api, 'sendCbtJournalAnalysis');
    const user = userEvent.setup();
    render(<App api={api} initialView="cbt" />);
    const catalogue = await openCatalogue(user);
    await user.click(within(catalogue).getByRole('button', { name: `Preview ${template.title}` }));
    const preview = within(catalogue).getByLabelText(`${template.title} preview`);
    for (const step of template.steps) expect(preview).toHaveTextContent(step.question);
    await expect(api.guidedExercises()).resolves.toEqual([]);
    await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
    const reflection = await screen.findByRole('region', { name: 'ACT reflection' });
    for (let index = 0; index < template.steps.length; index++) {
      expect(within(reflection).getByRole('heading', { name: template.steps[index].question })).toBeVisible();
      if (template.steps[index].support) expect(reflection).toHaveTextContent(template.steps[index].support!);
      expect(within(reflection).getByRole('textbox', { name: 'Your ACT answer' })).toHaveValue('');
      if (index < template.steps.length - 1) await user.click(within(reflection).getByRole('button', { name: 'Skip' }));
    }
    await user.click(within(reflection).getByRole('button', { name: 'Complete reflection' }));
    await screen.findByRole('button', { name: 'Open ACT reflection' });
    const saved = (await api.guidedExercises())[0];
    expect(saved).toMatchObject({ templateId: template.id, status: 'completed', date: '2026-11-22' });
    expect(Object.values(saved.answers).every((answer) => answer === '')).toBe(true);
    expect(saved.completedAt).not.toBeNull();
    expect(await api.cbtActionPlans()).toEqual([]);
    expect(await api.listEntries()).toEqual([]);
    expect(request).not.toHaveBeenCalled();
  });

  it('pauses and reopens multilingual answers at the same step without changing the saved version', async () => {
    // Deliberate multilingual fixture.
    const storage = createMemoryStorage(), api = createTestApi({ storage });
    const user = userEvent.setup();
    const first = render(<App api={api} initialView="cbt" />);
    await start(user);
    fireEvent.change(screen.getByRole('textbox', { name: 'Your ACT answer' }), { target: { value: 'Une pensée fictive. 日本語 🌿' } });
    await user.click(screen.getByRole('button', { name: 'Next' }));
    fireEvent.change(screen.getByRole('textbox', { name: 'Your ACT answer' }), { target: { value: 'Un contexte fictif.' } });
    await user.click(screen.getByRole('button', { name: 'Pause' }));
    await screen.findByRole('button', { name: 'Resume ACT reflection' });
    const saved = (await api.guidedExercises())[0];
    first.unmount();
    const reopened = createTestApi({ storage });
    render(<App api={reopened} initialView="cbt" />);
    await user.click(await screen.findByRole('button', { name: 'ACT reflections' }));
    await user.click(await screen.findByRole('button', { name: 'Resume ACT reflection' }));
    expect(screen.getByRole('textbox', { name: 'Your ACT answer' })).toHaveValue('Un contexte fictif.');
    await user.click(screen.getByRole('button', { name: 'Previous' }));
    expect(screen.getByRole('textbox', { name: 'Your ACT answer' })).toHaveValue('Une pensée fictive. 日本語 🌿');
    expect((await reopened.guidedExercises())[0]).toMatchObject({ id: saved.id, templateId: saved.templateId, createdAt: saved.createdAt });
  });

  it('keeps unsaved answers visible when a save, step move, navigation or supported quit fails', async () => {
    const api = createTestApi(), user = userEvent.setup();
    const confirm = vi.spyOn(api, 'confirmExit');
    let flush: (() => void | Promise<void>) | undefined;
    vi.spyOn(api, 'onFlushRequest').mockImplementation((callback) => { flush = callback; return () => {}; });
    render(<App api={api} initialView="cbt" />);
    await start(user);
    const save = api.saveGuidedExercise;
    vi.spyOn(api, 'saveGuidedExercise').mockRejectedValue({ code: 'storage', message: 'Synthetic guided save failure.' });
    fireEvent.change(screen.getByRole('textbox', { name: 'Your ACT answer' }), { target: { value: 'A fictional answer still waiting.' } });
    await user.click(screen.getByRole('button', { name: 'Next' }));
    await screen.findByText(/Synthetic guided save failure/);
    await user.click(screen.getByRole('button', { name: 'Settings' }));
    expect(screen.getByRole('textbox', { name: 'Your ACT answer' })).toHaveValue('A fictional answer still waiting.');
    await flush?.();
    expect(confirm).not.toHaveBeenCalled();
    vi.mocked(api.saveGuidedExercise).mockImplementation(save);
    await user.click(screen.getByRole('button', { name: 'Retry saving' }));
    await waitFor(() => expect(screen.getByText('Saved', { exact: true })).toBeVisible());
    await user.click(screen.getByRole('button', { name: 'Return to Journal' }));
    await screen.findByRole('heading', { name: /Morning journal/ });
    expect((await api.guidedExercises())[0].answers.thought).toBe('A fictional answer still waiting.');
  });

  it('requires an editable explicit action preview and keeps the value separate from the plan outcome', async () => {
    // Deliberate multilingual fixture.
    const api = createTestApi(), user = userEvent.setup();
    const initial = newGuidedExercise(ACT_TEMPLATES[3], '2026-11-22');
    initial.answers.value = 'Une direction de patience.';
    initial.answers.action = 'A fictional possible action.';
    await api.saveGuidedExercise(initial);
    render(<App api={api} initialView="cbt" />);
    await user.click(await screen.findByRole('button', { name: 'ACT reflections' }));
    await user.click(await screen.findByRole('button', { name: 'Resume ACT reflection' }));
    await user.click(screen.getByRole('button', { name: 'Plan a small action' }));
    expect(screen.getByRole('textbox', { name: 'Action to plan' })).toHaveValue('A fictional possible action.');
    expect(await api.cbtActionPlans()).toEqual([]);
    fireEvent.change(screen.getByRole('textbox', { name: 'Action to plan' }), { target: { value: 'A smaller fictional action.' } });
    await user.click(screen.getByRole('button', { name: 'Settings' }));
    expect(screen.getByRole('textbox', { name: 'Action to plan' })).toHaveValue('A smaller fictional action.');
    await user.click(screen.getByRole('button', { name: 'Create action plan' }));
    await screen.findByRole('region', { name: 'Small action plan' });
    expect((await api.cbtActionPlans())[0]).toMatchObject({ guidedExerciseId: initial.id, sessionId: null, step: 'A smaller fictional action.', outcome: null });
    await user.selectOptions(screen.getByLabelText('What happened?'), 'notYet');
    await user.click(screen.getByRole('button', { name: 'Save and return to exercises' }));
    await screen.findByRole('button', { name: 'Review small action' });
    expect((await api.guidedExercise(initial.id)).answers.value).toBe('Une direction de patience.');
    expect((await api.cbtActionPlans())[0].outcome).toBe('notYet');
  });

  it('retries a lost save acknowledgement without a duplicate revision or history entry', async () => {
    const api = createTestApi(), user = userEvent.setup();
    render(<App api={api} initialView="cbt" />);
    await start(user);
    const save = api.saveGuidedExercise;
    let loseReply = true;
    vi.spyOn(api, 'saveGuidedExercise').mockImplementation(async (exercise) => {
      const saved = await save(exercise);
      if (loseReply) { loseReply = false; throw { code: 'storage', message: 'Synthetic lost acknowledgement.' }; }
      return saved;
    });
    fireEvent.change(screen.getByRole('textbox', { name: 'Your ACT answer' }), { target: { value: 'A fictional answer whose acknowledgement was lost.' } });
    await user.click(screen.getByRole('button', { name: 'Save now' }));
    await screen.findByText(/Synthetic lost acknowledgement/);
    const stored = (await api.guidedExercises())[0];
    expect(stored.revision).toBe(2);
    await user.click(screen.getByRole('button', { name: 'Retry saving' }));
    await waitFor(() => expect(screen.getByText('Saved', { exact: true })).toBeVisible());
    expect((await api.guidedExercises())[0]).toEqual(stored);
    expect(await api.guidedExerciseHistory(stored.id)).toHaveLength(2);
    await user.click(screen.getByRole('button', { name: 'Settings' }));
    await screen.findByRole('heading', { name: 'Settings' });
  });

  it('keeps the voluntary acceptance framing and every exit available in Gentle view', async () => {
    const api = createTestApi(), user = userEvent.setup();
    await api.setPreferences({ ...await api.getPreferences(), gentle: true });
    render(<App api={api} initialView="cbt" />);
    await start(user, 2);
    await user.click(screen.getByRole('button', { name: 'Next' }));
    expect(screen.getByText(/does not mean agreeing with a thought or accepting harm/)).toBeVisible();
    for (const label of ['Skip', 'Pause', 'Return to Journal']) expect(screen.getByRole('button', { name: label })).toBeVisible();
    expect(screen.queryByRole('spinbutton')).not.toBeInTheDocument();
    expect(await api.cbtActionPlans()).toEqual([]);
    await user.click(screen.getByRole('button', { name: 'Return to Journal' }));
    await screen.findByRole('heading', { name: /Morning journal/ });
    expect((await api.guidedExercises())[0].status).toBe('paused');
  });
});
