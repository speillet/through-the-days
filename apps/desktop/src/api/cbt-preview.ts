import { createPracticePreview, purgePractice, type JournalAnalysisFixture, type PracticeSnapshot } from './practice-preview';
import { createGuidedPreview, saveGuidedPreview, purgeGuided, type GuidedSnapshot } from './guided-preview';
import { GUIDED_TEMPLATES, guidedTemplate, guidedExcerpt } from '../domain/guided';
import type { GuidedApi } from './guided-types';
import type { CbtPracticeApi } from './practice-types';
// Synthetic preview of the public CBT authority. It never calls a provider.
import type { CbtActionPlan, CbtApi, CbtSession, CbtEvidence } from './cbt-types';
import type { CommandError, Entry } from './types';
import { isIsoDate, isValidTimeZone } from '../domain/dates';

interface Stored<T> { record: T; trashedAt: number | null }
export interface CbtSnapshot extends PracticeSnapshot, GuidedSnapshot {
  preferences?: { timeZone: string };
  cbtSessions?: Stored<CbtSession>[];
  cbtPlans?: Stored<CbtActionPlan>[];
  cbtSessionHistory?: Record<string, CbtSession[]>;
  cbtPlanHistory?: Record<string, CbtActionPlan[]>;
}
type Access = <T>(work: (data: CbtSnapshot) => T, write?: boolean) => T;
const RETENTION = 30 * 86_400;
const MAX_REVISION = 4_294_967_295;
const clone = <T>(value: T): T => value === undefined ? value : JSON.parse(JSON.stringify(value)) as T;
function fail(code: CommandError['code']): never {
  const messages = {
    cbt: 'The exercise could not be saved. Check its answers and try again.',
    conflict: 'This entry has changed. Reopen it before saving to avoid overwriting another revision.',
    notFound: 'The entry is no longer available.',
    date: 'Choose a valid journal date in YYYY-MM-DD format.',
  };
  throw { code, message: messages[code as keyof typeof messages] ?? messages.cbt } satisfies CommandError;
}
function validate(record: CbtSession | CbtActionPlan) {
  if (!isIsoDate(record.date)) fail('date');
  if (!Number.isInteger(record.revision) || record.revision < 0 || record.revision >= MAX_REVISION) fail('cbt');
  if ('answers' in record) {
    if (!Array.isArray(record.answers) || record.answers.length !== 7 || !Number.isInteger(record.step) || record.step < 0 || record.step >= 7) fail('cbt');
    for (const [step, answer] of record.answers.entries()) {
      if (answer.text.length > 100_000 || answer.nextStep.length > 100_000 || (step !== 6 && answer.nextStep !== '') ||
          (answer.intensity !== null && (!Number.isInteger(answer.intensity) || answer.intensity < 0 || answer.intensity > 10 || ![1, 6].includes(step)))) fail('cbt');
    }
  } else {
    if (!isValidTimeZone(record.reviewTimeZone) || !isValidTimeZone(record.plannedTimeZone) ||
      (record.effort !== null && !['low', 'medium', 'high'].includes(record.effort)) || record.options.length !== 3 ||
      [record.step, record.prediction, record.problem, record.controllable, record.uncontrollable, ...record.options, record.obstacles, record.adaptation, record.observation, record.lesson].some((text) => text.length > 100_000)) fail('cbt');
    if (record.reminderEnabled && !record.reviewLocalTime) fail('cbt');
  }
}

