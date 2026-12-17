import { describe, expect, it } from 'vitest';
import { createMemoryApi, createMemoryStorage, MEMORY_STORAGE_KEY } from './memory';
import { ACT_TEMPLATES, GUIDED_TEMPLATES, newGuidedExercise } from '../domain/guided';
import { newThoughtRecord } from '../domain/cbt';
import { newDraft } from '../domain/entry';
import type { CbtAnalysisOutput } from './practice-types';

const NOW = new Date('2026-12-03T10:00:00Z');
const setup = () => {
  const storage = createMemoryStorage();
  const api = createMemoryApi({ storage, now: () => NOW });
  return { api, storage, reopen: () => createMemoryApi({ storage, now: () => NOW }) };
};

describe('bounded guided records through JournalApi', () => {
  it('keeps the expanded manual choices outside the evaluated AI suggestion vocabulary', async () => {
    const hypothesis = {
      kind: 'prediction' as const, recurring: false,
      evidence: [{ source: 'source-1', quote: 'A fictional concern about tomorrow.' }], qualifying: [],
      cycle: { situation: null, thought: null, feeling: null, response: null, shortTerm: null, longerTerm: null },
      exercises: ['copingEstimate' as const],
    };
    const api = createMemoryApi({ journalAnalysis: { model: 'synthetic-model', respond: async () => ({ acuteSupport: false, stance: 'explore', hypotheses: [hypothesis] }) } });
    const source = await api.saveEntry({ ...newDraft('2026-12-17', 'morning', 'Europe/Paris'), document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'A fictional concern about tomorrow.' }] }] } });
    const choices = [{ entryId: source.id, revision: source.revision, field: 'writing' as const }];
    const preview = await api.prepareCbtJournalAnalysis('synthetic-model', choices, 'cbt');
    await expect(api.sendCbtJournalAnalysis(preview.id)).rejects.toMatchObject({ code: 'aiInvalidOutput' });
    expect(await api.cbtPractices()).toEqual([]);
    expect(await api.guidedExercises()).toEqual([]);
  });
  it('uses guided CBT attempts on separate dates while preserving the original seven-answer worksheet', async () => {
    const api = createMemoryApi();
    const legacy = await api.saveCbtSession(newThoughtRecord('2026-12-17'));
    const request = { operationId: crypto.randomUUID(), target: 'A fictional concern to revisit.', date: '2026-12-17', exercise: 'copingEstimate' as const };
    const first = await api.createCbtPractice(request);
    expect(first.attempt.guided).toMatchObject({ templateId: 'cbt.coping-estimate.v1', date: request.date });
    expect(first.attempt.session).toBeNull();
    expect(first.attempt.plan).toBeNull();
    const operation = crypto.randomUUID();
    const later = await api.createCbtPracticeAttempt(first.practice.id, first.practice.revision, '2026-12-18', 'positiveEvidence', operation);
    expect(later.guided).toMatchObject({ templateId: 'cbt.positive-evidence.v1', date: '2026-12-18' });
    expect(later.guided!.id).not.toBe(first.attempt.guided!.id);
    await expect(api.createCbtPracticeAttempt(first.practice.id, first.practice.revision, '2026-12-18', 'positiveEvidence', operation)).resolves.toEqual(later);
    expect(await api.cbtActionPlans()).toEqual([]);
    expect(await api.cbtSession(legacy.id)).toEqual(legacy);
    expect((await api.cbtSession(legacy.id)).answers).toHaveLength(7);
  });
  it('accepts a person-chosen ACT template beyond the two AI proposals and scrubs only generated source material', async () => {
    // Deliberate multilingual fixture.
    const storage = createMemoryStorage();
    const output: CbtAnalysisOutput = { acuteSupport: false, stance: 'explore', hypotheses: [{
      kind: 'actExperience', recurring: false, evidence: [{ source: 'source-1', quote: 'A fictional thought about being judged.' }], qualifying: [],
      cycle: { situation: null, thought: null, feeling: null, response: null, shortTerm: null, longerTerm: null },
      exercises: ['actDefusion', 'actPresentMoment'],
    }] };
    const api = createMemoryApi({ storage, now: () => NOW, journalAnalysis: { model: 'synthetic-act-model', respond: async () => output } });
    const source = await api.saveEntry({ ...newDraft('2026-12-03', 'morning', 'Europe/Paris'), document: { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'A fictional thought about being judged.' }] }] } });
    const preview = await api.prepareCbtJournalAnalysis('synthetic-act-model', [{ entryId: source.id, revision: source.revision, field: 'writing' }], 'act');
    const result = await api.sendCbtJournalAnalysis(preview.id);
    await expect(api.acceptCbtJournalAnalysis({ id: result.id, candidate: 0, target: 'A fictional chosen target.', date: '2026-12-03', exercise: 'smallAction', operationId: crypto.randomUUID() })).rejects.toMatchObject({ code: 'aiInvalidOutput' });
    const created = await api.acceptCbtJournalAnalysis({ id: result.id, candidate: 0, target: 'A fictional chosen target.', date: '2026-12-03', exercise: 'actValuesAction', operationId: crypto.randomUUID() });
    expect(created.practice.analysis?.hypothesis.exercises).toEqual(['actDefusion', 'actPresentMoment']);
    expect(created.attempt.guided?.templateId).toBe('act.values-action.v1');
    expect(created.attempt.guided?.answers.value).toBe('');
    const authored = await api.saveGuidedExercise({ ...created.attempt.guided!, answers: { ...created.attempt.guided!.answers, value: 'Une direction choisie de patience.' } });
    await api.trashEntry(source.id, source.revision);
    await api.deleteEntryPermanently(source.id);
    expect((await api.cbtPractice(created.practice.id)).analysis).toBeNull();
    expect((await api.cbtPracticeHistory(created.practice.id)).every((version) => version.analysis === null)).toBe(true);
    expect((await api.guidedExercise(authored.id)).answers.value).toBe('Une direction choisie de patience.');
    await api.clearCbtPracticeAnalysis(created.practice.id, created.practice.revision);
    expect((await api.guidedExercise(authored.id)).answers.value).toBe('Une direction choisie de patience.');
  });
  it('saves every approved template and preserves multilingual partial answers, timestamps and legacy records', async () => {
    const { api, reopen } = setup();
    const legacy = await api.saveCbtSession(newThoughtRecord('2026-12-03'));
    // Deliberate multilingual fixture.
    for (const template of GUIDED_TEMPLATES) {
      const draft = newGuidedExercise(template, '2026-12-03');
      draft.answers[template.steps[0].key] = 'Une réflexion fictive. 日本語 🌿';
      draft.status = 'paused';
      const saved = await api.saveGuidedExercise(draft);
      expect(saved).toMatchObject({ templateId: template.id, revision: 1, status: 'paused', completedAt: null });
      expect(saved.createdAt).toBe(NOW.getTime() / 1000);
      await expect(reopen().guidedExercise(saved.id)).resolves.toEqual(saved);
      await expect(api.guidedExerciseHistory(saved.id)).resolves.toEqual([saved]);
    }
    await expect(reopen().cbtSession(legacy.id)).resolves.toEqual(legacy);
    expect(legacy.answers).toHaveLength(7);
    await expect(api.listEntries()).resolves.toEqual([]);
  });

  it('rejects unknown versions, keys and stale revisions without changing acknowledged answers', async () => {
    const { api } = setup();
    const saved = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03'));
    for (const changed of [
      { ...saved, templateId: 'act.defusion.v999' },
      { ...saved, answers: { ...saved.answers, invented: 'Synthetic unsupported answer.' } },
      { ...saved, step: 'invented' },
      { ...saved, unexpected: 'Synthetic extra field.' },
    ]) await expect(api.saveGuidedExercise(changed)).rejects.toMatchObject({ code: 'cbt' });
    const edited = await api.saveGuidedExercise({ ...saved, answers: { ...saved.answers, thought: 'A fictional revised thought.' } });
    await expect(api.saveGuidedExercise({ ...saved, answers: { ...saved.answers, thought: 'A stale competing answer.' } })).rejects.toMatchObject({ code: 'conflict' });
    await expect(api.guidedExercise(saved.id)).resolves.toEqual(edited);
    await expect(api.guidedExerciseHistory(saved.id)).resolves.toEqual([saved, edited]);
  });

  it('returns the original acknowledgement on an unchanged save retry and never duplicates history', async () => {
    const { api } = setup();
    const input = newGuidedExercise(ACT_TEMPLATES[2], '2026-12-03');
    const saved = await api.saveGuidedExercise(input);
    await expect(api.saveGuidedExercise(input)).resolves.toEqual(saved);
    const change = { ...saved, answers: { ...saved.answers, experience: 'A fictional feeling.' } };
    const updated = await api.saveGuidedExercise(change);
    await expect(api.saveGuidedExercise(change)).resolves.toEqual(updated);
    await expect(api.guidedExerciseHistory(saved.id)).resolves.toEqual([saved, updated]);
  });

  it('retains authored history through trash/restore and removes it permanently without deleting the independent action', async () => {
    const { api, reopen } = setup();
    const source = await api.saveEntry(newDraft('2026-12-03', 'morning', 'Europe/Paris'));
    const first = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[3], '2026-12-03', source.id));
    const edited = await api.saveGuidedExercise({ ...first, answers: { ...first.answers, value: 'A fictional personally chosen direction.' } });
    const request = { guidedId: edited.id, revision: edited.revision, operationId: crypto.randomUUID(), step: 'A fictional finite step.' };
    const plan = await api.createActionFromGuided(request);
    await expect(api.createActionFromGuided(request)).resolves.toEqual(plan);
    await expect(api.createActionFromGuided({ ...request, step: 'A different step using the same operation.' })).rejects.toMatchObject({ code: 'conflict' });
    await api.trashGuidedExercise(edited.id, edited.revision);
    expect((await api.guidedTrash())[0].exercise).toEqual(edited);
    const restored = await api.restoreGuidedExercise(edited.id);
    expect(restored.createdAt).toBe(first.createdAt);
    expect((await api.guidedExerciseHistory(edited.id))).toHaveLength(3);
    await api.trashGuidedExercise(restored.id, restored.revision);
    await api.deleteGuidedExercise(restored.id);
    await expect(api.guidedExerciseHistory(restored.id)).rejects.toMatchObject({ code: 'notFound' });
    await expect(reopen().cbtActionPlan(plan.id)).resolves.toEqual(plan);
    await expect(reopen().listEntries()).resolves.toEqual([source]);
  });

  it('keeps new dated ACT attempts separate and refuses a deleted-attempt retry', async () => {
    const { api } = setup();
    const operationId = crypto.randomUUID();
    const request = { operationId, target: 'A fictional chosen reflection target.', date: '2026-12-03', exercise: 'actDefusion' as const };
    const first = await api.createCbtPractice(request);
    await expect(api.createCbtPractice(request)).resolves.toEqual(first);
    const later = await api.createCbtPracticeAttempt(first.practice.id, first.practice.revision, '2026-12-03', 'actValuesAction', crypto.randomUUID());
    expect(later.guided?.id).not.toBe(first.attempt.guided?.id);
    expect(later.guided?.templateId).toBe('act.values-action.v1');
    expect(first.attempt.session).toBeNull();
    expect(first.attempt.plan).toBeNull();
    expect(await api.cbtPracticeAttempts(first.practice.id)).toHaveLength(2);
    await api.trashGuidedExercise(first.attempt.guided!.id, first.attempt.guided!.revision);
    await api.deleteGuidedExercise(first.attempt.guided!.id);
    await expect(api.createCbtPractice(request)).rejects.toMatchObject({ code: 'notFound' });
    expect(await api.cbtPracticeAttempts(first.practice.id)).toEqual([later]);
  });

  it('keeps no duplicate action text after permanent plan deletion while preserving retry identity through recovery', async () => {
    const { api, storage, reopen } = setup();
    const guided = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[3], '2026-12-03'));
    const request = { guidedId: guided.id, revision: guided.revision, operationId: crypto.randomUUID(), step: 'A fictional action authored only in the action preview.' };
    const plan = await api.createActionFromGuided(request);
    await api.trashCbtActionPlan(plan.id, plan.revision);
    await api.deleteCbtActionPlanPermanently(plan.id);
    const journal = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal;
    expect(JSON.stringify(journal)).not.toContain(request.step);
    expect(journal.guidedActions).toEqual([{ operationId: request.operationId, guidedId: guided.id, revision: guided.revision, planId: plan.id, fingerprint: expect.stringMatching(/^[\da-f]{64}$/) }]);
    expect(await api.guidedExercise(guided.id)).toEqual(guided);
    await expect(reopen().createActionFromGuided(request)).rejects.toMatchObject({ code: 'notFound' });
    await expect(api.createActionFromGuided({ ...request, step: 'A changed fictional preview.' })).rejects.toMatchObject({ code: 'conflict' });
    await api.chooseBackupFolder();
    await api.setBackupPassphrase('Synthetic action recovery passphrase.', false);
    await api.backupNow();
    const backup = (await api.listBackups())[0];
    await api.restoreBackup({ kind: 'registered', name: backup.name }, 'Synthetic action recovery passphrase.');
    await expect(reopen().createActionFromGuided(request)).rejects.toMatchObject({ code: 'notFound' });
    expect(await api.cbtActionPlans()).toEqual([]);
    expect(JSON.stringify(JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal)).not.toContain(request.step);
  });

  it('projects guided and plan evidence without inventing actions, wins or value completion and follows parent permissions', async () => {
    const { api } = setup();
    const source = await api.saveEntry(newDraft('2026-12-03', 'morning', 'Europe/Paris'));
    const guided = await api.saveGuidedExercise({ ...newGuidedExercise(ACT_TEMPLATES[3], '2026-12-03', source.id), status: 'completed', answers: { context: 'Fictional home life.', value: 'A fictional direction of patience.', action: '', adaptation: '', review: '' } });
    const plan = await api.createActionFromGuided({ guidedId: guided.id, revision: guided.revision, operationId: crypto.randomUUID(), step: 'A fictional manageable action.' });
    const evidence = await api.cbtEvidence('2026-12-01', '2026-12-07');
    expect(evidence).toMatchObject({ started: 1, completed: 1, guided: [{ id: guided.id, title: 'What matters, one small step', excerpt: 'A fictional direction of patience.' }], plans: [{ id: plan.id, outcome: null }] });
    const report = await api.readingReport({ from: '2026-12-01', to: '2026-12-07' });
    expect(report).toMatchObject({ actions: 0, wins: 0 });
    await api.saveGuidedExercise({ ...guided, includeInInsights: false });
    expect(await api.cbtEvidence('2026-12-01', '2026-12-07')).toMatchObject({ started: 0, completed: 0, guided: [], plans: [] });
    expect((await api.guidedExercise(guided.id)).answers.value).toBe('A fictional direction of patience.');
    expect((await api.cbtActionPlan(plan.id)).outcome).toBeNull();
  });

  it('recovers guided-only records and rejects an unknown template in a backup before replacing current answers', async () => {
    const { api, storage } = setup();
    const saved = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03'));
    await api.chooseBackupFolder();
    await api.setBackupPassphrase('Synthetic recovery passphrase.', false);
    await api.backupNow();
    const backup = (await api.listBackups())[0];
    const changed = await api.saveGuidedExercise({ ...saved, answers: { ...saved.answers, thought: 'A fictional later answer.' } });
    await api.restoreBackup({ kind: 'registered', name: backup.name }, 'Synthetic recovery passphrase.');
    await expect(api.guidedExercise(saved.id)).resolves.toEqual(saved);
    const stored = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    stored.folder.find((item: { name: string }) => item.name === backup.name).snapshot.guidedExercises[0].record.templateId = 'act.unsupported.v99';
    storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    await expect(api.restoreBackup({ kind: 'registered', name: backup.name }, 'Synthetic recovery passphrase.')).rejects.toMatchObject({ code: 'restore' });
    await expect(api.guidedExercise(saved.id)).resolves.toEqual(saved);
    expect(changed.revision).toBe(2);
  });

  it('purges expired guided answers/history after 30 days while keeping an independent plan', async () => {
    const { api, storage } = setup();
    const guided = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03'));
    const plan = await api.createActionFromGuided({ guidedId: guided.id, revision: guided.revision, operationId: crypto.randomUUID(), step: 'A fictional independent finite step.' });
    await api.trashGuidedExercise(guided.id, guided.revision);
    const later = createMemoryApi({ storage, now: () => new Date(NOW.getTime() + 30 * 86_400_000) });
    await later.purgeExpiredTrash();
    expect(await later.guidedTrash()).toEqual([]);
    await expect(later.guidedExerciseHistory(guided.id)).rejects.toMatchObject({ code: 'notFound' });
    expect(await later.cbtActionPlan(plan.id)).toEqual(plan);
  });

  it.each(['permanent deletion', 'expired trash'] as const)('refuses original draft resurrection after %s and backup recovery using only opaque identities', async (mode) => {
    const { api, storage, reopen } = setup();
    const input = { ...newGuidedExercise(ACT_TEMPLATES[3], '2026-12-03'), answers: { value: 'A fictional private direction that belongs only to this reflection.' } };
    const saved = await api.saveGuidedExercise(input);
    await api.trashGuidedExercise(saved.id, saved.revision);
    const current = mode === 'expired trash'
      ? createMemoryApi({ storage, now: () => new Date(NOW.getTime() + 30 * 86_400_000) }) : api;
    if (mode === 'expired trash') await current.purgeExpiredTrash();
    else await current.deleteGuidedExercise(saved.id);
    await expect(current.saveGuidedExercise(input)).rejects.toMatchObject({ code: 'notFound' });
    await expect(reopen().saveGuidedExercise({ ...input, answers: { value: 'A changed fictional direction.' } })).rejects.toMatchObject({ code: 'notFound' });
    const journal = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal;
    expect(journal.guidedExerciseIds).toEqual([saved.id]);
    expect(journal.guidedExercises).toEqual([]);
    expect(journal.guidedHistory).toEqual({});
    expect(JSON.stringify(journal)).not.toContain(input.answers.value);
    await current.chooseBackupFolder();
    await current.setBackupPassphrase('Synthetic deleted-reflection recovery passphrase.', false);
    await current.backupNow();
    const backup = (await current.listBackups())[0];
    await current.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03'));
    await current.restoreBackup({ kind: 'registered', name: backup.name }, 'Synthetic deleted-reflection recovery passphrase.');
    await expect(reopen().saveGuidedExercise(input)).rejects.toMatchObject({ code: 'notFound' });
    expect(await current.guidedExercises()).toEqual([]);
    expect(JSON.stringify(JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal)).not.toContain(input.answers.value);
    await current.eraseAppData('ERASE');
    const erased = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal;
    expect(erased.guidedExerciseIds ?? []).toEqual([]);
    await expect(current.saveGuidedExercise(input)).resolves.toMatchObject({ id: input.id, revision: 1, answers: input.answers });
  });

  it('derives missing older preview guided identities before permanent deletion', async () => {
    const { api, storage, reopen } = setup();
    const input = newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03');
    const saved = await api.saveGuidedExercise(input);
    const stored = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    delete stored.journal.guidedExerciseIds;
    storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    const older = reopen();
    expect(await older.guidedExercise(saved.id)).toEqual(saved);
    await older.trashGuidedExercise(saved.id, saved.revision);
    await older.deleteGuidedExercise(saved.id);
    await expect(reopen().saveGuidedExercise(input)).rejects.toMatchObject({ code: 'notFound' });
    expect(JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!).journal.guidedExerciseIds).toEqual([saved.id]);
  });

  it.each(['malformed', 'duplicate', 'missing active identity'] as const)('refuses %s guided identity metadata before replacing acknowledged records', async (kind) => {
    const { api, storage } = setup();
    const saved = await api.saveGuidedExercise(newGuidedExercise(ACT_TEMPLATES[0], '2026-12-03'));
    await api.chooseBackupFolder();
    await api.setBackupPassphrase('Synthetic identity recovery passphrase.', false);
    await api.backupNow();
    const backup = (await api.listBackups())[0];
    const changed = await api.saveGuidedExercise({ ...saved, answers: { thought: 'A fictional acknowledged later answer.' } });
    const stored = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    stored.folder.find((item: { name: string }) => item.name === backup.name).snapshot.guidedExerciseIds =
      kind === 'malformed' ? ['not-a-guided-uuid'] : kind === 'duplicate' ? [saved.id, saved.id] : [];
    storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    await expect(api.restoreBackup({ kind: 'registered', name: backup.name }, 'Synthetic identity recovery passphrase.')).rejects.toMatchObject({ code: 'restore' });
    expect(await api.guidedExercise(changed.id)).toEqual(changed);
  });
});
