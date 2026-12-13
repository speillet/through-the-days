// A second native process must recover the pin, open its real source and revoke it.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'local-memories-recover' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  // Multilingual fixture: preserve original-language journal input.
  const TEXT = '🌱 Synthetic journée paisible in a fictional garden.';
  const text = (element) => (element?.textContent ?? '').replace(/\s+/g, ' ').trim();
  async function waitFor(probe, label) {
    for (let attempt = 0; attempt < 200; attempt++) {
      const value = probe();
      if (value) return value;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error('Timed out waiting for ' + label);
  }
  (async () => {
    try {
      state.phase = 'recover native pin';
      const cards = await invoke('get_memory_cards', { includeHidden: false });
      if (cards.length !== 1 || cards[0].card.title !== 'Synthetic memory to recover'
        || cards[0].excerpt?.quote !== TEXT) throw new Error('Native pin did not survive restart');
      (await waitFor(() => [...document.querySelectorAll('nav button')].find((e) => text(e) === 'Looking Back'), 'navigation')).click();
      await waitFor(() => text(document.querySelector('[aria-label="Pinned memories"]')).includes(TEXT), 'native pinned quote');
      (await waitFor(() => [...document.querySelectorAll('button')].find((e) => text(e) === 'Read original source'), 'source button')).click();
      await waitFor(() => text(document.querySelector('[aria-label="Morning journal entry"]')).includes(TEXT), 'native source navigation');
      (await waitFor(() => [...document.querySelectorAll('button')].find((e) => text(e) === 'Return to Looking Back'), 'source return')).click();
      state.phase = 'revoke source permission';
      const source = (await invoke('list_entries'))[0];
      await invoke('save_entry', { entry: { ...source, includeInInsights: false } });
      window.dispatchEvent(new Event('journal-changed'));
      await waitFor(() => text(document.querySelector('[aria-label="Pinned memories"]')).includes('Source changed or unavailable'), 'quote invalidation');
      const revoked = (await invoke('get_memory_cards', { includeHidden: true }))[0];
      if (revoked.current || revoked.excerpt !== null) throw new Error('Revoked source still quoted');
      Object.assign(state, { ok: true, recoveredFromSQLite: true, sourceNavigation: true, sourceRevocation: true });
    } catch (error) { Object.assign(state, { ok: false, error: error?.code ?? String(error) }); }
    finally { state.done = true; }
  })();
})();
