// A second native process reads saved answers without any provider or credentials.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'journal-questions-recover' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const TEXT = 'Synthetic question smoke: I chose a walk in a fictional garden 🌱.';
  const text = (element) => (element?.textContent ?? '').replace(/\s+/g, ' ').trim();
  async function waitFor(probe, label) {
    for (let attempt = 0; attempt < 200; attempt++) {
      const value = probe(); if (value) return value;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error('Timed out waiting for ' + label);
  }
  (async () => {
    try {
      state.phase = 'recover native saved answer without provider';
      const answers = await invoke('get_question_answers');
      if (answers.length !== 1 || answers[0].answer.title !== 'Synthetic answer to recover'
        || answers[0].passages[0]?.excerpt.quote !== TEXT) throw new Error('Saved answer did not survive restart');
      (await waitFor(() => [...document.querySelectorAll('nav button')].find(e => text(e) === 'Ask My Journal'), 'question navigation')).click();
      await waitFor(() => text(document.querySelector('[aria-label="Saved answers"]')).includes(TEXT), 'native saved quote');
      (await waitFor(() => [...document.querySelectorAll('button')].find(e => text(e) === 'Read original source'), 'source button')).click();
      await waitFor(() => text(document.querySelector('[aria-label="Morning journal entry"]')).includes(TEXT), 'native source navigation');
      (await waitFor(() => [...document.querySelectorAll('button')].find(e => text(e) === 'Return to Ask My Journal'), 'source return')).click();
      state.phase = 'revoke source permission';
      const source = (await invoke('list_entries'))[0];
      await invoke('save_entry', { entry: { ...source, includeInInsights: false } });
      window.dispatchEvent(new Event('journal-changed'));
      await waitFor(() => text(document.querySelector('[aria-label="Saved answers"]')).includes('Sources changed or unavailable'), 'quote invalidation');
      const stale = (await invoke('get_question_answers'))[0];
      if (stale.current || stale.passages.length || stale.answer.interpretations.length
        || text(document.querySelector('[aria-label="Saved answers"]')).includes(TEXT)) throw new Error('Excluded source still visible');
      Object.assign(state, { ok: true, recoveredFromSQLite: true, sourceNavigation: true, sourceRevocation: true, providerRequired: false });
    } catch (error) { Object.assign(state, { ok: false, error: error?.code ?? String(error) }); }
    finally { state.done = true; }
  })();
})();
