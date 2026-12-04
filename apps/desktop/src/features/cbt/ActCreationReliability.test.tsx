import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { App } from '../../App';
import { ACT_TEMPLATES } from '../../domain/guided';
import { createTestApi } from '../../test/render';

async function loseFirstCreationReply() {
  const api = createTestApi(), user = userEvent.setup();
  const save = api.saveGuidedExercise;
  vi.spyOn(api, 'saveGuidedExercise').mockImplementationOnce(async (record) => {
    await save(record);
    throw { code: 'storage', message: 'Synthetic lost reflection creation acknowledgement.' };
  });
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New ACT reflection' }));
  const catalogue = screen.getByRole('region', { name: 'Manual ACT exercises' });
  await user.click(within(catalogue).getByRole('button', { name: `Preview ${ACT_TEMPLATES[0].title}` }));
  await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
  await screen.findByText('Synthetic lost reflection creation acknowledgement.');
  const stored = await api.guidedExercises();
  expect(stored).toHaveLength(1);
  expect(screen.queryByRole('region', { name: 'ACT reflection' })).not.toBeInTheDocument();
  return { api, user, catalogue, first: stored[0] };
}

describe('manual ACT reflection creation reliability', () => {
  it('retries a committed creation after its lost acknowledgement without a second reflection or history', async () => {
    const { api, user, catalogue, first } = await loseFirstCreationReply();
    await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
    await screen.findByRole('region', { name: 'ACT reflection' });
    expect(await api.guidedExercises()).toEqual([first]);
    expect(await api.guidedExerciseHistory(first.id)).toEqual([first]);
  });

  it('starts a new reflection for a separate confirmation after the earlier creation is acknowledged', async () => {
    const { api, user, catalogue, first } = await loseFirstCreationReply();
    await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
    await screen.findByRole('region', { name: 'ACT reflection' });
    await user.click(screen.getByRole('button', { name: 'Pause' }));
    const reopened = await screen.findByRole('region', { name: 'Manual ACT exercises' });
    await user.click(within(reopened).getByRole('button', { name: `Preview ${ACT_TEMPLATES[0].title}` }));
    await user.click(within(reopened).getByRole('button', { name: 'Start ACT reflection' }));
    await screen.findByRole('region', { name: 'ACT reflection' });
    const records = await api.guidedExercises();
    expect(records).toHaveLength(2);
    expect(records.some((record) => record.id === first.id)).toBe(true);
    expect(records.find((record) => record.id !== first.id)).toMatchObject({ templateId: first.templateId, date: first.date, status: 'inProgress', revision: 1 });
  });

  it.each(['date', 'template'] as const)('creates a separate reflection when the person explicitly changes the %s after an uncertain creation', async (changed) => {
    const { api, user, catalogue, first } = await loseFirstCreationReply();
    if (changed === 'date') {
      fireEvent.change(within(catalogue).getByLabelText('Reflection date'), { target: { value: '2026-11-23' } });
    } else {
      await user.click(within(catalogue).getByRole('button', { name: `Preview ${ACT_TEMPLATES[1].title}` }));
    }
    await user.click(within(catalogue).getByRole('button', { name: 'Start ACT reflection' }));
    await screen.findByRole('region', { name: 'ACT reflection' });
    const records = await api.guidedExercises();
    expect(records).toHaveLength(2);
    expect(records.find((record) => record.id === first.id)).toEqual(first);
    expect(records.find((record) => record.id !== first.id)).toMatchObject({
      date: changed === 'date' ? '2026-11-23' : first.date,
      templateId: changed === 'template' ? ACT_TEMPLATES[1].id : first.templateId,
      revision: 1,
    });
    expect(await api.guidedExerciseHistory(first.id)).toEqual([first]);
  });
});
