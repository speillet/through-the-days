// Deterministic native journal-led ACT. Requires TTD_SMOKE_ACT_FIXTURE=1:
// its transport and all secret stores are in memory, with no network or Keychain.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'act-journal-analysis' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  const TARGET = 'My independently chosen synthetic native ACT direction.';
  const NOTES = 'My synthetic native ACT notes survive offline.';
  const WRITING = 'Synthetic ACT smoke: I put the draft aside when I feel tense.';
  // Deliberate multilingual synthetic fixture; the value is authored, not inferred.
  const VALUE = 'Synthetic native ACT value : être présente avec mes proches 🌿';
  let credential = false;
  async function waitFor(probe, label) {
    state.phase = label;
    for (let count = 0; count < 200; count++) { const result = probe(); if (result) return result; await pause(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  async function mustFail(command, args, expected) {
    let refused = false;
    try { await invoke(command, args); }
    catch (error) { if (!expected.includes(error?.code)) throw error; refused = true; }
    if (!refused) throw new Error(`${command} accepted an invalidated operation`);
  }
  (async () => {
    try {
      await waitFor(() => button('CBT & ACT Exercises'), 'ready app');
      if ((await invoke('cbt_practices')).length) throw new Error('ACT fixture requires its own empty journal');
      state.phase = 'connect deterministic provider';
      // This intentionally non-credential is accepted only by the debug fixture.
      await invoke('save_openai_key', { key: 'sk-' + 'synthetic-smoke-key-00000000000000000000' });
      credential = true;
      const current = await invoke('openai_status');
      if (current.check !== 'accepted') throw new Error(`Synthetic native provider check: ${current.check}`);
      const model = current.selectedModel ?? current.models[0]?.id;
      if (!model) throw new Error('Synthetic native model is unavailable');
      await invoke('select_openai_model', { model });
      const status = await invoke('cbt_analysis_status', { approach: 'act' });
      if (!status.enabled || !status.ready) throw new Error('ACT evaluation gate is not ready');
      state.phase = 'save synthetic journal source';
      const source = await invoke('save_entry', { entry: {
        id: crypto.randomUUID(), date: '2026-12-03', slot: 'morning', revision: 0,
        title: 'Synthetic native ACT source', mood: null, energy: null, pride: null, progress: null,
        createdTimeZone: 'Europe/Paris', includeInInsights: true,
        document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: WRITING }] }] },
      } });
      const selections = [{ entryId: source.id, revision: source.revision, field: 'writing' }];
      state.phase = 'invalidate changed approach and prepare exact consent';
      const first = await invoke('prepare_cbt_journal_analysis', { model, selections, approach: 'act' });
      await invoke('prepare_cbt_journal_analysis', { model, selections, approach: 'both' });
      await mustFail('send_cbt_journal_analysis', { id: first.id }, ['aiCancelled']);
      await invoke('cancel_cbt_journal_analysis');
      const preview = await invoke('prepare_cbt_journal_analysis', { model, selections, approach: 'act' });
      if (preview.approach !== 'act' || preview.manifest.sources.length !== 1 || preview.manifest.sources[0].text !== WRITING) throw new Error('Consent did not retain the exact approach and source');
      state.phase = 'send deterministic ACT request';
      const result = await invoke('send_cbt_journal_analysis', { id: preview.id });
      if (result.approach !== 'act' || result.acuteSupport || result.hypotheses.length !== 1 || result.hypotheses[0].exercises.length > 2) throw new Error('Native ACT output violated its method or bounds');
      if ((await invoke('guided_exercises')).length || (await invoke('cbt_practices')).length) throw new Error('Displaying analysis created a record');
      state.phase = 'accept ACT hypothesis and retry';
      const request = { id: result.id, candidate: 0, target: TARGET, date: source.date, exercise: 'actValuesAction', operationId: crypto.randomUUID() };
      const accepted = await invoke('accept_cbt_journal_analysis', { request });
      const retry = await invoke('accept_cbt_journal_analysis', { request });
      if (accepted.practice.id !== retry.practice.id || accepted.attempt.guided.id !== retry.attempt.guided.id) throw new Error('ACT acceptance retry duplicated a record');
      const firstRecord = accepted.attempt.guided;
      if (Object.values(firstRecord.answers).some(Boolean) || firstRecord.templateId !== 'act.values-action.v1') throw new Error('ACT acceptance inferred an answer or value');
      const authored = await invoke('save_guided_exercise', { exercise: {
        ...firstRecord, step: 'value', status: 'paused', answers: { ...firstRecord.answers, value: VALUE, action: 'Send one synthetic fictional message.' },
      } });
      if ((await invoke('cbt_action_plans')).length) throw new Error('Writing an ACT action created a plan automatically');
      state.phase = 'create explicit independent ACT action';
      const actionRequest = { guidedId: authored.id, revision: authored.revision, operationId: crypto.randomUUID(), step: 'Send one synthetic fictional message after explicit review.' };
      const plan = await invoke('create_action_from_guided', { request: actionRequest });
      const samePlan = await invoke('create_action_from_guided', { request: actionRequest });
      if (plan.id !== samePlan.id || plan.guidedExerciseId !== authored.id || plan.sessionId !== null || plan.outcome !== null) throw new Error('ACT action ownership or idempotency changed');
      await mustFail('create_action_from_guided', { request: { ...actionRequest, step: 'A different synthetic action cannot reuse this operation.' } }, ['conflict']);
      await invoke('save_cbt_action_plan', { plan: { ...plan, outcome: 'notYet', observation: 'A separate synthetic observation; no value was achieved or failed.' } });
      const path = await invoke('save_cbt_practice', { practice: { ...accepted.practice, notes: NOTES } });
      state.phase = 'create a distinct later ACT attempt';
      const laterArgs = { id: path.id, revision: path.revision, date: '2026-12-04', exercise: 'actPresentMoment', operationId: crypto.randomUUID() };
      const later = await invoke('create_cbt_practice_attempt', laterArgs);
      const sameLater = await invoke('create_cbt_practice_attempt', laterArgs);
      if (later.guided.id !== sameLater.guided.id || later.guided.id === authored.id || Object.values(later.guided.answers).some(Boolean)) throw new Error('The later ACT attempt copied or duplicated answers');
      await mustFail('create_cbt_practice_attempt', { ...laterArgs, date: '2026-12-05' }, ['conflict']);
      await invoke('save_guided_exercise', { exercise: { ...later.guided, status: 'paused', answers: { ...later.guided.answers, anchor: 'A synthetic blue cup on the table.' } } });
      const attempts = await invoke('cbt_practice_attempts', { id: path.id });
      if (attempts.length !== 3 || attempts.filter(item => item.guided).length !== 2 || attempts.filter(item => item.plan?.id === plan.id).length !== 1 || attempts.some(item => [item.session, item.plan, item.guided].filter(Boolean).length !== 1)) throw new Error('ACT reflections and their independent plan were not linked separately');
      state.phase = 'remove synthetic provider';
      await invoke('remove_openai_key'); credential = false;
      if ((await invoke('cbt_analysis_status', { approach: 'act' })).ready) throw new Error('Offline continuation still depends on a provider');
      Object.assign(state, { ok: true, exactConsent: true, changedApproachRefused: true, syntheticRequests: 1, acceptanceRetry: true, changedRetryPayloadRefused: true, authoredValue: true, guidedAttempts: 2, linkedPlans: 1, explicitPlan: true, credentialRemoved: true });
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
