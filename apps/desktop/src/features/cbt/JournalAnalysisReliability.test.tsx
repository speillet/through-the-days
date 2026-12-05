import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import type { CbtAnalysisResult, CbtApproach, CbtSourceManifest } from '../../api/practice-types';
import { newDraft } from '../../domain/entry';
import { installBackgroundFlush } from '../../state/exit';
import { hasPending } from '../../state/flush';
import { createTestApi, renderWithProviders } from '../../test/render';
import { JournalAnalysis } from './JournalAnalysis';

const DATE = '2026-11-22';
const WRITING = 'I put the fictional draft aside.';
// Deliberate multilingual synthetic authored text; it must remain untranslated.
const TARGET = 'Mon propre point de départ fictif.';

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((answer, fail) => { resolve = answer; reject = fail; });
  return { promise, resolve, reject };
}

async function setup(approach: CbtApproach = 'both') {
  const api = createTestApi(), user = userEvent.setup();
  const draft = newDraft(DATE, 'morning', 'Europe/Paris');
  draft.document = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: WRITING }] }] };
  const entry = await api.saveEntry(draft);
  vi.spyOn(api, 'cbtAnalysisStatus').mockImplementation(async (requested = 'cbt') => ({
    enabled: true, ready: true, approach: requested, model: 'synthetic-model',
    promptVersion: 'synthetic-prompt', schemaVersion: 'synthetic-schema',
  }));
  const prepare = vi.spyOn(api, 'prepareCbtJournalAnalysis').mockImplementation(async (model, selections, requested = 'cbt') => ({
    id: 'synthetic-analysis', model, approach: requested, manifest: await api.cbtSourceManifest(selections),
  }));
  const result: CbtAnalysisResult = {
    id: 'synthetic-analysis', model: 'synthetic-model', approach,
    promptVersion: 'synthetic-prompt', schemaVersion: 'synthetic-schema', acuteSupport: false, stance: 'explore',
    hypotheses: [{ kind: 'avoidance', recurring: false,
      evidence: [{ source: 'source-1', quote: WRITING }], qualifying: [],
      cycle: { situation: null, thought: null, feeling: null, response: null, shortTerm: null, longerTerm: null },
      exercises: approach === 'cbt' ? ['smallAction'] : ['actDefusion'],
    }],
  };
  const send = vi.spyOn(api, 'sendCbtJournalAnalysis').mockResolvedValue(result);
  const accept = vi.spyOn(api, 'acceptCbtJournalAnalysis');
  const manual = vi.spyOn(api, 'createCbtPractice');
  const cancel = vi.spyOn(api, 'cancelCbtJournalAnalysis');
  const onCreated = vi.fn();
  let rendering!: ReturnType<typeof renderWithProviders>;
  await act(async () => {
    rendering = renderWithProviders(<JournalAnalysis date={DATE} entryId={entry.id} onCreated={onCreated} onManual={vi.fn()} />, { api });
  });
  await waitFor(() => expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeEnabled());
  if (approach !== 'cbt') await user.selectOptions(screen.getByRole('combobox', { name: 'Requested approach' }), approach);
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await screen.findByRole('button', { name: 'Send selected journal text' });
  const manifest = await api.cbtSourceManifest([{ entryId: entry.id, revision: entry.revision, field: 'writing' }]);
  async function choose() {
    await user.click(screen.getByRole('button', { name: 'Send selected journal text' }));
    await user.click(await screen.findByRole('button', { name: 'Choose this hypothesis' }));
    const target = screen.getByRole('textbox', { name: 'My reflection target' });
    fireEvent.change(target, { target: { value: TARGET } });
    return target as HTMLTextAreaElement;
  }
  return { api, user, entry, manifest, choose, send, prepare, accept, manual, cancel, onCreated, result, rendering };
}

it('keeps an unchanged preview visible during a delayed focus check without sending', async () => {
  const { api, user, manifest, send } = await setup();
  const check = deferred<CbtSourceManifest>();
  vi.spyOn(api, 'cbtSourceManifest').mockReturnValueOnce(check.promise);
  const button = screen.getByRole('button', { name: 'Send selected journal text' });
  button.focus();
  fireEvent.focus(window);
  expect(screen.getByText(WRITING)).toBeVisible();
  expect(button).toHaveFocus();
  expect(button).toHaveAttribute('aria-disabled', 'true');
  await user.click(button);
  expect(send).not.toHaveBeenCalled();
  await act(async () => { check.resolve(manifest); });
  expect(button).not.toHaveAttribute('aria-disabled');
  expect(button).toHaveFocus();
  expect(send).not.toHaveBeenCalled();
});

