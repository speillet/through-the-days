// Bounded CBT catalogue, independent dated attempts and encrypted recovery.
// run.sh supplies a disposable development journal; no provider is contacted.
(() => {
  const state = window.__ttdSmoke = { done: false, scenario: 'extended-cbt-library' };
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  async function waitFor(probe, label) {
    state.phase = label;
    for (let count = 0; count < 200; count++) { const value = await probe(); if (value) return value; await pause(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  const ordered = rows => [...rows].sort((a, b) => a.id.localeCompare(b.id));
  (async () => {
    try {
      (await waitFor(() => button('CBT & ACT Exercises'), 'ready app')).click();
      (await waitFor(() => button('Exercise library'), 'library')).click();
      for (const [title, templateId] of [['Coping estimate', 'cbt.coping-estimate.v1'], ['Positive evidence journal', 'cbt.positive-evidence.v1']]) {
        (await waitFor(() => button(`Preview ${title}`), 'preview')).click();
        const before = await invoke('guided_exercises');
        if (before.some(record => record.templateId === templateId)) throw new Error('Preview created an exercise');
        (await waitFor(() => button('Start CBT reflection'), 'start reflection')).click();
        await waitFor(() => document.querySelector('[aria-label="CBT reflection"] textarea'), 'native CBT form');
        (await waitFor(() => button('Pause'), 'pause reflection')).click();
        await waitFor(() => button(`Preview ${title}`), 'acknowledged pause and collection return');
        const record = (await invoke('guided_exercises')).find(record => record.templateId === templateId);
        if (!record || record.status !== 'paused') throw new Error('Manual CBT reflection did not save');
        // Deliberate multilingual synthetic authored text.
        await invoke('save_guided_exercise', { exercise: { ...record, answers: { ...record.answers, [record.step]: 'Synthetic native CBT: une observation nuancée 日本語 🌿' } } });
      }
      const request = { operationId: crypto.randomUUID(), target: 'A fictional concern for flexible native follow-up.', date: '2026-12-17', exercise: 'copingEstimate' };
      const first = await invoke('create_cbt_practice', { request });
      const operationId = crypto.randomUUID();
      await invoke('create_cbt_practice_attempt', { id: first.practice.id, revision: first.practice.revision, date: '2026-12-18', exercise: 'positiveEvidence', operationId });
      const attempts = await invoke('cbt_practice_attempts', { id: first.practice.id });
      if (attempts.length !== 2 || attempts.some(item => !item.guided || item.session || item.plan)) throw new Error('CBT guided attempts lost their typed dates');
      const source = first.attempt.guided;
      const planRequest = { guidedId: source.id, revision: source.revision, operationId: crypto.randomUUID(), step: 'A fictional optional, manageable step.' };
      const plan = await invoke('create_action_from_guided', { request: planRequest });
      const retry = await invoke('create_action_from_guided', { request: planRequest });
      if (plan.id !== retry.id || (await invoke('cbt_action_plans')).length !== 1) throw new Error('Explicit plan was duplicated');
      const prior = ordered(await invoke('guided_exercises'));
      const trashed = prior[0];
      await invoke('trash_guided_exercise', { id: trashed.id, revision: trashed.revision });
      const restored = await invoke('restore_guided_exercise', { id: trashed.id });
      if (JSON.stringify(restored.answers) !== JSON.stringify(trashed.answers)) throw new Error('Trash changed authored answers');
      const snapshot = ordered(await invoke('guided_exercises'));
      const histories = await Promise.all(snapshot.map(record => invoke('guided_exercise_history', { id: record.id }))); 
      await invoke('set_backup_passphrase', { passphrase: 'synthetic-cbt-library-harbour', remember: false });
      await invoke('backup_now');
      const backup = (await invoke('list_backups'))[0];
      await invoke('save_guided_exercise', { exercise: { ...snapshot[0], answers: { ...snapshot[0].answers, [snapshot[0].step]: 'A later synthetic edit.' } } });
      const result = await invoke('restore_backup', { source: { kind: 'registered', name: backup.name }, passphrase: 'synthetic-cbt-library-harbour', withoutSafetyBackup: false });
      if (!result.safetyBackup || JSON.stringify(ordered(await invoke('guided_exercises'))) !== JSON.stringify(snapshot)) throw new Error('Encrypted CBT recovery lost acknowledged records');
      if (JSON.stringify(await Promise.all(snapshot.map(record => invoke('guided_exercise_history', { id: record.id })))) !== JSON.stringify(histories) || (await invoke('list_entries')).length) throw new Error('Missing history or unexpected journal mutation');
      Object.assign(state, { done: true, ok: true, templates: 2, typedDatedAttempts: true, explicitPlanRetry: true, trash: true, encryptedRecovery: true, safetyBackup: true });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: error?.code ?? String(error) }); }
  })();
})();
