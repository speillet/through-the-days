import { act, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import type { CbtAnalysisResult, CbtApproach } from '../../api/practice-types';
import { newDraft } from '../../domain/entry';
import { createTestApi, renderWithProviders } from '../../test/render';
import { JournalAnalysis } from './JournalAnalysis';

const DATE = '2026-11-22';
// Deliberate multilingual synthetic fixture; selected writing is never translated.
const WRITING = 'Fictional journal: une pensée revient quand je regarde le brouillon.';

async function setup(available = true) {
  const api = createTestApi();
  const entry = await api.saveEntry({ ...newDraft(DATE, 'morning', 'Europe/Paris'),
    document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: WRITING }] }] },
    reflection: { ...newDraft(DATE, 'morning', 'Europe/Paris').reflection, difficulty: 'An unselected fictional detail.' },
  });
  const status = vi.spyOn(api, 'cbtAnalysisStatus').mockImplementation(async (approach = 'cbt') => ({
    enabled: true, ready: available || approach === 'cbt', approach,
    model: 'synthetic-model', promptVersion: `synthetic-${approach}`, schemaVersion: 'synthetic-schema',
  }));
  let approved: CbtApproach = 'cbt';
  const prepare = vi.spyOn(api, 'prepareCbtJournalAnalysis').mockImplementation(async (model, sources, approach = 'cbt') => {
    approved = approach;
    return { id: `synthetic-${approach}`, model, approach, manifest: await api.cbtSourceManifest(sources) };
  });
  const result = (): CbtAnalysisResult => ({
    id: `synthetic-${approved}`, model: 'synthetic-model', approach: approved,
    promptVersion: `synthetic-${approved}`, schemaVersion: 'synthetic-schema', acuteSupport: false, stance: 'explore',
    hypotheses: [{ kind: 'actExperience', recurring: false,
      evidence: [{ source: 'source-1', quote: WRITING }], qualifying: [],
      cycle: { situation: null, thought: { source: 'source-1', quote: WRITING }, feeling: null, response: null, shortTerm: null, longerTerm: null },
      exercises: approved === 'cbt' ? ['thoughtRecord'] : ['actDefusion', 'actAcceptance'],
    }],
  });
  const send = vi.spyOn(api, 'sendCbtJournalAnalysis').mockImplementation(async () => result());
  const accept = vi.spyOn(api, 'acceptCbtJournalAnalysis');
  const cancel = vi.spyOn(api, 'cancelCbtJournalAnalysis');
  const onCreated = vi.fn(), onManual = vi.fn(), user = userEvent.setup();
  await act(async () => { renderWithProviders(<JournalAnalysis date={DATE} entryId={entry.id} onCreated={onCreated} onManual={onManual} />, { api }); });
  await waitFor(() => expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeEnabled());
  return { api, entry, user, status, prepare, send, accept, cancel, onCreated, onManual, result };
}

it('defaults to CBT and binds exact ACT/Both consent to the same selected saved inputs', async () => {
  const { user, entry, api, prepare, send, accept, onCreated } = await setup();
  const approach = screen.getByRole('combobox', { name: 'Requested approach' });
  expect(approach).toHaveValue('cbt');
  expect(prepare).not.toHaveBeenCalled();
  expect(send).not.toHaveBeenCalled();
  await user.selectOptions(approach, 'act');
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await screen.findByRole('button', { name: 'Send selected journal text' });
  expect(prepare).toHaveBeenLastCalledWith('synthetic-model', [{ entryId: entry.id, revision: entry.revision, field: 'writing' }], 'act');
  expect(screen.getByText('ACT · OpenAI · synthetic-model')).toBeVisible();
  expect(screen.getByText(WRITING)).toBeVisible();
  expect(screen.queryByText('An unselected fictional detail.')).not.toBeInTheDocument();
  await user.selectOptions(approach, 'both');
  expect(screen.queryByRole('button', { name: 'Send selected journal text' })).not.toBeInTheDocument();
  expect(send).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await screen.findByRole('button', { name: 'Send selected journal text' });
  expect(screen.getByText('CBT and ACT · OpenAI · synthetic-model')).toBeVisible();
  await user.click(screen.getByRole('button', { name: 'Send selected journal text' }));
  await screen.findByRole('heading', { name: 'Possible connection 1' });
  expect(send).toHaveBeenCalledExactlyOnceWith('synthetic-both');
  expect(screen.getByText('Requested approach: CBT and ACT')).toBeVisible();
  expect(accept).not.toHaveBeenCalled();
  expect(onCreated).not.toHaveBeenCalled();
  expect(await api.cbtPractices()).toEqual([]);
  expect(await api.guidedExercises()).toEqual([]);
});

it('keeps offline ACT access available when that model has no ACT gate', async () => {
  const { user, api, onManual, prepare, send } = await setup(false);
  await user.selectOptions(screen.getByRole('combobox', { name: 'Requested approach' }), 'act');
  await waitFor(() => expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeDisabled());
  await user.click(screen.getByRole('button', { name: 'Browse manual ACT exercises' }));
  expect(onManual).toHaveBeenCalledExactlyOnceWith('act');
  expect(prepare).not.toHaveBeenCalled();
  expect(send).not.toHaveBeenCalled();
  expect(await api.guidedExercises()).toEqual([]);
});

it.each(['wrong approach', 'too many exercises'] as const)('rejects %s before displaying or accepting generated material', async (invalid) => {
  const { user, send, result, accept, onCreated } = await setup();
  await user.selectOptions(screen.getByRole('combobox', { name: 'Requested approach' }), 'act');
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await screen.findByRole('button', { name: 'Send selected journal text' });
  send.mockImplementation(async () => {
    const response = result();
    if (invalid === 'wrong approach') response.approach = 'cbt';
    else response.hypotheses[0].exercises.push('actValuesAction');
    return response;
  });
  await user.click(screen.getByRole('button', { name: 'Send selected journal text' }));
  await screen.findByText('The analysis did not match the requested approach. Your journal has not changed.');
  expect(screen.queryByRole('heading', { name: 'Possible connection 1' })).not.toBeInTheDocument();
  expect(accept).not.toHaveBeenCalled();
  expect(onCreated).not.toHaveBeenCalled();
});

it('remembers an explored approach across switches without sending again or clearing the source selection', async () => {
  const { user, send } = await setup();
  const approach = screen.getByRole('combobox', { name: 'Requested approach' });
  await user.selectOptions(approach, 'act');
  await user.click(screen.getByRole('button', { name: 'Preview journal analysis' }));
  await user.click(await screen.findByRole('button', { name: 'Send selected journal text' }));
  await user.click(await screen.findByRole('button', { name: 'Discard analysis' }));
  await user.selectOptions(approach, 'cbt');
  await waitFor(() => expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeEnabled());
  await user.selectOptions(approach, 'act');
  await screen.findByText(/These inputs have already been explored here/);
  expect(screen.getByRole('button', { name: 'Preview journal analysis' })).toBeDisabled();
  expect(screen.getByRole('checkbox', { checked: true })).toBeChecked();
  expect(send).toHaveBeenCalledTimes(1);
});
