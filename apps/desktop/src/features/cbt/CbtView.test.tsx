import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import { App } from '../../App';
import { createMemoryStorage } from '../../api/memory';
import { createTestApi } from '../../test/render';

it('pauses and reopens the same thought record at its saved stage without changing the journal', async () => {
  const storage = createMemoryStorage();
  const api = createTestApi({ storage });
  const user = userEvent.setup();
  const first = render(<App api={api} initialView="cbt" />);
  await screen.findByRole('heading', { name: 'CBT & ACT Exercises' });
  await user.click(screen.getByRole('button', { name: 'New thought record' }));
  await screen.findByRole('heading', { name: 'What happened, and when and where?' });
  // Multilingual fixture: synthetic text is preserved in its original language.
  fireEvent.change(screen.getByRole('textbox', { name: 'Your answer' }), { target: { value: 'Une situation fictive. 日本語' } });
  await user.click(screen.getByRole('button', { name: 'Next' }));
  await screen.findByRole('heading', { name: /What emotions did you notice/ });
  fireEvent.change(screen.getByRole('textbox', { name: 'Your answer' }), { target: { value: 'Worried, and a little curious.' } });
  await user.click(screen.getByRole('button', { name: 'Pause' }));
  await screen.findByRole('button', { name: 'Resume thought record' });
  const id = (await api.cbtSessions())[0].id;
  first.unmount();
  const reopened = createTestApi({ storage });
  render(<App api={reopened} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Resume thought record' }));
  await waitFor(() => expect(screen.getByRole('textbox', { name: 'Your answer' })).toHaveValue('Worried, and a little curious.'));
  await user.click(screen.getByRole('button', { name: 'Previous' }));
  // Multilingual fixture: synthetic text is preserved in its original language.
  await waitFor(() => expect(screen.getByRole('textbox', { name: 'Your answer' })).toHaveValue('Une situation fictive. 日本語'));
  expect((await reopened.cbtSessions())[0].id).toBe(id);
  expect(await reopened.listEntries()).toEqual([]);
});

it('keeps an unsaved answer visible when saving fails before a step or another view', async () => {
  const api = createTestApi();
  const user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New thought record' }));
  await screen.findByRole('textbox', { name: 'Your answer' });
  const save = api.saveCbtSession;
  vi.spyOn(api, 'saveCbtSession').mockRejectedValue({ code: 'storage', message: 'Synthetic storage failure.' });
  fireEvent.change(screen.getByRole('textbox', { name: 'Your answer' }), { target: { value: 'A fictional answer still waiting to be saved.' } });
  await user.click(screen.getByRole('button', { name: 'Next' }));
  await screen.findByText(/Synthetic storage failure/);
  expect(screen.getByRole('heading', { name: 'What happened, and when and where?' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  expect(screen.getByRole('textbox', { name: 'Your answer' })).toHaveValue('A fictional answer still waiting to be saved.');
  vi.mocked(api.saveCbtSession).mockImplementation(save);
  await user.click(screen.getByRole('button', { name: 'Retry saving' }));
  await screen.findByText('Saved', { exact: true });
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  await screen.findByRole('heading', { name: 'Settings' });
  expect((await api.cbtSessions())[0].answers[0].text).toBe('A fictional answer still waiting to be saved.');
});

it('reviews a problem-solving action later without turning Not yet into failure', async () => {
  const storage = createMemoryStorage();
  const api = createTestApi({ storage });
  const user = userEvent.setup();
  const view = render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New small action' }));
  await user.selectOptions(await screen.findByLabelText('Kind of plan'), 'problemSolving');
  fireEvent.change(screen.getByLabelText('What is the specific problem?'), { target: { value: 'A fictional report is difficult to start.' } });
  fireEvent.change(screen.getByLabelText('What can you influence?'), { target: { value: 'The first five minutes.' } });
  fireEvent.change(screen.getByLabelText('What is outside your control?'), { target: { value: 'Other people’s reactions.' } });
  fireEvent.change(screen.getByLabelText('Possible option 1'), { target: { value: 'Write an outline.' } });
  fireEvent.change(screen.getByLabelText('Possible option 2'), { target: { value: 'Gather one source.' } });
  fireEvent.change(screen.getByLabelText('What small step would you like to try?'), { target: { value: 'Write two outline points.' } });
  await user.click(screen.getByRole('button', { name: 'Save and return to exercises' }));
  await screen.findByText('Not reviewed', { exact: false });
  expect((await api.cbtActionPlans())[0].outcome).toBeNull();
  view.unmount();
  const later = createTestApi({ storage, now: () => new Date('2026-11-24T09:00:00Z') });
  render(<App api={later} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Small actions' }));
  await user.click(screen.getByRole('button', { name: 'Review small action' }));
  await user.selectOptions(screen.getByLabelText('What happened?'), 'notYet');
  fireEvent.change(screen.getByLabelText('What would you like to remember or try differently?'), { target: { value: 'Try one outline point tomorrow.' } });
  await user.click(screen.getByRole('button', { name: 'Save and return to exercises' }));
  await screen.findByText(/Not yet/);
  const saved = (await later.cbtActionPlans())[0];
  expect(saved.outcome).toBe('notYet');
  expect(saved.options).toEqual(['Write an outline.', 'Gather one source.', '']);
  expect(saved.outcomeAt).toBe(Math.floor(new Date('2026-11-24T09:00:00Z').getTime() / 1000));
});

it('requires fresh exact consent and keeps AI prompts separate until explicitly saved', async () => {
  const storage = createMemoryStorage();
  const api = createTestApi({ storage });
  vi.spyOn(api, 'openaiStatus').mockResolvedValue({ provider: 'openai', keySaved: true, check: 'accepted', models: [{ id: 'synthetic-small-model', name: 'Synthetic model' }], selectedModel: 'synthetic-small-model', modelUnavailable: false, ready: true });
  // Multilingual fixture: synthetic text is preserved in its original language.
  const request = vi.spyOn(api, 'requestCbtSuggestions').mockResolvedValue({ support: false, suggestions: [{ kind: 'context', text: 'What detail would help?', sourceQuote: '日本語' }], model: 'synthetic-small-model', promptVersion: 'synthetic-prompt' });
  const user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New thought record' }));
  const input = await screen.findByRole('textbox', { name: 'Your answer' });
  // Multilingual fixture: synthetic text is preserved in its original language.
  fireEvent.change(input, { target: { value: 'A fictional situation. 日本語' } });
  await user.click(await screen.findByRole('button', { name: 'Preview AI reflection' }));
  const dialog = await screen.findByRole('dialog', { name: 'Send this answer to OpenAI?' });
  // Multilingual fixture: synthetic text is preserved in its original language.
  expect(dialog).toHaveTextContent('A fictional situation. 日本語');
  expect(dialog).toHaveTextContent('synthetic-small-model');
  expect(dialog).toHaveTextContent('Stage: 1');
  await user.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(request).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Preview AI reflection' }));
  await user.click(screen.getByRole('button', { name: 'Send this answer' }));
  await screen.findByText('What detail would help?');
  // Multilingual fixture: synthetic text is preserved in its original language.
  expect(request).toHaveBeenCalledExactlyOnceWith({ model: 'synthetic-small-model', reflectionId: (await api.cbtSessions())[0].id, step: 0, text: 'A fictional situation. 日本語' });
  expect((await api.cbtSessions())[0].retainedPrompts).toEqual([]);
  await user.click(screen.getByRole('button', { name: 'Save this AI prompt' }));
  await user.click(screen.getByRole('button', { name: 'Pause' }));
  await screen.findByRole('button', { name: 'Resume thought record' });
  const saved = (await api.cbtSessions())[0];
  // Multilingual fixture: synthetic text is preserved in its original language.
  expect(saved.answers[0].text).toBe('A fictional situation. 日本語');
  // Multilingual fixture: synthetic text is preserved in its original language.
  expect(saved.retainedPrompts[0]).toMatchObject({ text: 'What detail would help?', sourceQuote: '日本語', model: 'synthetic-small-model' });
  expect(await api.listEntries()).toEqual([]);
});

it('offers a due opt-in reminder once at a check-in and Skip records no outcome', async () => {
  const storage = createMemoryStorage();
  const api = createTestApi({ storage });
  const { newActionPlan } = await import('../../domain/cbt');
  await api.saveCbtActionPlan({ ...newActionPlan('2026-11-21', 'activation', 'Europe/Paris'), step: 'A fictional five-minute walk.', reviewLocalTime: '2026-11-21T09:00', reminderEnabled: true });
  const user = userEvent.setup();
  // Settle startup's immediate reads and React commits rather than spending the
  // query's one-second polling budget on whole-App startup on a busy runner.
  let first!: ReturnType<typeof render>;
  await act(async () => { first = render(<App api={api} />); });
  expect(screen.getByRole('heading', { name: 'Did you try that small step?' })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Skip review' }));
  expect((await api.cbtActionPlans())[0].outcome).toBeNull();
  expect((await api.cbtActionPlans())[0].reminderConsumedAt).not.toBeNull();
  first.unmount();
  await act(async () => { render(<App api={createTestApi({ storage })} />); });
  expect(screen.getByRole('heading', { name: /Morning journal/ })).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'Did you try that small step?' })).not.toBeInTheDocument();
});

it('Gentle view hides numeric intensities without deleting saved values', async () => {
  const api = createTestApi();
  const { newThoughtRecord } = await import('../../domain/cbt');
  const initial = newThoughtRecord('2026-11-22');
  initial.step = 1; initial.answers[1] = { text: 'A fictional feeling.', intensity: 7, nextStep: '' };
  await api.saveCbtSession(initial);
  await api.setPreferences({ ...(await api.getPreferences()), gentle: true });
  const user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Resume thought record' }));
  await screen.findByRole('heading', { name: 'What emotions did you notice?' });
  expect(screen.queryByRole('combobox', { name: /Emotion intensity/ })).not.toBeInTheDocument();
  expect((await api.cbtSessions())[0].answers[1].intensity).toBe(7);
});

it('cancels an in-flight AI reflection when the answer changes and ignores a late response', async () => {
  const api = createTestApi();
  vi.spyOn(api, 'openaiStatus').mockResolvedValue({ provider: 'openai', keySaved: true, check: 'accepted', models: [{ id: 'synthetic-small-model', name: 'Synthetic model' }], selectedModel: 'synthetic-small-model', modelUnavailable: false, ready: true });
  let resolve!: (value: Awaited<ReturnType<typeof api.requestCbtSuggestions>>) => void;
  const request = vi.spyOn(api, 'requestCbtSuggestions').mockImplementation(() => new Promise((done) => { resolve = done; }));
  const cancel = vi.spyOn(api, 'cancelOpenaiRequest');
  const user = userEvent.setup();
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New thought record' }));
  const input = await screen.findByRole('textbox', { name: 'Your answer' });
  fireEvent.change(input, { target: { value: 'Original fictional answer.' } });
  await user.click(await screen.findByRole('button', { name: 'Preview AI reflection' }));
  await user.click(screen.getByRole('button', { name: 'Send this answer' }));
  await waitFor(() => expect(request).toHaveBeenCalledOnce());
  cancel.mockClear();
  fireEvent.change(input, { target: { value: 'A different fictional answer.' } });
  await waitFor(() => expect(cancel).toHaveBeenCalled());
  resolve({ support: false, model: 'synthetic-small-model', promptVersion: 'synthetic', suggestions: [{ kind: 'context', text: 'A stale prompt that must not appear.', sourceQuote: 'Original' }] });
  await user.click(screen.getByRole('button', { name: 'Pause' }));
  await screen.findByRole('button', { name: 'Resume thought record' });
  expect(screen.queryByText('A stale prompt that must not appear.')).not.toBeInTheDocument();
  expect((await api.cbtSessions())[0].answers[0].text).toBe('A different fictional answer.');
  expect((await api.cbtSessions())[0].retainedPrompts).toEqual([]);
});
