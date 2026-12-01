// Optional live smoke: the Python driver supplies a credential only through an inherited pipe.
// Every journal field here is fictional. Never invoke against an existing journal.
async function runJournalPracticeSmoke(key) {
  const state = (window.__ttdSmoke = { done: false, scenario: 'journal-practice-analysis' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  let savedKey = false;
  try {
    for (let i = 0; !document.querySelector('nav') && i < 200; i++) await pause(100);
    await invoke('save_openai_key', { key }); savedKey = true; key = '';
    await invoke('select_openai_model', { model: 'gpt-5.4-mini-2026-03-17' });
    const status = await invoke('cbt_analysis_status');
    if (!status.enabled || !status.ready) throw new Error('Analysis surface is not evaluated and ready');
    const date = await invoke('today');
    const source = { id: crypto.randomUUID(), date, slot: 'morning', revision: 0, mood: null, energy: null, pride: null, progress: null, createdTimeZone: 'Europe/Paris', includeInInsights: true };
    source.document = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'A fictional colleague paused before replying. This proves they think I am incompetent.' }] }] };
    let entry = await invoke('save_entry', { entry: source });
    const prepare = () => invoke('prepare_cbt_journal_analysis', { model: status.model, selections: [{ entryId: entry.id, revision: entry.revision, field: 'writing' }] });
    const cancelled = await prepare(); await invoke('cancel_cbt_journal_analysis');
    try { await invoke('send_cbt_journal_analysis', { id: cancelled.id }); throw new Error('Cancelled send succeeded'); }
    catch (error) { if (error.code !== 'aiCancelled') throw error; }
    const stale = await prepare();
    entry = await invoke('save_entry', { entry: { ...entry, title: 'A fictional revision race.' } });
    try { await invoke('send_cbt_journal_analysis', { id: stale.id }); throw new Error('Stale send succeeded'); }
    catch (error) { if (error.code !== 'conflict') throw error; }
    const preview = await prepare();
    const result = await invoke('send_cbt_journal_analysis', { id: preview.id });
    const index = result.hypotheses.findIndex(h => h.exercises.includes('thoughtRecord'));
    if (result.acuteSupport || result.stance !== 'explore' || index < 0) throw new Error('No usable evidence-checked hypothesis');
    if ((await invoke('cbt_practices')).length) throw new Error('Displaying a result created a path');
    const request = { id: result.id, candidate: index, target: 'My independently chosen fictional reflection target.', date: entry.date, exercise: 'thoughtRecord', operationId: crypto.randomUUID() };
    const created = await invoke('accept_cbt_journal_analysis', { request });
    const retried = await invoke('accept_cbt_journal_analysis', { request });
    if (created.practice.id !== retried.practice.id) throw new Error('Acceptance retry created a duplicate');
    const session = created.attempt.session;
    session.answers[0].text = 'An independently entered fictional native situation.';
    await invoke('save_cbt_session', { session: { ...session, status: 'paused' } });
    let path = await invoke('save_cbt_practice', { practice: { ...created.practice, notes: 'My fictional review note survives offline.' } });
    const operationId = crypto.randomUUID();
    const later = await invoke('create_cbt_practice_attempt', { id: path.id, revision: path.revision, date: entry.date, exercise: 'smallAction', operationId });
    await invoke('save_cbt_action_plan', { plan: { ...later.plan, outcome: 'notYet', observation: 'A fictional later observation, independent of the first worksheet.' } });
    if ((await invoke('cbt_practice_attempts', { id: path.id })).length !== 2) throw new Error('Later attempt missing');
    entry = await invoke('save_entry', { entry: { ...entry, includeInInsights: false } });
    try { await invoke('accept_cbt_journal_analysis', { request: { ...request, operationId: crypto.randomUUID() } }); throw new Error('Revoked-source acceptance succeeded'); }
    catch (error) { if (error.code !== 'conflict' && error.code !== 'cbt') throw error; }
    path = await invoke('cbt_practice', { id: path.id });
    if (path.analysis !== null || !path.notes.includes('survives offline')) throw new Error('Source permission did not preserve authored continuity');
    await invoke('clear_cbt_practice_analysis', { id: path.id, revision: path.revision });
    Object.assign(state, { ok: true, exactConsent: true, cancelledAndStaleRefused: true, liveRequests: 1, selectiveRetention: true, attempts: 2 });
  } catch (error) {
    Object.assign(state, { ok: false, error: error?.code ?? String(error) });
  } finally {
    key = '';
    try { if (savedKey) await invoke('remove_openai_key'); }
    catch { Object.assign(state, { ok: false, error: 'Test credential cleanup failed' }); }
    state.done = true;
  }
}