it('preserves the focused authored target and selection across unchanged result checks', async () => {
  const { api, user, manifest, choose, send, accept } = await setup();
  const target = await choose();
  const uninstall = installBackgroundFlush();
  const visibility = vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('hidden');
  try {
    fireEvent.blur(window);
    fireEvent(document, new Event('visibilitychange'));
    await act(async () => {});
    expect(hasPending()).toBe(true);
    expect(screen.queryByText(/before leaving/)).not.toBeInTheDocument();
    expect(target).toHaveValue(TARGET);
  } finally {
    visibility.mockRestore();
    uninstall();
  }
  const check = deferred<CbtSourceManifest>();
  vi.spyOn(api, 'cbtSourceManifest').mockReturnValueOnce(check.promise);
  target.focus();
  target.setSelectionRange(3, 11, 'backward');
  fireEvent.focus(window);
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toBe(target);
  expect(target).toBeVisible();
  expect(target).toHaveFocus();
  expect([target.selectionStart, target.selectionEnd, target.selectionDirection]).toEqual([3, 11, 'backward']);
  const save = screen.getByRole('button', { name: 'Save practice path' });
  expect(save).toHaveAttribute('aria-disabled', 'true');
  await user.click(save);
  expect(accept).not.toHaveBeenCalled();
  target.focus();
  await act(async () => { check.resolve(manifest); });
  expect(save).not.toHaveAttribute('aria-disabled');
  expect(target).toHaveFocus();
  expect([target.selectionStart, target.selectionEnd, target.selectionDirection]).toEqual([3, 11, 'backward']);
  expect(target).toHaveValue(TARGET);
  expect(send).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: 'Discard analysis' }));
});

it.each(['actValuesAction', 'problemSolving'] as const)(
  'preserves and exposes the chosen %s and attempt date for manual saving after source invalidation',
  async (exercise) => {
    const { api, user, entry, choose, send, accept, manual, onCreated } = await setup();
    const target = await choose();
    await user.selectOptions(screen.getByRole('combobox', { name: 'Chosen exercise' }), exercise);
    fireEvent.change(screen.getByLabelText('First attempt date'), { target: { value: '2026-11-25' } });
    await api.saveEntry({ ...entry, includeInInsights: false });
    fireEvent(window, new Event('journal-changed'));
    await screen.findByRole('button', { name: 'Save as a manual practice path' });
    expect(screen.getByRole('textbox', { name: 'My reflection target' })).toBe(target);
    expect(target).toHaveValue(TARGET);
    expect(screen.getByRole('combobox', { name: 'Chosen exercise' })).toHaveValue(exercise);
    expect(screen.getByLabelText('First attempt date')).toHaveValue('2026-11-25');
    expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
    const date = '2026-11-26';
    fireEvent.change(screen.getByLabelText('First attempt date'), { target: { value: date } });
    await user.click(screen.getByRole('button', { name: 'Save as a manual practice path' }));
    await waitFor(() => expect(onCreated).toHaveBeenCalledTimes(1));
    expect(manual).toHaveBeenCalledExactlyOnceWith({ operationId: expect.any(String), target: TARGET, exercise, date });
    expect(accept).not.toHaveBeenCalled();
    const [practice] = await api.cbtPractices();
    expect(practice).toMatchObject({ target: TARGET, targetOrigin: 'person', analysis: null, exercise });
    const [attempt] = await api.cbtPracticeAttempts(practice.id);
    if (exercise === 'actValuesAction') expect(attempt.guided?.templateId).toBe('act.values-action.v1');
    else expect(attempt.plan?.kind).toBe('problemSolving');
    expect((attempt.guided ?? attempt.plan)?.date).toBe(date);
    expect(send).toHaveBeenCalledTimes(1);
  },
);

