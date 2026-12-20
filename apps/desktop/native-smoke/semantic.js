// Real native IPC and SQLite, with a temporary journal and deterministic provider.
// Requires the guarded debug fixture; no real key, Keychain or network is used.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'semantic-topics' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const WRITING = 'Synthetic semantic smoke: I replayed a fictional meeting much less today 🌱.';
  let credential = false;
  async function mustFail(command, args, expected) {
    try { await invoke(command, args); }
    catch (error) { if (expected.includes(error?.code)) return; throw error; }
    throw new Error(`${command} accepted an invalidated operation`);
  }
  (async () => {
    try {
      state.phase = 'connect deterministic provider';
      await invoke('save_openai_key', { key: 'sk-' + 'synthetic-smoke-semantic-00000000000000' });
      credential = true;
      const current = await invoke('openai_status');
      const model = current.selectedModel ?? current.models[0]?.id;
      if (current.check !== 'accepted' || !model) throw new Error('Synthetic native provider unavailable');
      await invoke('select_openai_model', { model });
      const status = await invoke('semantic_topic_status');
      if (!status.enabled || !status.ready) throw new Error('Independent semantic evaluation gate is not ready');
      state.phase = 'save chosen topic and synthetic source';
      const library = await invoke('save_keyword', { revision: 0, keyword: {
        id: crypto.randomUUID(), revision: 0, term: 'rumination', forms: [],
        caseSensitive: false, hidden: false, tagId: null,
      } });
      const keyword = library.keywords[0];
      const source = await invoke('save_entry', { entry: {
        id: crypto.randomUUID(), date: '2026-12-12', slot: 'morning', revision: 0,
        title: 'Synthetic semantic source', mood: null, energy: null, pride: null, progress: null,
        createdTimeZone: 'Europe/Paris', includeInInsights: true,
        document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: WRITING }] }] },
      } });
      const selection = { keywordId: keyword.id, keywordRevision: keyword.revision,
        from: source.date, to: source.date,
        fields: [{ entryId: source.id, revision: source.revision, field: 'writing' }],
      };
      const preview = await invoke('prepare_semantic_topics', { model, selection });
      if (preview.manifest.sources.length !== 1 || preview.manifest.sources[0].text !== WRITING) throw new Error('Exact semantic consent changed');
      state.phase = 'send once without automatic retention';
      const result = await invoke('send_semantic_topics', { id: preview.id });
      if (result.output.matches[0]?.relation !== 'qualified') throw new Error('Qualified interpretation lost');
      await mustFail('send_semantic_topics', { id: preview.id }, ['aiNotReady']);
      if ((await invoke('get_semantic_runs', { keywordId: keyword.id })).length) throw new Error('Displaying a reply persisted a run');
      state.phase = 'explicit retention and separate review';
      const save = { id: preview.id, operationId: crypto.randomUUID() };
      const saved = await invoke('save_semantic_topics', save);
      const retry = await invoke('save_semantic_topics', save);
      if (saved.run.id !== retry.run.id || !saved.current || saved.counts.acceptedAssociations !== 0 || saved.passages[0]?.quote !== WRITING) throw new Error('Retention or original Unicode evidence changed');
      const reviewed = await invoke('review_semantic_match', { id: saved.run.id, revision: saved.run.revision,
        passageId: result.output.matches[0].passageId, review: 'accepted' });
      if (reviewed.counts.acceptedAssociations !== 1 || reviewed.run.matches[0].review !== 'accepted') throw new Error('Explicit review not retained');
      state.phase = 'revoke source permission';
      await invoke('save_entry', { entry: { ...source, includeInInsights: false } });
      const stale = (await invoke('get_semantic_runs', { keywordId: keyword.id }))[0];
      if (stale.current || stale.counts !== null || stale.passages.length || stale.sources.length) throw new Error('Revoked source still published');
      state.phase = 'delete run and refuse delayed save';
      await invoke('delete_semantic_run', { id: stale.run.id, revision: stale.run.revision });
      await mustFail('save_semantic_topics', save, ['notFound']);
      if ((await invoke('get_semantic_runs', { keywordId: keyword.id })).length) throw new Error('Deleted run resurrected');
      await invoke('remove_openai_key'); credential = false;
      if ((await invoke('semantic_topic_status')).ready) throw new Error('Disconnected semantic surface remained ready');
      Object.assign(state, { ok: true, exactConsent: true, syntheticRequests: 1,
        explicitRetention: true, acceptedAssociations: 1, sourceRevocation: true, deletion: true, credentialRemoved: true });
    } catch (error) { Object.assign(state, { ok: false, error: error?.code ?? String(error) }); }
    finally {
      if (credential) {
        try { await invoke('remove_openai_key'); }
        catch { Object.assign(state, { ok: false, error: 'Synthetic credential cleanup failed' }); }
      }
      state.done = true;
    }
  })();
})();
