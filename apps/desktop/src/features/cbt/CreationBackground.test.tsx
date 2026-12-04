import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, it, vi } from 'vitest';
import { App } from '../../App';
import { ACT_TEMPLATES } from '../../domain/guided';
import { installExitFlush } from '../../state/exit';
import { hasPending } from '../../state/flush';
import { createTestApi } from '../../test/render';

const stops: Array<() => void> = [];
afterEach(() => {
  while (stops.length) stops.pop()?.();
  delete (document as unknown as Record<string, unknown>).visibilityState;
});

function install() {
  let quit: (() => void | Promise<void>) | undefined;
  const confirmExit = vi.fn(async () => {}), cancelExit = vi.fn(async () => {});
  stops.push(installExitFlush({
    onFlushRequest(callback) { quit = callback; return () => { quit = undefined; }; },
    confirmExit, cancelExit,
  }, { onCloseRequested: async () => () => {}, destroy: vi.fn(async () => {}) }));
  return { confirmExit, cancelExit, quit: async () => { await act(async () => { await quit?.(); }); } };
}

async function background() {
  await act(async () => {
    fireEvent.blur(window);
    Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => 'hidden' });
    fireEvent(document, new Event('visibilitychange'));
  });
}

it('keeps a new practice target quiet on blur/hidden and guarded on navigation and quit', async () => {
  const api = createTestApi(), user = userEvent.setup(), native = install();
  const create = vi.spyOn(api, 'createCbtPractice');
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'Practice paths' }));
  await user.click(await screen.findByRole('button', { name: 'New practice path' }));
  const target = screen.getByRole('textbox', { name: 'New reflection target' });
  fireEvent.change(target, { target: { value: 'A fictional target awaiting confirmation.' } });
  expect(hasPending()).toBe(true);
  await background();
  expect(target).toHaveValue('A fictional target awaiting confirmation.');
  expect(screen.queryByText(/before leaving/)).not.toBeInTheDocument();
  expect(hasPending()).toBe(true);
  expect(create).not.toHaveBeenCalled();
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  await screen.findByText(/Create this practice path or cancel the new path before leaving/);
  expect(target).toBeVisible();
  await native.quit();
  expect(native.confirmExit).not.toHaveBeenCalled();
  expect(native.cancelExit).toHaveBeenCalledOnce();
  await user.click(screen.getByRole('button', { name: 'Cancel new path' }));
  await waitFor(() => expect(hasPending()).toBe(false));
  await native.quit();
  expect(native.confirmExit).toHaveBeenCalledOnce();
});

it('keeps an unconfirmed ACT action quiet in the background without losing ordinary answer autosave', async () => {
  const api = createTestApi(), user = userEvent.setup(), native = install();
  const create = vi.spyOn(api, 'createActionFromGuided');
  render(<App api={api} initialView="cbt" />);
  await user.click(await screen.findByRole('button', { name: 'New ACT reflection' }));
  await user.click(await screen.findByRole('button', { name: `Preview ${ACT_TEMPLATES[0].title}` }));
  await user.click(screen.getByRole('button', { name: 'Start ACT reflection' }));
  const answer = await screen.findByRole('textbox', { name: 'Your ACT answer' });
  fireEvent.change(answer, { target: { value: 'A fictional reflection answer.' } });
  await user.click(screen.getByRole('button', { name: 'Plan a small action' }));
  const step = screen.getByRole('textbox', { name: 'Action to plan' });
  fireEvent.change(step, { target: { value: 'Open the fictional notebook.' } });
  await background();
  expect(step).toHaveValue('Open the fictional notebook.');
  expect(screen.queryByText(/before leaving/)).not.toBeInTheDocument();
  expect(create).not.toHaveBeenCalled();
  await waitFor(async () => expect((await api.guidedExercises())[0].answers.thought).toBe('A fictional reflection answer.'));
  expect(hasPending()).toBe(true);
  await native.quit();
  expect(native.confirmExit).not.toHaveBeenCalled();
  expect(native.cancelExit).toHaveBeenCalledOnce();
  await screen.findByText(/Create this action plan or cancel it before leaving/);
  await user.click(screen.getByRole('button', { name: 'Cancel action plan' }));
  await waitFor(() => expect(hasPending()).toBe(false));
  expect(await api.cbtActionPlans()).toEqual([]);
});