it('leaves a citation open and focused throughout an unchanged focus check', async () => {
  const { api, user, manifest, choose, send } = await setup();
  await choose();
  await user.click(screen.getByRole('button', { name: `${DATE} · Morning · Writing` }));
  const dialog = screen.getByRole('dialog', { name: 'Selected journal input' });
  const back = within(dialog).getByRole('button', { name: 'Back to analysis' });
  expect(back).toHaveFocus();
  const check = deferred<CbtSourceManifest>();
  vi.spyOn(api, 'cbtSourceManifest').mockReturnValueOnce(check.promise);
  fireEvent.focus(window);
  expect(screen.getByRole('dialog', { name: 'Selected journal input' })).toBe(dialog);
  expect(dialog).toBeVisible();
  expect(back).toHaveFocus();
  await act(async () => { check.resolve(manifest); });
  expect(back).toHaveFocus();
  await user.click(back);
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(TARGET);
  expect(send).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: 'Discard analysis' }));
});

it('protects an edited target, result and chosen exercise/date before changing approach', async () => {
  const { user, choose, send, prepare, cancel } = await setup();
  await choose();
  await user.selectOptions(screen.getByRole('combobox', { name: 'Chosen exercise' }), 'actValuesAction');
  fireEvent.change(screen.getByLabelText('First attempt date'), { target: { value: '2026-11-25' } });
  const cancellationCount = cancel.mock.calls.length;
  await user.selectOptions(screen.getByRole('combobox', { name: 'Requested approach' }), 'cbt');
  expect(screen.getByRole('combobox', { name: 'Requested approach' })).toHaveValue('both');
  expect(screen.getByRole('heading', { name: 'Possible connection 1' })).toBeVisible();
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(TARGET);
  expect(screen.getByRole('combobox', { name: 'Chosen exercise' })).toHaveValue('actValuesAction');
  expect(screen.getByLabelText('First attempt date')).toHaveValue('2026-11-25');
  expect(screen.getByText(/before changing the requested approach/)).toBeVisible();
  expect(prepare).toHaveBeenCalledTimes(1);
  expect(send).toHaveBeenCalledTimes(1);
  expect(cancel).toHaveBeenCalledTimes(cancellationCount);
  await user.click(screen.getByRole('button', { name: 'Discard analysis' }));
});

it('hides revoked source evidence immediately while keeping the authored target focused and rejects an older check', async () => {
  const { api, user, entry, manifest, choose, send } = await setup();
  const target = await choose();
  const oldCheck = deferred<CbtSourceManifest>(), revokedCheck = deferred<CbtSourceManifest>();
  vi.spyOn(api, 'cbtSourceManifest')
    .mockReturnValueOnce(oldCheck.promise)
    .mockReturnValueOnce(revokedCheck.promise);
  target.focus();
  target.setSelectionRange(2, 8);
  fireEvent.focus(window);
  await api.saveEntry({ ...entry, includeInInsights: false });
  fireEvent(window, new Event('journal-changed'));
  expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
  expect(screen.getByText(WRITING)).not.toBeVisible();
  expect(target).toBeVisible();
  expect(target).toHaveFocus();
  expect([target.selectionStart, target.selectionEnd]).toEqual([2, 8]);
  expect(screen.getByRole('button', { name: 'Save practice path' })).toHaveAttribute('aria-disabled', 'true');
  await act(async () => { oldCheck.resolve(manifest); });
  expect(screen.getByText(WRITING)).not.toBeVisible();
  expect(screen.getByRole('button', { name: 'Save practice path' })).toHaveAttribute('aria-disabled', 'true');
  await act(async () => { revokedCheck.reject({ code: 'conflict', message: 'Synthetic source is no longer eligible.' }); });
  await screen.findByRole('button', { name: 'Save as a manual practice path' });
  expect(screen.queryByText(WRITING)).not.toBeInTheDocument();
  expect(target).toHaveValue(TARGET);
  expect(target).toHaveFocus();
  expect([target.selectionStart, target.selectionEnd]).toEqual([2, 8]);
  expect(send).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole('button', { name: 'Discard edited target' }));
});

