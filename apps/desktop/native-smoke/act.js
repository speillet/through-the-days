// Four manual native templates, histories/trash and real encrypted recovery.
// run.sh supplies only temporary data/backup folders and the debug-only fixture.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'act-manual-encrypted-recovery' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  const templates = [
    { id: 'act.defusion.v1', keys: ['thought', 'context', 'noticing', 'next'] },
    { id: 'act.present-moment.v1', keys: ['anchor', 'noticed', 'next'] },
    { id: 'act.acceptance.v1', keys: ['experience', 'willingness', 'noticed', 'next'] },
    { id: 'act.values-action.v1', keys: ['context', 'value', 'action', 'adaptation', 'review'] },
  ];
  const PASSPHRASE = 'synthetic-act-backup-harbour';
  async function waitFor(probe, label) {
    state.phase = label;
    for (let count = 0; count < 200; count++) { const result = probe(); if (result) return result; await pause(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  const order = rows => [...rows].sort((a, b) => a.id.localeCompare(b.id));
  (async () => {
    try {
      await waitFor(() => button('CBT & ACT Exercises'), 'ready app');
      if ((await invoke('cbt_analysis_status', { approach: 'act' })).ready) throw new Error('Manual native ACT requires no provider');
      const plansBefore = await invoke('cbt_action_plans');
      const created = [];
      for (const template of templates) {
        state.phase = `manual ${template.id}`;
        const request = {
          id: crypto.randomUUID(), date: '2026-12-03', sourceEntryId: null,
          templateId: template.id, revision: 0, step: template.keys[0], status: 'inProgress',
          answers: Object.fromEntries(template.keys.map(key => [key, ''])),
          createdAt: 0, updatedAt: 0, completedAt: null, includeInInsights: true,
        };
        const record = await invoke('save_guided_exercise', { exercise: request });
        const retry = await invoke('save_guided_exercise', { exercise: request });
        if (record.id !== retry.id || record.revision !== retry.revision) throw new Error('An acknowledged manual save was duplicated');
        // Deliberate multilingual synthetic fixture, independent of AI or journal prose.
        const ownWords = 'Synthetic native manual ACT : une réponse personnelle et facultative 🌿';
        const saved = await invoke('save_guided_exercise', { exercise: {
          ...record, step: template.keys[1], status: 'paused', answers: { ...record.answers, [template.keys[0]]: ownWords },
        } });
        if ((await invoke('guided_exercise_history', { id: saved.id })).length !== 2) throw new Error('Manual ACT history did not retain acknowledged revisions');
        created.push(saved);
      }
      if ((await invoke('cbt_action_plans')).length !== plansBefore.length) throw new Error('Manual ACT answers automatically created a plan');
      state.phase = 'guided trash and restore';
      const trashed = created[2];
      await invoke('trash_guided_exercise', { id: trashed.id, revision: trashed.revision });
      const trash = (await invoke('guided_trash')).find(item => item.exercise.id === trashed.id);
      if (!trash || trash.expiresAt - trash.deletedAt !== 30 * 86400) throw new Error('Manual ACT trash retention is incorrect');
      const restored = await invoke('restore_guided_exercise', { id: trashed.id });
      if (restored.createdAt !== trashed.createdAt || JSON.stringify(restored.answers) !== JSON.stringify(trashed.answers)) throw new Error('Restoring ACT trash changed authored records');

      const prior = order(await invoke('guided_exercises'));
      const priorPath = await invoke('cbt_practices');
      const priorPlans = await invoke('cbt_action_plans');
      const priorHistory = new Map(await Promise.all(prior.map(async record => [record.id, await invoke('guided_exercise_history', { id: record.id })])));
      if (prior.length !== 6 || priorPath.length !== 1 || priorPlans.length !== 1) throw new Error('The isolated ACT fixture has unexpected record counts');
      const priorAttempts = await invoke('cbt_practice_attempts', { id: priorPath[0].id });
      state.phase = 'publish registered encrypted ACT backup';
      await invoke('set_backup_passphrase', { passphrase: PASSPHRASE, remember: false });
      await invoke('backup_now');
      const backup = (await invoke('list_backups'))[0];
      if (!backup?.name) throw new Error('The native ACT backup was not published and registered');
      const changed = await invoke('save_guided_exercise', { exercise: {
        ...prior[0], answers: { ...prior[0].answers, [Object.keys(prior[0].answers)[0]]: 'A synthetic post-backup edit that recovery must not silently retain.' },
      } });
      state.phase = 'reject wrong-passphrase restore without writes';
      let refused = false;
      try { await invoke('restore_backup', { source: { kind: 'registered', name: backup.name }, passphrase: 'synthetic-wrong-passphrase', withoutSafetyBackup: false }); }
      catch (error) { if (error?.code !== 'restore') throw error; refused = true; }
      if (!refused || JSON.stringify(await invoke('guided_exercise', { id: changed.id })) !== JSON.stringify(changed)) throw new Error('Failed encrypted restore altered the live ACT record');
      state.phase = 'restore encrypted ACT snapshot with safety backup';
      const result = await invoke('restore_backup', { source: { kind: 'registered', name: backup.name }, passphrase: PASSPHRASE, withoutSafetyBackup: false });
      if (!result.safetyBackup || JSON.stringify(order(await invoke('guided_exercises'))) !== JSON.stringify(prior)) throw new Error('Encrypted ACT recovery lost acknowledged records or skipped safety protection');
      if (JSON.stringify(await invoke('cbt_practices')) !== JSON.stringify(priorPath) || JSON.stringify(await invoke('cbt_action_plans')) !== JSON.stringify(priorPlans)) throw new Error('Encrypted recovery changed ACT paths or independently owned plans');
      if (JSON.stringify(await invoke('cbt_practice_attempts', { id: priorPath[0].id })) !== JSON.stringify(priorAttempts)) throw new Error('Encrypted recovery changed typed ACT attempt associations');
      for (const original of prior) {
        if (JSON.stringify(await invoke('guided_exercise_history', { id: original.id })) !== JSON.stringify(priorHistory.get(original.id))) throw new Error('Encrypted ACT recovery changed acknowledged correction history');
      }
      window.dispatchEvent(new Event('journal-changed'));
      button('CBT & ACT Exercises').click();
      (await waitFor(() => button('ACT reflections'), 'ACT collection')).click();
      await waitFor(() => [...document.querySelectorAll('button')].filter(item => text(item) === 'Resume ACT reflection').length === 6, 'all native ACT reflections');
      Object.assign(state, { done: true, ok: true, manualTemplates: 4, guidedRecords: 6, saveRetry: true, history: true, thirtyDayTrash: true, encryptedRecovery: true, wrongPassphraseUnchanged: true, safetyBackup: true, typedPathAndPlan: true });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: error?.code ?? String(error) }); }
  })();
})();
