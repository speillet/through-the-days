// Restart the disposable journal written by cbt-library.js.
(() => {
  const state = window.__ttdSmoke = { done: false, scenario: 'extended-cbt-library-restart' };
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  async function waitFor(probe) {
    for (let count = 0; count < 200; count++) { const result = probe(); if (result) return result; await new Promise(resolve => setTimeout(resolve, 100)); }
    throw new Error('Timed out reopening native CBT library');
  }
  (async () => {
    try {
      (await waitFor(() => button('CBT & ACT Exercises'))).click();
      (await waitFor(() => button('Exercise library'))).click();
      const records = await invoke('guided_exercises');
      if (records.length !== 4 || records.filter(record => Object.values(record.answers).some(answer => answer.startsWith('Synthetic native CBT:'))).length !== 2) throw new Error('Native authored CBT answers did not recover');
      await waitFor(() => [...document.querySelectorAll('button')].filter(item => text(item) === 'Resume CBT reflection').length === 4);
      const path = (await invoke('cbt_practices'))[0];
      const attempts = await invoke('cbt_practice_attempts', { id: path.id });
      const guided = attempts.filter(item => item.guided).map(item => item.guided);
      if (guided.length !== 2 || !guided.some(record => record.templateId === 'cbt.coping-estimate.v1' && record.date === '2026-12-17') || !guided.some(record => record.templateId === 'cbt.positive-evidence.v1' && record.date === '2026-12-18')) throw new Error('Native dated CBT attempts did not recover');
      if ((await invoke('cbt_action_plans')).length !== 1 || attempts.filter(item => item.plan).length !== 1 || (await invoke('list_entries')).length) throw new Error('Native plan ownership or journal independence changed');
      Object.assign(state, { done: true, ok: true, authoredAnswers: true, savedVersions: true, datedAttempts: true, independentPlan: true, nativeCollection: true });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: error?.code ?? String(error) }); }
  })();
})();
