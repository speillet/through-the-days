import { act, screen, waitFor, within } from '@testing-library/react';
import type { Editor } from '@tiptap/core';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import type { JournalApi } from '../../api/client';
import { ERROR_MESSAGES, type MemoryApiOptions } from '../../api/memory';
import type { Correction } from '../../api/types';
import { newDraft } from '../../domain/entry';
import { createTestApi } from '../../test/render';
import { DATE, journalEditor, onlyEntry, renderToday, textOf, typeInEditor, waitForSaved } from '../today/testing';

const KEY = 'synthetic-test-key-0001';
const WRITING = ['I recieved teh parcel this morning.', 'It was a calm day.'];

async function journalWith(paragraphs: string[], options: MemoryApiOptions = {}, connect = true): Promise<JournalApi> {
  const api = createTestApi(options);
  const draft = newDraft(DATE, 'morning', 'Europe/Paris');
  await api.saveEntry({
    ...draft,
    document: {
      type: 'doc',
      content: paragraphs.map((text) => ({ type: 'paragraph', content: [{ type: 'text', text }] })),
    },
  });
  if (connect) await api.saveAiKey(KEY);
  return api;
}

function editorOf(): Editor {
  const editor = (journalEditor() as HTMLElement & { editor?: Editor }).editor;
  if (!editor) throw new Error('The journal editor is not ready.');
  return editor;
}

async function openPreview(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await screen.findByRole('button', { name: 'Check spelling and grammar' }));
  return screen.getByRole('dialog', { name: 'Send this writing to Claude Opus 5.5?' });
}

async function sendAndReview(user: ReturnType<typeof userEvent.setup>) {
  const dialog = await openPreview(user);
  await user.click(within(dialog).getByRole('button', { name: 'Send' }));
  return screen.findByRole('region', { name: 'Suggested corrections' });
}

