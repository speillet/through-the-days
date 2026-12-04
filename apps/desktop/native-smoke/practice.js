// Native offline creation/recovery of a practice container and separate dated attempts.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'practice' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  async function waitFor(probe, label) {
    for (let i = 0; i < 200; i++) { const result = probe(); if (result) return result; await sleep(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  (async () => {
    try {
      await waitFor(() => button('CBT & ACT Exercises'), 'ready app');
      const paths = await invoke('cbt_practices');
      let path = paths.find(p => p.target === 'A fictional native practice target.');
      const recovery = !!path;
      if (!path) {
        const request = { operationId: crypto.randomUUID(), target: 'A fictional native practice target.', date: '2026-11-24', exercise: 'smallAction' };
        const created = await invoke('create_cbt_practice', { request }); path = created.practice;
        const retry = await invoke('create_cbt_practice', { request });
        if (retry.practice.id !== path.id) throw new Error('Creation was duplicated');
        await invoke('save_cbt_action_plan', { plan: { ...created.attempt.plan, outcome: 'notYet' } });
        path = await invoke('save_cbt_practice', { practice: { ...path, notes: 'A fictional note kept across native launches.' } });
        const operationId = crypto.randomUUID();
        await invoke('create_cbt_practice_attempt', { id: path.id, revision: path.revision, date: '2026-11-26', exercise: 'smallAction', operationId });
        await invoke('create_cbt_practice_attempt', { id: path.id, revision: path.revision, date: '2026-11-26', exercise: 'smallAction', operationId });
      }
      const attempts = await invoke('cbt_practice_attempts', { id: path.id });
      if (attempts.length !== 2 || attempts[0].plan.outcome !== 'notYet' || attempts[1].plan.outcome !== null) throw new Error('Attempt outcomes or identities changed');
      button('CBT & ACT Exercises').click();
      (await waitFor(() => button('Practice paths'), 'practice tab')).click();
      (await waitFor(() => button('Open practice path'), 'saved path')).click();
      await waitFor(() => [...document.querySelectorAll('textarea')].some(el => el.value === path.notes), 'persisted path notes');
      await waitFor(() => [...document.querySelectorAll('button')].filter(el => text(el) === 'Open saved attempt').length === 2, 'separate attempts');
      Object.assign(state, { done: true, ok: true, recovery, offlinePractice: true, attempts: 2 });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: String(error) }); }
  })();
})();
