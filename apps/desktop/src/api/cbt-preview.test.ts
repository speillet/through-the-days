import { describe, expect, it } from 'vitest';
import { createMemoryApi, createMemoryStorage } from './memory';
import { newActionPlan, newThoughtRecord } from '../domain/cbt';

describe('authored CBT records in the browser preview', () => {
  it('reopens a paused worksheet and its later reviewed action with their original history', async () => {
    const storage = createMemoryStorage();
    let now = new Date('2026-11-25T10:00:00Z');
    const api = createMemoryApi({ storage, now: () => now });
    const draft = newThoughtRecord('2026-11-25');
  // Multilingual fixture: synthetic text is preserved in its original language.
    draft.answers[0].text = 'Une situation fictive. 日本語';
    draft.status = 'paused';
    draft.step = 2;
    const session = await api.saveCbtSession(draft);
    const plan = newActionPlan(session.date, 'activation', 'Europe/Paris', session.id);
    plan.step = 'A fictional five-minute walk.';
    const saved = await api.saveCbtActionPlan(plan);
    now = new Date('2026-11-27T10:00:00Z');
    const reviewed = await api.saveCbtActionPlan({ ...saved, outcome: 'notYet', lesson: 'Try a smaller step.' });
    const reopened = createMemoryApi({ storage, now: () => now });
    expect(await reopened.cbtSession(session.id)).toEqual(session);
    expect(await reopened.cbtActionPlanHistory(plan.id)).toEqual([saved, reviewed]);
    expect(await reopened.listEntries()).toEqual([]);
  });
});

it('uses eligible CBT records in weekly evidence and invalidates generated text without changing notes', async () => {
  const api = createMemoryApi({ storage: createMemoryStorage(), now: () => new Date('2026-11-25T10:00:00Z') });
  const worksheet = await api.saveCbtSession({ ...newThoughtRecord('2026-11-25'), status: 'completed' });
  const plan = await api.saveCbtActionPlan({ ...newActionPlan('2026-11-26', 'activation', 'Europe/Paris', worksheet.id), step: 'A synthetic weekly step.', outcome: 'notYet' });
  await api.saveWeeklyNotes('2026-11-25', 'Synthetic authored notes.', 0);
  const generated = await api.generateWeeklySummary('2026-11-25');
  expect(generated).toMatchObject({ cbt: { started: 1, completed: 1, plans: [{ id: plan.id, outcome: 'notYet' }] } });
  await api.saveCbtActionPlan({ ...plan, lesson: 'A corrected synthetic lesson.' });
  expect(await api.weeklyReview('2026-11-25')).toMatchObject({ notes: 'Synthetic authored notes.', stale: true, summary: null });
  await api.saveCbtSession({ ...worksheet, includeInInsights: false });
  expect(await api.weeklyReview('2026-11-25')).toMatchObject({ cbt: { started: 0, completed: 0, worksheets: [], plans: [] } });
});

it('uses the preference time zone for first and later practice-created plans', async () => {
  const api = createMemoryApi({ storage: createMemoryStorage(), now: () => new Date('2026-12-02T10:00:00Z') });
  await api.setPreferences({ ...await api.getPreferences(), timeZone: 'America/New_York' });
  const first = await api.createCbtPractice({ operationId: crypto.randomUUID(), target: 'Synthetic locally scheduled action.', date: '2026-12-03', exercise: 'smallAction' });
  const later = await api.createCbtPracticeAttempt(first.practice.id, first.practice.revision, '2026-12-03', 'problemSolving', crypto.randomUUID());
  for (const attempt of [first.attempt, later]) {
    expect(attempt.plan).toMatchObject({ plannedTimeZone: 'America/New_York', reviewTimeZone: 'America/New_York' });
    const saved = await api.saveCbtActionPlan({ ...attempt.plan!, reviewLocalTime: '2026-12-03T09:00' });
    expect(saved.reviewAt).toBe(Date.parse('2026-12-03T14:00:00Z') / 1000);
  }
});