it('closes a revoked citation promptly and cannot reopen it from an older focus check', async () => {
  const { api, user, entry, manifest, choose } = await setup();
  await choose();
  await user.click(screen.getByRole('button', { name: `${DATE} · Morning · Writing` }));
  expect(screen.getByRole('dialog', { name: 'Selected journal input' })).toBeVisible();
  const oldCheck = deferred<CbtSourceManifest>(), revokedCheck = deferred<CbtSourceManifest>();
  vi.spyOn(api, 'cbtSourceManifest')
    .mockReturnValueOnce(oldCheck.promise)
    .mockReturnValueOnce(revokedCheck.promise);
  fireEvent.focus(window);
  await api.trashEntry(entry.id, entry.revision);
  fireEvent(window, new Event('journal-changed'));
  expect(screen.queryByRole('dialog', { name: 'Selected journal input' })).not.toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toHaveValue(TARGET);
  await act(async () => { oldCheck.resolve(manifest); });
  expect(screen.queryByRole('dialog', { name: 'Selected journal input' })).not.toBeInTheDocument();
  await act(async () => { revokedCheck.reject({ code: 'conflict', message: 'Synthetic source is trashed.' }); });
  await screen.findByRole('button', { name: 'Save as a manual practice path' });
  expect(screen.queryByText(WRITING)).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Discard edited target' }));
});

it('never revives a result returned after a source changed during the request', async () => {
  const { api, user, entry, result, send, accept } = await setup();
  const response = deferred<CbtAnalysisResult>();
  send.mockReturnValueOnce(response.promise);
  await user.click(screen.getByRole('button', { name: 'Send selected journal text' }));
  await api.saveEntry({ ...entry, document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'A new fictional source.' }] }] } });
  fireEvent(window, new Event('journal-changed'));
  await screen.findByRole('button', { name: 'Preview journal analysis' });
  await act(async () => { response.resolve(result); });
  expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
  expect(screen.queryByText(WRITING)).not.toBeInTheDocument();
  expect(accept).not.toHaveBeenCalled();
  expect(await api.cbtPractices()).toEqual([]);
  expect(send).toHaveBeenCalledTimes(1);
});

// The parent follows Today across midnight; an open analysis keeps its original context.
it('keeps an edited analysis mounted when the parent reports the next journal day', async () => {
  const { entry, user, choose, send, prepare, onCreated, rendering } = await setup();
  const target = await choose();
  await user.selectOptions(screen.getByRole('combobox', { name: 'Chosen exercise' }), 'actValuesAction');
  fireEvent.change(screen.getByLabelText('First attempt date'), { target: { value: '2026-11-25' } });
  target.focus();
  target.setSelectionRange(3, 11, 'backward');
  rendering.rerender(<JournalAnalysis date="2026-11-23" entryId={entry.id} onCreated={onCreated} onManual={vi.fn()} />);
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toBe(target);
  expect(target).toHaveValue(TARGET);
  expect(target).toHaveFocus();
  expect([target.selectionStart, target.selectionEnd, target.selectionDirection]).toEqual([3, 11, 'backward']);
  expect(screen.getByRole('heading', { name: 'Possible connection 1' })).toBeVisible();
  expect(screen.getByRole('combobox', { name: 'Requested approach' })).toHaveValue('both');
  expect(screen.getByRole('combobox', { name: 'Chosen exercise' })).toHaveValue('actValuesAction');
  expect(screen.getByLabelText('First attempt date')).toHaveValue('2026-11-25');
  expect(hasPending()).toBe(true);
  expect(send).toHaveBeenCalledOnce();
  expect(prepare).toHaveBeenCalledOnce();
  expect(onCreated).not.toHaveBeenCalled();
});

it('keeps the authored target when a source context changes without remounting the screen', async () => {
  const { user, choose, send, prepare, onCreated, rendering } = await setup();
  const target = await choose();
  await user.selectOptions(screen.getByRole('combobox', { name: 'Chosen exercise' }), 'actValuesAction');
  fireEvent.change(screen.getByLabelText('First attempt date'), { target: { value: '2026-11-25' } });
  rendering.rerender(<JournalAnalysis date={DATE} onCreated={onCreated} onManual={vi.fn()} />);
  await screen.findByRole('button', { name: 'Save as a manual practice path' });
  expect(screen.getByRole('textbox', { name: 'My reflection target' })).toBe(target);
  expect(target).toHaveValue(TARGET);
  expect(screen.getByRole('combobox', { name: 'Chosen exercise' })).toHaveValue('actValuesAction');
  expect(screen.getByLabelText('First attempt date')).toHaveValue('2026-11-25');
  expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
  expect(hasPending()).toBe(true);
  expect(send).toHaveBeenCalledOnce();
  expect(prepare).toHaveBeenCalledOnce();
});
