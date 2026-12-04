// Synthetic browser authority for bounded guided records. It never contacts a provider.
import type { CbtSnapshot } from './cbt-preview';
import type { CbtActionPlan } from './cbt-types';
import type { GuidedApi, GuidedExercise, GuidedTemplate } from './guided-types';
import type { Entry } from './types';
import { isIsoDate } from '../domain/dates';
import { newActionPlan } from '../domain/cbt';

interface StoredGuided { record: GuidedExercise; trashedAt: number | null }
export interface GuidedSnapshot {
  guidedExerciseIds?: string[];
  guidedExercises?: StoredGuided[];
  guidedHistory?: Record<string, GuidedExercise[]>;
  guidedActions?: { operationId: string; guidedId: string; revision: number; fingerprint: string; planId: string }[];
}
type Access = <T>(work: (data: CbtSnapshot) => T, write?: boolean) => T;
const RETENTION = 30 * 86_400;
const MAX_REVISION = 4_294_967_295;
const UUID = /^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i;
const FIELDS = ['id', 'date', 'sourceEntryId', 'templateId', 'revision', 'step', 'status', 'answers', 'createdAt', 'updatedAt', 'completedAt', 'includeInInsights'];
const clone = <T>(value: T): T => structuredClone(value);
function fail(code: 'cbt' | 'conflict' | 'notFound' | 'date'): never {
  throw { code, message: code === 'conflict' ? 'This record changed. Reopen it before saving.' : code === 'notFound' ? 'This record is no longer available.' : 'The reflection could not be saved. Check its answers and try again.' };
}
function rows(data: GuidedSnapshot) { return data.guidedExercises ??= []; }
export function normalizeGuidedSnapshot(data: CbtSnapshot) {
  // Older preview snapshots predate the opaque ledger. Keep every recoverable identity,
  // including origins of independently owned plans whose reflection is already gone.
  data.guidedExerciseIds ??= Array.from(new Set([
    ...(data.guidedExercises ?? []).map((row) => row.record.id),
    ...(data.cbtPlans ?? []).flatMap((row) => row.record.guidedExerciseId ? [row.record.guidedExerciseId] : []),
  ]));
}
function active(data: GuidedSnapshot, id: string): StoredGuided {
  return rows(data).find((row) => row.record.id === id && row.trashedAt === null) ?? fail('notFound');
}
export function validateGuided(exercise: GuidedExercise, templates: readonly GuidedTemplate[]) {
  if (!exercise || typeof exercise !== 'object' || Object.keys(exercise).some((key) => !FIELDS.includes(key))) fail('cbt');
  if (!isIsoDate(exercise.date)) fail('date');
  const template = templates.find((item) => item.id === exercise.templateId);
  if (!template || !UUID.test(exercise.id) || (exercise.sourceEntryId !== null && !UUID.test(exercise.sourceEntryId)) ||
    !Number.isInteger(exercise.revision) || exercise.revision < 0 || exercise.revision > MAX_REVISION ||
    !template.steps.some((step) => step.key === exercise.step) || !['inProgress', 'paused', 'completed'].includes(exercise.status) ||
    typeof exercise.includeInInsights !== 'boolean' || !exercise.answers || typeof exercise.answers !== 'object' || Array.isArray(exercise.answers)) fail('cbt');
  const keys = template.steps.map((step) => step.key);
  if (Object.entries(exercise.answers).some(([key, text]) => !keys.includes(key) || typeof text !== 'string' || new TextEncoder().encode(text).length > 100_000)) fail('cbt');
}
function authored(record: GuidedExercise) {
  return JSON.stringify([record.id, record.date, record.sourceEntryId, record.templateId, record.step, record.status,
    Object.entries(record.answers).sort(([a], [b]) => a.localeCompare(b)), record.includeInInsights]);
}
async function actionFingerprint(guidedId: string, revision: number, step: string): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(JSON.stringify([guidedId, revision, step])));
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}
export function saveGuidedPreview(data: CbtSnapshot, input: GuidedExercise, now: number, entries: readonly Entry[], templates: readonly GuidedTemplate[]): GuidedExercise {
  validateGuided(input, templates);
  normalizeGuidedSnapshot(data);
  if (input.revision >= MAX_REVISION) fail('conflict');
  const row = rows(data).find((item) => item.record.id === input.id);
  if (row?.trashedAt != null) fail('notFound');
  const previous = row?.record;
  if (previous && input.revision + 1 === previous.revision && authored(input) === authored(previous)) return clone(previous);
  if ((previous?.revision ?? 0) !== input.revision) fail('conflict');
  if (previous && (input.templateId !== previous.templateId || input.date !== previous.date || input.sourceEntryId !== previous.sourceEntryId)) fail('cbt');
  if (!previous && data.guidedExerciseIds!.includes(input.id)) fail('notFound');
  if (!previous && input.sourceEntryId && !entries.some((entry) => entry.id === input.sourceEntryId)) fail('notFound');
  const record: GuidedExercise = clone({ ...input, revision: input.revision + 1, createdAt: previous?.createdAt ?? now,
    updatedAt: Math.max(now, previous?.updatedAt ?? now), status: previous?.completedAt != null ? 'completed' : input.status,
    completedAt: previous?.completedAt ?? (input.status === 'completed' ? now : null) });
  if (row) row.record = record;
  else { data.guidedExerciseIds!.push(record.id); rows(data).push({ record, trashedAt: null }); }
  ((data.guidedHistory ??= {})[record.id] ??= []).push(clone(record));
  return clone(record);
}
export function validateGuidedSnapshot(data: CbtSnapshot, templates: readonly GuidedTemplate[]) {
  normalizeGuidedSnapshot(data);
  const identities = data.guidedExerciseIds!;
  if (!Array.isArray(identities) || identities.some((id) => typeof id !== 'string' || !UUID.test(id)) || new Set(identities).size !== identities.length) fail('cbt');
  for (const row of data.guidedExercises ?? []) {
    validateGuided(row.record, templates);
    if (!identities.includes(row.record.id)) fail('cbt');
  }
  for (const [id, versions] of Object.entries(data.guidedHistory ?? {})) {
    if (!(data.guidedExercises ?? []).some((row) => row.record.id === id)) fail('cbt');
    for (const version of versions) { if (version.id !== id) fail('cbt'); validateGuided(version, templates); }
  }
  for (const link of data.cbtPracticeLinks ?? []) {
    if ([link.sessionId, link.planId, link.guidedId].filter((id) => id != null).length !== 1) fail('cbt');
    if (link.guidedId && !(data.guidedExercises ?? []).some((row) => row.record.id === link.guidedId)) fail('cbt');
  }
  for (const operation of data.guidedActions ?? []) {
    if (!UUID.test(operation.operationId) || !UUID.test(operation.guidedId) || !UUID.test(operation.planId) ||
      !Number.isInteger(operation.revision) || operation.revision < 1 || operation.revision > MAX_REVISION ||
      typeof operation.fingerprint !== 'string' || !/^[\da-f]{64}$/.test(operation.fingerprint) ||
      Object.keys(operation).some((key) => !['operationId', 'guidedId', 'revision', 'fingerprint', 'planId'].includes(key))) fail('cbt');
  }
}
export function removeGuidedLinks(data: CbtSnapshot, id: string) {
  data.cbtPracticeLinks = data.cbtPracticeLinks?.filter((link) => link.guidedId !== id);
  data.guidedActions = data.guidedActions?.filter((link) => link.guidedId !== id);
}
export function purgeGuided(data: CbtSnapshot, now: number): boolean {
  normalizeGuidedSnapshot(data);
  const expired = rows(data).filter((row) => row.trashedAt !== null && row.trashedAt <= now - RETENTION).map((row) => row.record.id);
  if (!expired.length) return false;
  data.guidedExercises = rows(data).filter((row) => !expired.includes(row.record.id));
  for (const id of expired) { delete data.guidedHistory?.[id]; removeGuidedLinks(data, id); }
  return true;
}
export function createGuidedPreview(access: Access, now: () => number, entries: () => Entry[], templates: readonly GuidedTemplate[], savePlan: (data: CbtSnapshot, plan: CbtActionPlan) => CbtActionPlan): GuidedApi {
  return {
    async guidedExercises() { return access((data) => clone(rows(data).filter((row) => row.trashedAt === null).map((row) => row.record).sort((a, b) => b.createdAt - a.createdAt))); },
    async guidedExercise(id) { return access((data) => clone(active(data, id).record)); },
    async saveGuidedExercise(exercise) { return access((data) => saveGuidedPreview(data, exercise, now(), entries(), templates), true); },
    async guidedExerciseHistory(id) { return access((data) => clone(data.guidedHistory?.[id] ?? fail('notFound'))); },
    async trashGuidedExercise(id, revision) { access((data) => { const row = active(data, id); if (row.record.revision !== revision) fail('conflict'); row.trashedAt = now(); }, true); },
    async guidedTrash() { return access((data) => clone(rows(data).filter((row) => row.trashedAt !== null).map((row) => ({ exercise: row.record, deletedAt: row.trashedAt!, expiresAt: row.trashedAt! + RETENTION })))); },
    async restoreGuidedExercise(id) { return access((data) => {
      const row = rows(data).find((item) => item.record.id === id && item.trashedAt !== null && item.trashedAt > now() - RETENTION) ?? fail('notFound');
      if (row.record.revision >= MAX_REVISION) fail('conflict');
      row.record = { ...row.record, revision: row.record.revision + 1, updatedAt: Math.max(now(), row.record.updatedAt) }; row.trashedAt = null;
      ((data.guidedHistory ??= {})[id] ??= []).push(clone(row.record)); return clone(row.record);
    }, true); },
    async deleteGuidedExercise(id) { access((data) => { normalizeGuidedSnapshot(data); const index = rows(data).findIndex((row) => row.record.id === id && row.trashedAt !== null); if (index < 0) fail('notFound'); rows(data).splice(index, 1); delete data.guidedHistory?.[id]; removeGuidedLinks(data, id); }, true); },
    async createActionFromGuided(request) {
      if (!request || Object.keys(request).some((key) => !['guidedId', 'revision', 'operationId', 'step'].includes(key)) ||
        typeof request.step !== 'string' || !request.step.trim() || !UUID.test(request.guidedId) || !UUID.test(request.operationId)) fail('cbt');
      const fingerprint = await actionFingerprint(request.guidedId, request.revision, request.step);
      return access((data) => {
        const old = data.guidedActions?.find((operation) => operation.operationId === request.operationId);
        if (old) {
          if (old.guidedId !== request.guidedId || old.revision !== request.revision || old.fingerprint !== fingerprint) fail('conflict');
          return clone(data.cbtPlans?.find((row) => row.record.id === old.planId && row.trashedAt === null)?.record ?? fail('notFound'));
        }
        const guided = active(data, request.guidedId).record;
        if (guided.revision !== request.revision) fail('conflict');
        const plan = savePlan(data, { ...newActionPlan(guided.date, 'activation', data.preferences?.timeZone ?? 'Europe/Paris'), sourceEntryId: guided.sourceEntryId, guidedExerciseId: guided.id, step: request.step });
        (data.guidedActions ??= []).push({ operationId: request.operationId, guidedId: request.guidedId, revision: request.revision, fingerprint, planId: plan.id });
        const path = data.cbtPracticeLinks?.find((link) => link.guidedId === guided.id)?.practiceId;
        if (path && data.cbtPractices?.some((row) => row.record.id === path && row.trashedAt === null)) (data.cbtPracticeLinks ??= []).push({ operationId: request.operationId, practiceId: path, sessionId: null, planId: plan.id, guidedId: null });
        return clone(plan);
      }, true);
    },
  };
}