/** Resolves a local clock time with Intl and rejects DST gaps/overlaps, as journal-core does. */
export function reviewInstant(local: string, zone: string): number | null {
  if (!local) return null;
  if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(local) || !isIsoDate(local.slice(0, 10))) fail('cbt');
  const guess = Date.parse(`${local}Z`);
  const parts = new Intl.DateTimeFormat('en-CA', { timeZone: zone, year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
  const offsets = new Set<number>();
  for (const delta of [-36, 0, 36]) {
    const at = guess + delta * 3_600_000;
    const fields = Object.fromEntries(parts.formatToParts(new Date(at)).map(({ type, value }) => [type, value]));
    const rendered = `${fields.year}-${fields.month}-${fields.day}T${fields.hour}:${fields.minute}`;
    offsets.add(Date.parse(`${rendered}Z`) - at);
  }
  const matching = [...offsets].map((offset) => guess - offset).filter((at) => {
    const fields = Object.fromEntries(parts.formatToParts(new Date(at)).map(({ type, value }) => [type, value]));
    return `${fields.year}-${fields.month}-${fields.day}T${fields.hour}:${fields.minute}` === local;
  });
  if (matching.length !== 1) fail('cbt');
  return matching[0] / 1000;
}

export function purgeCbt(data: CbtSnapshot, now: number): boolean {
  let changed = purgePractice(data, now);
  changed = purgeGuided(data, now) || changed;
  for (const [rows, histories] of [[data.cbtSessions, data.cbtSessionHistory], [data.cbtPlans, data.cbtPlanHistory]] as const) {
    if (!rows) continue;
    for (let i = rows.length - 1; i >= 0; i--) {
      const row = rows[i];
      if (row.trashedAt !== null && row.trashedAt <= now - RETENTION) {
        if (histories) delete histories[row.record.id];
        rows.splice(i, 1);
        changed = true;
      }
    }
  }
  return changed;
}

/** The same read-only eligibility and source-version rules as journal-core. */
export function previewCbtEvidence(data: CbtSnapshot, entries: readonly Entry[], from: string, to: string): CbtEvidence {
  if (!isIsoDate(from) || !isIsoDate(to) || from > to || (Date.parse(to) - Date.parse(from)) / 86_400_000 >= 36_600) fail('date');
  const sources = new Map(entries.filter((entry) => entry.includeInInsights).map((entry) => [entry.id, entry]));
  const allowed = (id: string | null) => id === null || sources.has(id);
  const sessions = (data.cbtSessions ?? []).filter((row) => row.trashedAt === null).map((row) => row.record);
  const eligible = new Map(sessions.filter((record) => record.includeInInsights && allowed(record.sourceEntryId)).map((record) => [record.id, record]));
  const eligibleGuided = new Map((data.guidedExercises ?? []).filter((row) => row.trashedAt === null && row.record.includeInInsights && allowed(row.record.sourceEntryId)).map((row) => [row.record.id, row.record]));
  const inRange = (date: string) => date >= from && date <= to;
  const excerpt = (text: string) => Array.from(text).slice(0, 280).join('');
  const order = (a: { date: string; id: string }, b: { date: string; id: string }) => a.date.localeCompare(b.date) || a.id.localeCompare(b.id);
  const worksheets = [...eligible.values()].filter((record) => inRange(record.date)).map((record) => ({
    id: record.id, date: record.date, revision: record.revision, status: record.status, situation: excerpt(record.answers[0].text),
    createdAt: record.createdAt, updatedAt: record.updatedAt, completedAt: record.completedAt,
    sourceEntryId: record.sourceEntryId, sourceEntryRevision: record.sourceEntryId ? sources.get(record.sourceEntryId)!.revision : null,
  })).sort(order);
  const guided = [...eligibleGuided.values()].filter((record) => inRange(record.date)).map((record) => ({
    id: record.id, date: record.date, revision: record.revision, templateId: record.templateId, title: guidedTemplate(record.templateId)?.title ?? 'Unsupported reflection',
    excerpt: guidedExcerpt(record), status: record.status, createdAt: record.createdAt, updatedAt: record.updatedAt, completedAt: record.completedAt,
    sourceEntryId: record.sourceEntryId, sourceEntryRevision: record.sourceEntryId ? sources.get(record.sourceEntryId)!.revision : null,
  })).sort(order);
  const plans = (data.cbtPlans ?? []).filter((row) => row.trashedAt === null).map((row) => row.record).filter((record) =>
    record.includeInInsights && inRange(record.date) && allowed(record.sourceEntryId) && (record.sessionId === null || eligible.has(record.sessionId)) && (!record.guidedExerciseId || eligibleGuided.has(record.guidedExerciseId))
  ).map((record) => ({
    id: record.id, date: record.date, revision: record.revision, kind: record.kind, step: excerpt(record.step), prediction: excerpt(record.prediction),
    outcome: record.outcome, observation: excerpt(record.observation), lesson: excerpt(record.lesson), createdAt: record.createdAt, updatedAt: record.updatedAt,
    outcomeAt: record.outcomeAt, reviewTimeZone: record.reviewTimeZone, sourceEntryId: record.sourceEntryId,
    sourceEntryRevision: record.sourceEntryId ? sources.get(record.sourceEntryId)!.revision : null,
    sessionId: record.sessionId, sessionRevision: record.sessionId ? eligible.get(record.sessionId)!.revision : null,
    guidedExerciseId: record.guidedExerciseId ?? null, guidedExerciseRevision: record.guidedExerciseId ? eligibleGuided.get(record.guidedExerciseId)!.revision : null,
  })).sort(order);
  return { started: worksheets.length + guided.length, completed: worksheets.filter((record) => record.status === 'completed').length + guided.filter((record) => record.status === 'completed').length, worksheets, plans, guided };
}

export function createCbtPreview(access: Access, now: () => number, entries: () => Entry[], fixture?: JournalAnalysisFixture): CbtApi & CbtPracticeApi & GuidedApi {
  const entry = (id: string) => entries().find((entry) => entry.id === id);
  const sessions = (data: CbtSnapshot) => data.cbtSessions ??= [];
  const plans = (data: CbtSnapshot) => data.cbtPlans ??= [];
  const active = <T extends { id: string }>(rows: Stored<T>[], id: string): T => rows.find((item) => item.record.id === id && item.trashedAt === null)?.record ?? fail('notFound');
  const list = <T extends { createdAt: number }>(rows: Stored<T>[]) => clone(rows.filter((row) => row.trashedAt === null).map((row) => row.record).sort((a, b) => b.createdAt - a.createdAt));
  const trash = <T extends { id: string; revision: number }>(rows: Stored<T>[], id: string, revision: number) => {
    const record = active(rows, id);
    if (record.revision !== revision) fail('conflict');
    rows.find((row) => row.record.id === id)!.trashedAt = now();
  };
  const restore = <T extends { id: string; revision: number; updatedAt: number }>(rows: Stored<T>[], history: Record<string, T[]>, id: string): T => {
    const row = rows.find((item) => item.record.id === id && item.trashedAt !== null && item.trashedAt > now() - RETENTION) ?? fail('notFound');
    if (row.record.revision >= MAX_REVISION) fail('conflict');
    row.record = { ...row.record, revision: row.record.revision + 1, updatedAt: Math.max(now(), row.record.updatedAt) };
    row.trashedAt = null;
    (history[id] ??= []).push(clone(row.record));
    return clone(row.record);
  };
  const remove = <T extends { id: string }>(rows: Stored<T>[], history: Record<string, T[]>, id: string) => {
    const index = rows.findIndex((item) => item.record.id === id && item.trashedAt !== null);
    if (index < 0) fail('notFound');
    rows.splice(index, 1); delete history[id];
  };
  function saveSession(data: CbtSnapshot, input: CbtSession): CbtSession {
    validate(input);
    const rows = sessions(data);
    const row = rows.find((item) => item.record.id === input.id);
    if (row?.trashedAt != null) fail('notFound');
    const previous = row?.record;
    if ((previous?.revision ?? 0) !== input.revision) fail('conflict');
    if (!previous && input.sourceEntryId && !entry(input.sourceEntryId)) fail('notFound');
    const record = clone({ ...input, date: previous?.date ?? input.date,
      sourceEntryId: previous ? previous.sourceEntryId : input.sourceEntryId,
      createdAt: previous?.createdAt ?? now(), updatedAt: Math.max(now(), previous?.updatedAt ?? now()),
      status: previous?.completedAt != null ? 'completed' as const : input.status,
      retainedPrompts: input.retainedPrompts.map((prompt) => {
        const old = previous?.retainedPrompts.find((old) => old.id === prompt.id);
        return old ? { ...old, text: prompt.text } : { ...prompt, savedAt: now() };
      }),
      completedAt: previous?.completedAt ?? (input.status === 'completed' ? now() : null), revision: input.revision + 1 });
    if (row) row.record = record; else rows.push({ record, trashedAt: null });
    ((data.cbtSessionHistory ??= {})[record.id] ??= []).push(clone(record));
    return clone(record);
  }
  function savePlan(data: CbtSnapshot, input: CbtActionPlan, consume = false): CbtActionPlan {
    validate(input);
    const rows = plans(data);
    const row = rows.find((item) => item.record.id === input.id);
    if (row?.trashedAt != null) fail('notFound');
    const previous = row?.record;
    if ((previous?.revision ?? 0) !== input.revision) fail('conflict');
    if (input.guidedExerciseId && input.sessionId) fail('cbt');
    if (previous && (input.guidedExerciseId ?? null) !== (previous.guidedExerciseId ?? null)) fail('cbt');
    if (!previous && input.guidedExerciseId && !data.guidedExercises?.some((row) => row.record.id === input.guidedExerciseId && row.trashedAt === null)) fail('notFound');
    const source = previous ? previous.sourceEntryId : (input.sessionId ? active(sessions(data), input.sessionId).sourceEntryId : input.sourceEntryId);
    if (!previous && source && !entry(source)) fail('notFound');
    const record = clone({ ...input, date: previous?.date ?? input.date, sessionId: previous ? previous.sessionId : input.sessionId,
      sourceEntryId: source, createdAt: previous?.createdAt ?? now(), updatedAt: Math.max(now(), previous?.updatedAt ?? now()),
      outcomeAt: previous?.outcomeAt ?? (input.outcome !== null ? now() : null),
      reminderConsumedAt: previous?.reminderConsumedAt ?? null,
      reviewAt: previous && previous.reviewLocalTime === input.reviewLocalTime && previous.reviewTimeZone === input.reviewTimeZone
        ? previous.reviewAt : reviewInstant(input.reviewLocalTime, input.reviewTimeZone),
      plannedAt: previous && previous.plannedLocalTime === input.plannedLocalTime && previous.plannedTimeZone === input.plannedTimeZone
        ? previous.plannedAt : reviewInstant(input.plannedLocalTime, input.plannedTimeZone), revision: input.revision + 1 });
    if (consume) {
      if (!record.reminderEnabled || record.reminderConsumedAt !== null || record.reviewAt === null || record.reviewAt > now()) fail('cbt');
      record.reminderConsumedAt = now();
    }
    if (row) row.record = record; else rows.push({ record, trashedAt: null });
    ((data.cbtPlanHistory ??= {})[record.id] ??= []).push(clone(record));
    if (!previous && record.sessionId) {
      const path=data.cbtPracticeLinks?.find(link=>link.sessionId===record.sessionId)?.practiceId;
      if(path&&data.cbtPractices?.some(row=>row.record.id===path&&row.trashedAt===null)) (data.cbtPracticeLinks??=[]).push({operationId:record.id,practiceId:path,sessionId:null,planId:record.id});
    }
    return clone(record);
  }
  return {
    ...createGuidedPreview(access, now, entries, GUIDED_TEMPLATES, savePlan),
    ...createPracticePreview(access, now, entries, { session: saveSession, plan: savePlan, guided: (data, input) => saveGuidedPreview(data, input, now(), entries(), GUIDED_TEMPLATES), instant: reviewInstant }, fixture),
    async cbtEvidence(from, to) { return access((data) => previewCbtEvidence(data, entries(), from, to)); },
    async cbtSessions() { return access((data) => list(sessions(data))); },
    async cbtSession(id) { return access((data) => clone(active(sessions(data), id))); },
    async saveCbtSession(session) { return access((data) => saveSession(data, session), true); },
    async cbtSessionHistory(id) { return access((data) => clone(data.cbtSessionHistory?.[id] ?? fail('notFound'))); },
    async trashCbtSession(id, revision) { access((data) => trash(sessions(data), id, revision), true); },
    async cbtTrash() { return access((data) => clone(sessions(data).filter((row) => row.trashedAt !== null).map((row) => ({ session: row.record, deletedAt: row.trashedAt!, expiresAt: row.trashedAt! + RETENTION })))); },
    async restoreCbtSession(id) { return access((data) => restore(sessions(data), data.cbtSessionHistory ??= {}, id), true); },
    async deleteCbtSessionPermanently(id) { access((data) => remove(sessions(data), data.cbtSessionHistory ??= {}, id), true); },
    async cbtActionPlans() { return access((data) => list(plans(data))); },
    async cbtActionPlan(id) { return access((data) => clone(active(plans(data), id))); },
    async saveCbtActionPlan(plan) { return access((data) => savePlan(data, plan), true); },
    async cbtActionPlanHistory(id) { return access((data) => clone(data.cbtPlanHistory?.[id] ?? fail('notFound'))); },
    async trashCbtActionPlan(id, revision) { access((data) => trash(plans(data), id, revision), true); },
    async cbtPlanTrash() { return access((data) => clone(plans(data).filter((row) => row.trashedAt !== null).map((row) => ({ plan: row.record, deletedAt: row.trashedAt!, expiresAt: row.trashedAt! + RETENTION })))); },
    async restoreCbtActionPlan(id) { return access((data) => restore(plans(data), data.cbtPlanHistory ??= {}, id), true); },
    async deleteCbtActionPlanPermanently(id) { access((data) => remove(plans(data), data.cbtPlanHistory ??= {}, id), true); },
    async cbtReviewReminders() { return access((data) => list(plans(data)).filter((plan) => plan.reminderEnabled && plan.reminderConsumedAt === null && plan.reviewAt !== null && plan.reviewAt <= now() && !['done', 'noLongerRelevant'].includes(plan.outcome ?? ''))); },
    async dismissCbtReviewReminder(id, revision) { return access((data) => savePlan(data, { ...active(plans(data), id), revision }, true), true); },
  };
}
