// Real native IPC and SQLite, deterministic synthetic provider, no real secret/network.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'journal-questions' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const TEXT = 'Synthetic question smoke: I chose a walk in a fictional garden 🌱.';
  const QUESTION = 'Synthetic question smoke: what did I choose?';
  let credential = false;
  async function mustFail(command, args, expected) {
    try { await invoke(command, args); }
    catch (error) { if (expected.includes(error?.code)) return; throw error; }
    throw new Error('Invalid question operation accepted: ' + command);
  }
  (async () => {
    try {
      state.phase = 'connect deterministic provider and save original';
      await invoke('save_openai_key', { key: 'sk-' + 'synthetic-smoke-question-00000000000000' });
      credential = true;
      const current = await invoke('openai_status');
      const model = current.selectedModel ?? current.models[0]?.id;
      await invoke('select_openai_model', { model });
      if (!(await invoke('journal_question_status')).ready) throw new Error('Synthetic question gate unavailable');
      const source = await invoke('save_entry', { entry: {
        id: crypto.randomUUID(), date: '2026-12-13', slot: 'morning', revision: 0,
        title: '', mood: null, energy: null, pride: null, progress: null,
        createdTimeZone: 'Europe/Paris', includeInInsights: true,
        document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: TEXT }] }] },
      } });
      const query = { text: 'garden', from: source.date, to: source.date, slot: null };
      const found = await invoke('looking_back', { query });
      const request = { model, question: QUESTION, query, chosen: [found.excerpts[0].source] };
      state.phase = 'exact preview and cancelled consent';
      const cancelled = await invoke('prepare_journal_question', request);
      if (cancelled.input.question !== QUESTION || cancelled.input.passages[0].quote !== TEXT
        || JSON.stringify(cancelled.input).includes(source.id)) throw new Error('Exact bounded input changed');
      await invoke('cancel_openai_request');
      await mustFail('send_journal_question', { id: cancelled.id }, ['aiCancelled', 'aiNotReady']);
      state.phase = 'send once without automatic retention';
      const preview = await invoke('prepare_journal_question', request);
      const result = await invoke('send_journal_question', { id: preview.id });
      if (result.output.interpretations[0]?.kind !== 'recollection') throw new Error('Checked interpretation missing');
      await mustFail('send_journal_question', { id: preview.id }, ['aiNotReady']);
      await mustFail('prepare_journal_question', request, ['aiRepeated']);
      if ((await invoke('get_question_answers')).length) throw new Error('Reply retained automatically');
      state.phase = 'explicit save, review, retry and deletion';
      const save = { id: preview.id, operationId: crypto.randomUUID(), title: 'Synthetic chosen answer', keep: [{ index: 0, review: 'unreviewed' }] };
      const saved = await invoke('save_question_answer', save);
      const retry = await invoke('save_question_answer', save);
      if (retry.answer.id !== saved.answer.id || !saved.current || saved.passages[0]?.excerpt.quote !== TEXT
        || JSON.stringify(saved.answer).includes(QUESTION) || JSON.stringify(saved.answer).includes(TEXT)) throw new Error('Source-free retention changed');
      const reviewed = await invoke('review_question_interpretation', { id: saved.answer.id, revision: saved.answer.revision, index: 0, review: 'rejected' });
      if (reviewed.answer.interpretations[0].review !== 'rejected') throw new Error('Separate feedback missing');
      await invoke('delete_question_answer', { id: saved.answer.id, revision: reviewed.answer.revision });
      await mustFail('save_question_answer', save, ['notFound']);
      await invoke('save_question_answer', { ...save, operationId: crypto.randomUUID(), title: 'Synthetic answer to recover' });
      if (JSON.stringify((await invoke('list_entries'))[0]) !== JSON.stringify(source)) throw new Error('Question changed original journal');
      await invoke('remove_openai_key'); credential = false;
      Object.assign(state, { ok: true, exactConsent: true, syntheticRequests: 1, singleUse: true,
        explicitRetention: true, separateFeedback: true, deletedRetryRefused: true, originalUnchanged: true });
    } catch (error) { Object.assign(state, { ok: false, error: error?.code ?? String(error) }); }
    finally {
      if (credential) { try { await invoke('remove_openai_key'); } catch { state.ok = false; } }
      state.done = true;
    }
  })();
})();
