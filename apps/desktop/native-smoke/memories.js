// Real native commands and SQLite. All inputs are synthetic; no provider is used.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'local-memories' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  // Multilingual fixture: preserve original-language journal input.
  const TEXT = '🌱 Synthetic journée paisible in a fictional garden.';
  async function mustFail(command, args, code) {
    try { await invoke(command, args); }
    catch (error) { if (error?.code === code) return; throw error; }
    throw new Error('Invalid memory operation accepted: ' + command);
  }
  (async () => {
    try {
      state.phase = 'save original multilingual source';
      const source = await invoke('save_entry', { entry: {
        id: crypto.randomUUID(), date: '2026-12-12', slot: 'morning', revision: 0,
        title: '', mood: null, energy: null, pride: null, progress: null,
        createdTimeZone: 'Europe/Paris', includeInInsights: true,
        document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: TEXT }] }] },
      } });
      const result = await invoke('looking_back', { query: { text: 'JOURNEE',
        from: source.date, to: source.date, slot: null } });
      if (result.excerpts.length !== 1 || result.excerpts[0].quote !== TEXT
        || result.excerpts[0].source.endOffset !== TEXT.length) throw new Error('Original quote or UTF-16 offsets changed');
      if ((await invoke('get_memory_cards', { includeHidden: true })).length) throw new Error('Search created a card');
      state.phase = 'explicit pin, retry, rename and hide';
      const request = { id: crypto.randomUUID(), title: 'Synthetic chosen memory', source: result.excerpts[0].source };
      const pinned = await invoke('pin_memory', request);
      if ((await invoke('pin_memory', request)).card.id !== pinned.card.id
        || JSON.stringify(pinned.card).includes(TEXT)) throw new Error('Pin identity or source-only retention changed');
      let updated = await invoke('update_memory_card', { id: pinned.card.id, revision: pinned.card.revision,
        title: 'Synthetic renamed memory', hidden: true });
      if ((await invoke('get_memory_cards', { includeHidden: false })).length
        || (await invoke('get_memory_cards', { includeHidden: true }))[0].excerpt !== null) throw new Error('Hidden quote leaked');
      updated = await invoke('update_memory_card', { id: updated.card.id, revision: updated.card.revision,
        title: updated.card.title, hidden: false });
      if (updated.excerpt?.quote !== TEXT) throw new Error('Unhidden source missing');
      state.phase = 'remove and refuse delayed creation';
      await invoke('delete_memory_card', { id: updated.card.id, revision: updated.card.revision });
      await mustFail('pin_memory', request, 'notFound');
      // Another explicit pin survives the next process launch.
      const retained = await invoke('pin_memory', { ...request, id: crypto.randomUUID(), title: 'Synthetic memory to recover' });
      const saved = (await invoke('list_entries'))[0];
      if (saved.revision !== source.revision || saved.document.content[0].content[0].text !== TEXT
        || retained.excerpt?.quote !== TEXT) throw new Error('Card actions mutated journal content');
      Object.assign(state, { ok: true, originalLanguage: true, exactOffsets: true,
        explicitPin: true, idempotentRetry: true, titleAndVisibility: true, deletedRetryRefused: true });
    } catch (error) { Object.assign(state, { ok: false, error: error?.code ?? String(error) }); }
    finally { state.done = true; }
  })();
})();
