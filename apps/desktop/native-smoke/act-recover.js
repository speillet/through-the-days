// Real native restart after deterministic acceptance, and again after encrypted restore.
// Every launch requires the debug fixture so no real secret store is opened.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'act-offline-recover' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  async function waitFor(probe, label) {
    state.phase = label;
    for (let count = 0; count < 200; count++) { const value = probe(); if (value) return value; await pause(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  (async () => {
    try {
      await waitFor(() => button('CBT & ACT Exercises'), 'ready app');
      if ((await invoke('cbt_analysis_status', { approach: 'act' })).ready) throw new Error('Native ACT reopen must need no provider');
      const path = (await invoke('cbt_practices')).find(item => item.target === 'My independently chosen synthetic native ACT direction.');
      if (!path || path.notes !== 'My synthetic native ACT notes survive offline.' || path.analysis?.approach !== 'act') throw new Error('ACT path or provenance did not recover');
      const attempts = await invoke('cbt_practice_attempts', { id: path.id });
      if (attempts.length !== 3 || attempts.filter(item => item.guided).length !== 2 || attempts.filter(item => item.plan).length !== 1 || attempts.some(item => item.session || [item.plan, item.guided].filter(Boolean).length !== 1)) throw new Error('ACT reflections and their independently owned plan did not recover as distinct links');
      const values = attempts.find(item => item.guided?.templateId === 'act.values-action.v1')?.guided;
      const attention = attempts.find(item => item.guided?.templateId === 'act.present-moment.v1')?.guided;
      // Deliberate multilingual synthetic fixture remains authored in its original language.
      const expected = 'Synthetic native ACT value : être présente avec mes proches 🌿';
      if (!values || values.answers.value !== expected || !attention || attention.date !== '2026-12-04' || attention.answers.anchor !== 'A synthetic blue cup on the table.') throw new Error('Dated ACT answers did not recover');
      const plan = (await invoke('cbt_action_plans')).find(item => item.guidedExerciseId === values.id);
      if (!plan || plan.outcome !== 'notYet' || !plan.observation.startsWith('A separate synthetic observation') || !attempts.some(item => item.plan?.id === plan.id)) throw new Error('Independent ACT-origin plan did not recover');
      if ((await invoke('guided_exercise_history', { id: values.id })).length < 2) throw new Error('ACT answer history did not recover');
      button('CBT & ACT Exercises').click();
      (await waitFor(() => button('Practice paths'), 'practice collection')).click();
      (await waitFor(() => button('Open practice path'), 'saved ACT path')).click();
      await waitFor(() => [...document.querySelectorAll('textarea')].some(item => item.value === path.notes), 'saved ACT path notes');
      const attempt = await waitFor(() => [...document.querySelectorAll('li')].find(item => text(item.querySelector('h4')) === 'What matters, one small step'), 'typed ACT attempt');
      [...attempt.querySelectorAll('button')].find(item => text(item) === 'Open saved attempt').click();
      await waitFor(() => [...document.querySelectorAll('textarea')].some(item => item.value === expected), 'offline authored ACT value');
      Object.assign(state, { done: true, ok: true, withoutProvider: true, authoredValue: true, separateDates: true, guidedAttempts: 2, linkedPlans: 1, nativeAnswers: true, planOutcome: 'notYet', history: true });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: error?.code ?? String(error) }); }
  })();
})();
