import { act, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { EMOTIONS, EMOTION_FAMILIES, OVERVIEW_EMOTION_IDS } from '../../domain/emotions';
import { newDraft } from '../../domain/entry';
import { discardAllSavers } from '../../state/autosave';
import { flushAll } from '../../state/flush';
import { createJournal, DATE, journalEditor, onlyEntry, renderToday, setPreferences, waitForSaved } from '../today/testing';

afterEach(discardAllSavers);

function cloud() {
  return within(screen.getByRole('group', { name: 'Emotion word cloud' }));
}

function search() {
  return screen.getByRole('textbox', { name: 'Search emotions' });
}

function visibleIds() {
  return cloud().queryAllByRole('radio').map((radio) => (radio as HTMLInputElement).value);
}

async function flush() {
  await act(async () => { await flushAll(); });
}

describe('Expanded emotion discovery through Today and JournalApi', () => {
  it('keeps the original overview and reaches all 18 words per family without creating an entry', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    const save = vi.spyOn(api, 'saveEntry');
    await renderToday(api);
    expect(visibleIds()).toEqual(EMOTION_FAMILIES.flatMap((family) => OVERVIEW_EMOTION_IDS[family.id]));
    const geometries = new Set<string>();
    for (const family of EMOTION_FAMILIES) {
      await user.click(screen.getByRole('button', { name: `Explore ${family.label}` }));
      const words = EMOTIONS.filter((word) => word.family === family.id);
      expect(visibleIds()).toEqual(words.map((word) => word.id));
      expect(visibleIds()).toHaveLength(18);
      expect(screen.getByRole('radio', { name: words[0].label })).toHaveFocus();
      for (const word of words) {
        expect(screen.getByRole('radio', { name: word.label })).not.toBeChecked();
        expect(screen.getByRole('radio', { name: word.label })).toHaveAccessibleDescription(word.description);
        const path = screen.getByRole('radio', { name: word.label }).closest('label')?.querySelector('path');
        expect(path).toHaveAttribute('d', expect.stringMatching(/^M.+Z$/));
        geometries.add(path?.getAttribute('d') ?? '');
      }
      await user.click(screen.getByRole('button', { name: 'Back to overview' }));
      expect(screen.getByRole('button', { name: `Explore ${family.label}` })).toHaveFocus();
      expect(visibleIds()).toHaveLength(36);
    }
    expect(geometries.size).toBe(72);
    await flush();
    expect(save).not.toHaveBeenCalled();
    expect(await api.entriesOn(DATE)).toEqual([]);
  });

  it('searches every matching English label globally, preserving focus and restoring the prior query on Back', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    const save = vi.spyOn(api, 'saveEntry');
    await renderToday(api);
    await user.type(search(), ' e ');
    const matches = EMOTIONS.filter((word) => word.label.toLowerCase().includes('e'));
    expect(visibleIds()).toEqual(matches.map((word) => word.id));
    expect(matches.length).toBeGreaterThan(18);
    expect(search()).toHaveFocus();
    await user.click(screen.getByRole('button', { name: 'Explore Unpleasant, higher energy' }));
    expect(search()).toHaveValue('');
    await user.type(search(), '  ENTHUS  ');
    expect(search()).toHaveFocus();
    expect(visibleIds()).toEqual(['enthusiastic']);
    expect(screen.getByRole('radio', { name: 'Enthusiastic' })).not.toBeChecked();
    await user.click(screen.getByRole('button', { name: 'Clear search' }));
    expect(visibleIds()).toHaveLength(18);
    expect(search()).toHaveFocus();
    await user.click(screen.getByRole('button', { name: 'Back to overview' }));
    expect(search()).toHaveValue(' e ');
    expect(visibleIds()).toEqual(matches.map((word) => word.id));
    expect(screen.getByRole('button', { name: 'Explore Unpleasant, higher energy' })).toHaveFocus();
    await user.click(screen.getByRole('button', { name: 'Clear search' }));
    expect(visibleIds()).toHaveLength(36);
    await flush();
    expect(save).not.toHaveBeenCalled();
  });

  it('keeps a filtered-out choice and custom words with a no-result query until Clear explicitly changes only the ID', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    // Deliberate multilingual synthetic fixture: custom words remain separate from English label search.
    const saved = await api.saveEntry({ ...newDraft(DATE, 'morning', 'Europe/Paris'), emotion: 'overwhelmed', anotherEmotion: 'mélancolie douce 日本語', mood: 0, energy: null });
    const save = vi.spyOn(api, 'saveEntry');
    await renderToday(api);
    expect(screen.getByText('Chosen:').parentElement).toHaveTextContent('Overwhelmed');
    await user.type(search(), 'mélancolie');
    expect(visibleIds()).toEqual([]);
    expect(within(screen.getByRole('group', { name: 'Which word fits?' })).getByRole('status')).toHaveTextContent('No emotions match.');
    expect(screen.getByRole('button', { name: 'Clear Overwhelmed' })).toBeInTheDocument();
    expect(screen.getByRole('textbox', { name: 'Another emotion' })).toHaveValue('mélancolie douce 日本語');
    await flush();
    expect(save).not.toHaveBeenCalled();
    expect(await onlyEntry(api)).toEqual(saved);
    await user.click(screen.getByRole('button', { name: 'Clear Overwhelmed' }));
    await waitForSaved();
    expect(await onlyEntry(api)).toMatchObject({ emotion: '', anotherEmotion: saved.anotherEmotion, mood: 0, energy: null, id: saved.id, revision: saved.revision + 1 });
    expect(search()).toHaveValue('mélancolie');
    await user.click(screen.getByRole('button', { name: 'Clear search' }));
    expect(visibleIds()).toHaveLength(36);
    expect(cloud().getAllByRole('radio').every((radio) => !(radio as HTMLInputElement).checked)).toBe(true);
  });

  it('keeps selected geometry stable across overview, focus and search, and focuses the selected word when exploring', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    const saved = await api.saveEntry({ ...newDraft(DATE, 'morning', 'Europe/Paris'), emotion: 'worried' });
    const save = vi.spyOn(api, 'saveEntry');
    await renderToday(api);
    const geometry = () => screen.getByRole('radio', { name: 'Worried' }).closest('label')?.querySelector('path')?.getAttribute('d');
    const original = geometry();
    await user.click(screen.getByRole('button', { name: 'Explore Unpleasant, higher energy' }));
    expect(screen.getByRole('radio', { name: 'Worried' })).toHaveFocus();
    expect(screen.getByRole('radio', { name: 'Worried' })).toBeChecked();
    expect(geometry()).toBe(original);
    await user.type(search(), 'worried');
    expect(geometry()).toBe(original);
    expect(screen.getByRole('radio', { name: 'Worried' })).toBeChecked();
    await user.click(screen.getByRole('button', { name: 'Back to overview' }));
    expect(geometry()).toBe(original);
    await flush();
    expect(save).not.toHaveBeenCalled();
    expect(await onlyEntry(api)).toEqual(saved);
  });

  it('saves a new word with Space, then preserves separate Morning and Evening choices and date identity after restart', async () => {
    const user = userEvent.setup();
    const { api, restart } = createJournal();
    // Deliberate multilingual synthetic fixture: preserve the person's French custom words across slots and restart.
    const morning = await api.saveEntry({ ...newDraft(DATE, 'morning', 'Europe/Paris'), mood: 0, energy: 2, anotherEmotion: 'douce inquiétude' });
    const view = await renderToday(api);
    await user.click(screen.getByRole('button', { name: 'Explore Unpleasant, higher energy' }));
    await act(async () => { screen.getByRole('radio', { name: 'Overwhelmed' }).focus(); });
    expect((await onlyEntry(api)).emotion).toBe('');
    await user.keyboard(' ');
    await waitForSaved();
    expect(await onlyEntry(api)).toMatchObject({ id: morning.id, date: DATE, slot: 'morning', emotion: 'overwhelmed', mood: 0, energy: 2, anotherEmotion: 'douce inquiétude' });
    await user.click(screen.getByRole('tab', { name: /^Evening/ }));
    await screen.findByRole('textbox', { name: /^Evening journal,/ });
    await user.type(search(), 'grounded');
    await user.click(screen.getByRole('radio', { name: 'Grounded' }));
    await waitForSaved();
    view.unmount();
    const reopened = restart();
    await renderToday(reopened);
    expect(screen.getByText('Chosen:').parentElement).toHaveTextContent('Overwhelmed');
    await user.type(search(), 'overwhelmed');
    expect(screen.getByRole('radio', { name: 'Overwhelmed' })).toBeChecked();
    await user.click(screen.getByRole('tab', { name: /^Evening/ }));
    await screen.findByRole('textbox', { name: /^Evening journal,/ });
    expect(screen.getByText('Chosen:').parentElement).toHaveTextContent('Grounded');
    const entries = await reopened.entriesOn(DATE);
    expect(entries).toHaveLength(2);
    expect(entries[0]).toMatchObject({ id: morning.id, emotion: 'overwhelmed', date: DATE, slot: 'morning', mood: 0, energy: 2 });
    expect(entries[1]).toMatchObject({ emotion: 'grounded', date: DATE, slot: 'evening', mood: null, energy: null });
    await user.click(screen.getByRole('button', { name: 'Previous day' }));
    await screen.findByRole('heading', { name: 'Saturday 21 November 2026' });
    expect(screen.queryByText('Chosen:')).not.toBeInTheDocument();
    expect(await reopened.entriesOn('2026-11-21')).toEqual([]);
    expect(await reopened.entriesOn(DATE)).toEqual(entries);
  });

  it('uses native radio arrow selection for a new word without filling missing independent answers', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    await renderToday(api);
    await user.click(screen.getByRole('button', { name: 'Explore Unpleasant, higher energy' }));
    await act(async () => { screen.getByRole('radio', { name: 'Afraid' }).focus(); });
    expect(await api.entriesOn(DATE)).toEqual([]);
    await user.keyboard('{ArrowRight}');
    expect(screen.getByRole('radio', { name: 'Alarmed' })).toBeChecked();
    await waitForSaved();
    expect(await onlyEntry(api)).toMatchObject({ emotion: 'alarmed', mood: null, energy: null, anotherEmotion: '' });
  });

  it('keeps new words available in Gentle view below writing without altering hidden scores', async () => {
    const user = userEvent.setup();
    const { api } = createJournal();
    await setPreferences(api, { gentle: true });
    const saved = await api.saveEntry({ ...newDraft(DATE, 'morning', 'Europe/Paris'), mood: 0, energy: 10 });
    await renderToday(api);
    expect(screen.queryByRole('group', { name: 'Mood' })).not.toBeInTheDocument();
    const writing = screen.getByRole('region', { name: 'Morning journal' });
    const checkIn = screen.getByRole('region', { name: 'Check-in' });
    expect(writing.compareDocumentPosition(checkIn) & Node.DOCUMENT_POSITION_FOLLOWING).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(journalEditor().compareDocumentPosition(search()) & Node.DOCUMENT_POSITION_FOLLOWING).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    await user.type(search(), 'enthus');
    await user.click(screen.getByRole('radio', { name: 'Enthusiastic' }));
    await waitForSaved();
    expect(await onlyEntry(api)).toMatchObject({ id: saved.id, emotion: 'enthusiastic', mood: 0, energy: 10 });
  });
});