describe('Spelling and grammar corrections of Today’s writing', () => {
  it('binds exact consent and review counts to the chosen provider when both are ready', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    await api.saveOpenaiKey('synthetic-openai-key');
    const claude = vi.spyOn(api, 'requestCorrections');
    const claudeFinish = vi.spyOn(api, 'finishCorrections');
    const send = vi.spyOn(api, 'requestOpenaiCorrections');
    const finish = vi.spyOn(api, 'finishOpenaiCorrections');
    await renderToday(api);
    const dialog = await openPreview(user);
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Correction provider' }), 'openai');
    expect(dialog).toHaveTextContent('GPT-5.4 mini');
    expect(dialog).toHaveTextContent('gpt-5.4-mini-2026-03-17');
    expect(dialog).toHaveTextContent('billed to your OpenAI account');
    expect(within(dialog).getByLabelText('Text that will be sent').textContent).toBe(WRITING.join('\n\n'));
    expect(send).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole('button', { name: 'Send' }));
    const review = await screen.findByRole('region', { name: 'Suggested corrections' });
    expect(send).toHaveBeenCalledExactlyOnceWith({ surface: 'todayWriting', model: 'gpt-5.4-mini-2026-03-17', segments: WRITING });
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    await user.click(within(review).getByRole('button', { name: 'Close review' }));
    expect(finish).toHaveBeenCalledExactlyOnceWith('preview-openai-1', 2);
    expect(claude).not.toHaveBeenCalled();
    expect(claudeFinish).not.toHaveBeenCalled();
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe('I received the parcel this morning.\nIt was a calm day.');
  });
  it('identifies the OpenRouter upstream and binds the text and review to the third connection', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    await api.saveOpenaiKey('synthetic-openai-key');
    await api.saveOpenrouterKey('synthetic-router-key');
    const direct = vi.spyOn(api, 'requestOpenaiCorrections');
    const claude = vi.spyOn(api, 'requestCorrections');
    const claudeFinish = vi.spyOn(api, 'finishCorrections');
    const send = vi.spyOn(api, 'requestOpenrouterCorrections');
    const finish = vi.spyOn(api, 'finishOpenrouterCorrections');
    await renderToday(api);
    const dialog = await openPreview(user);
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Correction provider' }), 'openrouter');
    expect(dialog).toHaveTextContent('OpenRouter sends this text to example');
    expect(dialog).toHaveTextContent('example/proofreader');
    expect(dialog).toHaveTextContent('billed to your OpenRouter account');
    expect(within(dialog).getByLabelText('Text that will be sent').textContent).toBe(WRITING.join('\n\n'));
    expect(send).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole('button', { name: 'Send' }));
    const review = await screen.findByRole('region', { name: 'Suggested corrections' });
    expect(send).toHaveBeenCalledExactlyOnceWith({ surface: 'todayWriting', model: 'example/proofreader', segments: WRITING });
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    await user.click(within(review).getByRole('button', { name: 'Close review' }));
    expect(finish).toHaveBeenCalledExactlyOnceWith('preview-openrouter-1', 2);
    expect(direct).not.toHaveBeenCalled();
    expect(claude).not.toHaveBeenCalled();
    expect(claudeFinish).not.toHaveBeenCalled();
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe('I received the parcel this morning.\nIt was a calm day.');
  });
  it('offers nothing until Claude is connected with a tested model', async () => {
    await renderToday(await journalWith(WRITING, {}, false));
    expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
  });

  it('keeps writing offline when the OpenAI key has no independently evaluated correction model', async () => {
    const api = await journalWith(WRITING, { ai: { openaiCorrectionModels: [] } }, false);
    await api.saveOpenaiKey(KEY);
    await renderToday(api);
    expect(await api.openaiCorrectionStatus()).toMatchObject({ keySaved: true, ready: false });
    expect(screen.queryByRole('button', { name: 'Check spelling and grammar' })).not.toBeInTheDocument();
    expect(journalEditor()).toHaveTextContent(WRITING[0]);
  });

  it('cancels only the previewed OpenAI request and ignores its late success even while Claude is ready', async () => {
    const api = await journalWith(WRITING);
    await api.saveOpenaiKey(KEY);
    const user = userEvent.setup();
    const cancel = vi.spyOn(api, 'cancelOpenaiRequest');
    const otherCancel = vi.spyOn(api, 'cancelAiRequest');
    const fallback = vi.spyOn(api, 'requestCorrections');
    let answer!: (result: Awaited<ReturnType<JournalApi['requestOpenaiCorrections']>>) => void;
    vi.spyOn(api, 'requestOpenaiCorrections').mockImplementation(() => new Promise(resolve => { answer = resolve; }));
    await renderToday(api);
    const dialog = await openPreview(user);
    await user.selectOptions(within(dialog).getByRole('combobox'), 'openai');
    await user.click(within(dialog).getByRole('button', { name: 'Send' }));
    await user.click(await screen.findByRole('button', { name: 'Cancel request' }));
    await act(async () => answer({ requestId: 'late', corrections: [] }));
    expect(cancel).toHaveBeenCalledOnce();
    expect(otherCancel).not.toHaveBeenCalled();
    expect(fallback).not.toHaveBeenCalled();
    expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
  });

  it('does not retry a refusal with another provider and needs fresh consent for a new request', async () => {
    const api = await journalWith(WRITING);
    await api.saveOpenaiKey(KEY);
    const user = userEvent.setup();
    const claude = vi.spyOn(api, 'requestCorrections');
    const openai = vi.spyOn(api, 'requestOpenaiCorrections').mockRejectedValue({ code: 'aiRefused', message: ERROR_MESSAGES.aiRefused });
    await renderToday(api);
    const dialog = await openPreview(user);
    await user.selectOptions(within(dialog).getByRole('combobox'), 'openai');
    await user.click(within(dialog).getByRole('button', { name: 'Send' }));
    expect(await screen.findByRole('alert')).toHaveTextContent(ERROR_MESSAGES.aiRefused);
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
    await openPreview(user);
    expect(claude).not.toHaveBeenCalled();
    expect(openai).toHaveBeenCalledOnce();
  });

  it('shows the provider, the model, the length and exactly the text to be sent, and sends nothing on Cancel', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    const request = vi.spyOn(api, 'requestCorrections');
    await renderToday(api);
    const dialog = await openPreview(user);
    expect(dialog).toHaveTextContent('Claude, by Anthropic');
    expect(dialog).toHaveTextContent('Claude Opus 5.5');
    expect(dialog).toHaveTextContent(`${WRITING.join('').length} characters`);
    expect(within(dialog).getByLabelText('Text that will be sent').textContent).toBe(WRITING.join('\n\n'));
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(request).not.toHaveBeenCalled();
  });

  it('applies only accepted corrections, saves them like typing, and records how many were accepted', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    const request = vi.spyOn(api, 'requestCorrections');
    const finish = vi.spyOn(api, 'finishCorrections');
    await renderToday(api);
    const review = await sendAndReview(user);
    expect(request).toHaveBeenCalledWith({ surface: 'todayWriting', model: 'claude-opus-5-5', segments: WRITING });
    expect(within(review).getAllByRole('listitem')).toHaveLength(2);
    // Nothing changes before a correction is accepted.
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));

    await user.click(within(review).getByRole('button', { name: 'Accept “teh” to “the”' }));
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe('I recieved the parcel this morning.\nIt was a calm day.');
    await user.click(within(review).getByRole('button', { name: 'Reject “recieved” to “received”' }));
    expect(within(review).getByText('Accepted')).toBeInTheDocument();
    expect(within(review).getByText('Rejected')).toBeInTheDocument();

    await user.click(within(review).getByRole('button', { name: 'Close review' }));
    expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
    expect(finish).toHaveBeenCalledWith('preview-request-1', 1);
    // The saved writing carries no mark of the correction.
    expect((await onlyEntry(api)).document).toEqual({
      type: 'doc',
      content: [
        { type: 'paragraph', content: [{ type: 'text', text: 'I recieved the parcel this morning.' }] },
        { type: 'paragraph', content: [{ type: 'text', text: 'It was a calm day.' }] },
      ],
    });
  });

  it('accepts all corrections at once, and undo brings the previous text back', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    await renderToday(api);
    const review = await sendAndReview(user);
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe('I received the parcel this morning.\nIt was a calm day.');
    expect(within(review).getAllByText('Accepted')).toHaveLength(2);

    act(() => {
      editorOf().commands.undo();
    });
    await waitFor(async () => expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n')), { timeout: 4_000 });
  });

  it('marks corrections out of date once their passage is edited', async () => {
    const user = userEvent.setup();
    const api = await journalWith(['It was a calm day.', 'I recieved teh parcel'], {});
    await renderToday(api);
    const review = await sendAndReview(user);
    await typeInEditor(user, ' today');
    expect(await within(review).findAllByText('Out of date: this passage changed since the request.')).toHaveLength(2);
    expect(within(review).queryByRole('button', { name: /^Accept “/ })).not.toBeInTheDocument();
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe('It was a calm day.\nI recieved teh parcel today');
  });

  it('keeps the editor caret when a result arrives while writing continues', async () => {
    const user = userEvent.setup();
    let answer!: (corrections: Correction[]) => void;
    const api = await journalWith(WRITING, {
      ai: { respond: () => new Promise<Correction[]>((resolve) => { answer = resolve; }) },
    });
    await renderToday(api);
    await user.click(within(await openPreview(user)).getByRole('button', { name: 'Send' }));
    await typeInEditor(user, ' It rained');
    await act(async () => answer([{ segment: 0, start: 11, end: 14, original: 'teh', replacement: 'the' }]));
    await screen.findByRole('region', { name: 'Suggested corrections' });
    expect(journalEditor()).toHaveFocus();
    await user.keyboard(' all day.');
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe(`${WRITING.join('\n')} It rained all day.`);
  });

  it('keeps review actions in keyboard reach after accepting and rejecting', async () => {
    const user = userEvent.setup();
    await renderToday(await journalWith(WRITING));
    const review = await sendAndReview(user);
    await user.click(within(review).getByRole('button', { name: 'Accept “teh” to “the”' }));
    expect(within(review).getByRole('button', { name: 'Accept “recieved” to “received”' })).toHaveFocus();
    await user.click(within(review).getByRole('button', { name: 'Reject “recieved” to “received”' }));
    expect(within(review).getByRole('button', { name: 'Close review' })).toHaveFocus();
  });

  it('offers undone corrections again and records only corrections still accepted when closed', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    const finish = vi.spyOn(api, 'finishCorrections');
    await renderToday(api);
    const review = await sendAndReview(user);
    await user.click(within(review).getByRole('button', { name: 'Accept “teh” to “the”' }));
    act(() => { editorOf().commands.undo(); });
    expect(within(review).queryByText('Accepted')).not.toBeInTheDocument();
    expect(within(review).getByRole('button', { name: 'Accept “teh” to “the”' })).toBeInTheDocument();
    expect(within(review).getByRole('button', { name: 'Accept “recieved” to “received”' })).toBeInTheDocument();
    await user.click(within(review).getByRole('button', { name: 'Accept all' }));
    expect(within(review).getAllByText('Accepted')).toHaveLength(2);
    act(() => { editorOf().commands.undo(); });
    expect(within(review).queryByText('Accepted')).not.toBeInTheDocument();
    act(() => { editorOf().commands.redo(); });
    expect(within(review).getAllByText('Accepted')).toHaveLength(2);
    act(() => { editorOf().commands.undo(); });
    await user.click(within(review).getByRole('button', { name: 'Close review' }));
    expect(finish).toHaveBeenCalledWith('preview-request-1', 0);
    await waitForSaved();
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
  });

  it('says when there is nothing to correct', async () => {
    const user = userEvent.setup();
    await renderToday(await journalWith(['It was a calm day.']));
    const review = await sendAndReview(user);
    expect(within(review).getByText('Claude found nothing to correct.')).toBeInTheDocument();
  });

  it('leaves the text unchanged and says why when the request fails', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING, {
      ai: { respond: () => ({ code: 'aiRefused', message: ERROR_MESSAGES.aiRefused }) },
    });
    await renderToday(api);
    await user.click(within(await openPreview(user)).getByRole('button', { name: 'Send' }));
    expect(await screen.findByText('The AI provider declined this request. Your text is unchanged.')).toBeInTheDocument();
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
  });

  it('cancels a request in progress without changing anything', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING, { ai: { respond: () => new Promise<Correction[]>(() => {}) } });
    await renderToday(api);
    await user.click(within(await openPreview(user)).getByRole('button', { name: 'Send' }));
    expect(await screen.findByText(/Waiting for Claude Opus 5\.5/)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Cancel request' }));
    expect(await screen.findByText('The request was cancelled. Your text is unchanged.')).toBeInTheDocument();
    expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
  });

  it.each(['unmount', 'slot'] as const)('cancels abandoned corrections on %s and ignores a late reply', async (leave) => {
    const user = userEvent.setup(), api = await journalWith(WRITING);
    let answer!: (result: Awaited<ReturnType<JournalApi['requestCorrections']>>) => void;
    vi.spyOn(api, 'requestCorrections').mockImplementation(() => new Promise((resolve) => { answer = resolve; }));
    const cancel = vi.spyOn(api, 'cancelAiRequest'), finish = vi.spyOn(api, 'finishCorrections');
    const view = await renderToday(api);
    await user.click(within(await openPreview(user)).getByRole('button', { name: 'Send' }));
    await screen.findByText(/Waiting for Claude Opus 5\.5/);
    if (leave === 'unmount') view.unmount();
    else {
      await user.click(screen.getByRole('tab', { name: /^Evening/ }));
      await screen.findByRole('textbox', { name: /^Evening journal,/ });
    }
    expect(cancel).toHaveBeenCalledOnce();
    await act(async () => answer({ requestId: 'late-abandoned-request', corrections: [
      { segment: 0, start: 11, end: 14, original: 'teh', replacement: 'the' },
    ] }));
    expect(screen.queryByRole('region', { name: 'Suggested corrections' })).not.toBeInTheDocument();
    expect(finish).not.toHaveBeenCalled();
    expect(textOf(await onlyEntry(api))).toBe(WRITING.join('\n'));
    expect(await api.entriesOn(DATE)).toHaveLength(1);
  });

  it('finishes a completed review once on unmount without cancelling a settled request', async () => {
    const user = userEvent.setup(), api = await journalWith(WRITING);
    const cancel = vi.spyOn(api, 'cancelAiRequest'), finish = vi.spyOn(api, 'finishCorrections');
    const view = await renderToday(api);
    const review = await sendAndReview(user);
    await user.click(within(review).getByRole('button', { name: 'Accept “teh” to “the”' }));
    await waitForSaved();
    view.unmount();
    expect(finish).toHaveBeenCalledExactlyOnceWith('preview-request-1', 1);
    expect(cancel).not.toHaveBeenCalled();
  });

  it('asks for consent again for every request', async () => {
    const user = userEvent.setup();
    const api = await journalWith(WRITING);
    const request = vi.spyOn(api, 'requestCorrections');
    await renderToday(api);
    const review = await sendAndReview(user);
    await user.click(within(review).getByRole('button', { name: 'Close review' }));
    await user.click(screen.getByRole('button', { name: 'Check spelling and grammar' }));
    expect(screen.getByRole('dialog', { name: 'Send this writing to Claude Opus 5.5?' })).toBeInTheDocument();
    expect(request).toHaveBeenCalledTimes(1);
  });
});
