// Browser-only practice authority. It stores synthetic records and cannot contact a provider.
import type { CbtSnapshot } from './cbt-preview';
import type { CbtActionPlan, CbtSession } from './cbt-types';
import type {
  CbtAnalysisOutput,
  CbtAnalysisPreview,
  CbtAnalysisResult,
  CbtExercise,
  CbtJournalSource,
  CbtPractice,
  CbtPracticeApi,
  CbtPracticeAttempt,
  CbtRetainedAnalysis,
  CbtQuote,
  CbtSourceManifest,
  CbtSourceSelection,
} from './practice-types';
import type { Entry } from './types';
import { documentText } from '../domain/entry';
import { addDays, isIsoDate } from '../domain/dates';
import { newActionPlan, newThoughtRecord } from '../domain/cbt';
import { SOURCE_FIELDS, HYPOTHESES, EXERCISES, ANALYSIS_STANCES } from '../domain/practice';

/** Injectable synthetic provider boundary for browser tests; no key, HTTP or real model. */
export interface JournalAnalysisFixture {
  model: string;
  respond(manifest: CbtSourceManifest): Promise<CbtAnalysisOutput>;
}

export interface PracticeSnapshot {
  cbtPractices?: {
    record: CbtPractice;
    trashedAt: number | null;
    operationId: string;
  }[];
  cbtPracticeHistory?: Record<string, CbtPractice[]>;
  cbtPracticeLinks?: {
    operationId: string;
    practiceId: string;
    sessionId: string | null;
    planId: string | null;
  }[];
}
const clone = <T>(value: T): T => structuredClone(value);
function fail(
  code: 'cbt' | 'date' | 'conflict' | 'notFound' | 'aiNotReady' | 'aiInvalidOutput' | 'aiCancelled',
): never {
  throw {
    code,
    message:
      code === 'conflict'
        ? 'This record changed. Reopen it before saving.'
        : code === 'notFound'
          ? 'This record is no longer available.'
          : code === 'aiNotReady'
            ? 'Journal analysis requires a connected, separately evaluated model in the native app.'
            : 'Check your selection, dates and saved inputs, then try again.',
  };
}
function bounds(from: string, to: string) {
  if (!isIsoDate(from) || !isIsoDate(to) || from > to || to > addDays(from, 13)) fail('date');
}
export function journalSources(
  entries: readonly Entry[],
  from: string,
  to: string,
): CbtJournalSource[] {
  bounds(from, to);
  return entries
    .filter((e) => e.includeInInsights && e.date >= from && e.date <= to)
    .sort((a, b) => a.date.localeCompare(b.date) || (a.slot === 'morning' ? -1 : 1))
    .flatMap((entry) =>
      (Object.keys(SOURCE_FIELDS) as CbtJournalSource['field'][]).flatMap((field) => {
        const text = field === 'writing' ? documentText(entry.document) : entry.reflection[field];
        return text.trim()
          ? [
              {
                entryId: entry.id,
                revision: entry.revision,
                date: entry.date,
                slot: entry.slot,
                field,
                text,
              },
            ]
          : [];
      }),
    );
}
export function sourceManifest(
  entries: readonly Entry[],
  selections: CbtSourceSelection[],
): CbtSourceManifest {
  if (!selections.length || selections.length > 196) fail('cbt');
  const seen = new Set<string>();
  const sources = selections
    .map((selection) => {
      if (seen.has(`${selection.entryId}:${selection.field}`)) fail('cbt');
      seen.add(`${selection.entryId}:${selection.field}`);
      const entry = entries.find((entry) => entry.id === selection.entryId) ?? fail('notFound');
      if (entry.revision !== selection.revision) fail('conflict');
      if (!entry.includeInInsights || !Object.hasOwn(SOURCE_FIELDS, selection.field)) fail('cbt');
      const text =
        selection.field === 'writing'
          ? documentText(entry.document)
          : entry.reflection[selection.field];
      if (!text.trim()) fail('cbt');
      return { ...selection, date: entry.date, slot: entry.slot, text };
    })
    .sort(
      (a, b) =>
        a.date.localeCompare(b.date) ||
        (a.slot === b.slot
          ? Object.keys(SOURCE_FIELDS).indexOf(a.field) -
            Object.keys(SOURCE_FIELDS).indexOf(b.field)
          : a.slot === 'morning'
            ? -1
            : 1),
    );
  bounds(sources[0].date, sources.at(-1)!.date);
  const remote = sources.map((source, index) => ({
    source: `source-${index + 1}`,
    date: source.date,
    slot: source.slot,
    field: source.field,
    text: source.text,
  }));
  const bytes = new TextEncoder().encode(JSON.stringify(remote)).length;
  if (bytes > 24_000 || new Set(sources.map((s) => s.entryId)).size > 28) fail('cbt');
  // Simulation fingerprint only. Native manifests use SHA-256, never this browser hash.
  let hash = 2166136261;
  for (const value of JSON.stringify(sources))
    hash = Math.imul(hash ^ value.charCodeAt(0), 16777619);
  return {
    sources,
    fingerprint: `preview-${hash >>> 0}`,
    characters: sources.reduce((sum, s) => sum + Array.from(s.text).length, 0),
    days: new Set(sources.map((s) => s.date)).size,
    bytes,
  };
}
function visible(path: CbtPractice, entries: Entry[]): CbtPractice {
  path = clone(path);
  if (path.analysis) {
    try {
      sourceManifest(
        entries,
        path.analysis.sources.map((s) => s.selection),
      );
    } catch {
      path.analysis = null;
      if (path.targetOrigin === 'aiAccepted') path.target = '';
    }
  }
  return path;
}
export function purgePractice(data: PracticeSnapshot, now: number) {
  const expired = (data.cbtPractices ?? [])
    .filter((row) => row.trashedAt !== null && row.trashedAt <= now - 30 * 86_400)
    .map((row) => row.record.id);
  data.cbtPractices = (data.cbtPractices ?? []).filter((row) => !expired.includes(row.record.id));
  for (const id of expired) delete data.cbtPracticeHistory?.[id];
  data.cbtPracticeLinks = (data.cbtPracticeLinks ?? []).filter(
    (link) => !expired.includes(link.practiceId),
  );
  return expired.length > 0;
}
export function scrubPracticeSources(data: PracticeSnapshot, allIds: Set<string>) {
  const scrub = (path: CbtPractice) => {
    if (path.analysis?.sources.some((source) => !allIds.has(source.selection.entryId))) {
      path.analysis = null;
      if (path.targetOrigin === 'aiAccepted') path.target = '';
    }
  };
  for (const row of data.cbtPractices ?? []) scrub(row.record);
  for (const versions of Object.values(data.cbtPracticeHistory ?? {}))
    for (const path of versions) scrub(path);
}
type Access = <T>(work: (data: CbtSnapshot) => T, write?: boolean) => T;
interface Writers {
  session(data: CbtSnapshot, input: CbtSession): CbtSession;
  plan(data: CbtSnapshot, input: CbtActionPlan): CbtActionPlan;
  instant(local: string, zone: string): number | null;
}
function checkedOutput(input: CbtAnalysisOutput, manifest: CbtSourceManifest): CbtAnalysisOutput {
  const allowed = (value: object, keys: string[]) =>
    Object.keys(value).every((key) => keys.includes(key));
  if (
    !input ||
    !allowed(input, ['acuteSupport', 'stance', 'hypotheses']) ||
    typeof input.acuteSupport !== 'boolean' ||
    !Object.hasOwn(ANALYSIS_STANCES, input.stance) ||
    !Array.isArray(input.hypotheses) ||
    input.hypotheses.length > 2 ||
    new Set(input.hypotheses.map((h) => h.kind)).size !== input.hypotheses.length ||
    (input.acuteSupport && (input.stance !== 'pause' || input.hypotheses.length)) ||
    input.hypotheses.length > 0 !== (input.stance === 'explore')
  )
    fail('aiInvalidOutput');
  const source = (quote: CbtQuote) =>
    manifest.sources[Number(quote.source.replace('source-', '')) - 1];
  for (const hypothesis of input.hypotheses) {
    if (
      !allowed(hypothesis, ['kind', 'recurring', 'evidence', 'qualifying', 'cycle', 'exercises']) ||
      !Object.hasOwn(HYPOTHESES, hypothesis.kind) ||
      hypothesis.evidence.length < 1 ||
      hypothesis.evidence.length > 4 ||
      hypothesis.qualifying.length > 2 ||
      hypothesis.exercises.length < 1 ||
      hypothesis.exercises.length > 2 ||
      hypothesis.exercises.some((id) => !Object.hasOwn(EXERCISES, id)) ||
      new Set(hypothesis.exercises).size !== hypothesis.exercises.length
    )
      fail('aiInvalidOutput');
    if (
      !allowed(hypothesis.cycle, [
        'situation',
        'thought',
        'feeling',
        'response',
        'shortTerm',
        'longerTerm',
      ])
    )
      fail('aiInvalidOutput');
    const quotes = [
      ...hypothesis.evidence,
      ...hypothesis.qualifying,
      ...Object.values(hypothesis.cycle).filter((quote): quote is CbtQuote => quote !== null),
    ];
    for (const quote of quotes)
      if (
        !allowed(quote, ['source', 'quote']) ||
        !/^source-[1-9]\d*$/.test(quote.source) ||
        !source(quote) ||
        !quote.quote.trim() ||
        Array.from(quote.quote).length > 280 ||
        !source(quote).text.includes(quote.quote)
      )
        fail('aiInvalidOutput');
    const identity = (q: CbtQuote) => JSON.stringify([q.source, q.quote]);
    if (
      new Set(quotes.map(identity)).size > 6 ||
      new Set(hypothesis.evidence.map(identity)).size !== hypothesis.evidence.length ||
      new Set(hypothesis.qualifying.map(identity)).size !== hypothesis.qualifying.length ||
      hypothesis.qualifying.some((q) =>
        hypothesis.evidence.some((e) => identity(q) === identity(e)),
      )
    )
      fail('aiInvalidOutput');
    if (
      (['avoidance', 'rumination'].includes(hypothesis.kind)
        ? hypothesis.cycle.response
        : hypothesis.cycle.thought) === null
    )
      fail('aiInvalidOutput');
    hypothesis.recurring = new Set(hypothesis.evidence.map((q) => source(q).date)).size >= 2;
  }
  return input;
}
export function createPracticePreview(
  access: Access,
  now: () => number,
  entries: () => Entry[],
  writers: Writers,
  fixture?: JournalAnalysisFixture,
): CbtPracticeApi {
  const rows = (data: CbtSnapshot) => (data.cbtPractices ??= []);
  const find = (data: CbtSnapshot, id: string) =>
    rows(data).find((row) => row.record.id === id && row.trashedAt === null) ?? fail('notFound');
  const record = (data: CbtSnapshot, path: CbtPractice) => {
    if (
      (!path.target.trim() && path.targetOrigin === 'person') ||
      path.target.length > 10_000 ||
      path.notes.length > 100_000 ||
      !Number.isInteger(path.revision) ||
      path.revision < 1 ||
      path.revision > 4_294_967_295
    )
      fail('cbt');
    writers.instant(path.reviewLocalTime, path.reviewTimeZone);
    ((data.cbtPracticeHistory ??= {})[path.id] ??= []).push(clone(path));
  };
  const attempt = (
    data: CbtSnapshot,
    link: NonNullable<PracticeSnapshot['cbtPracticeLinks']>[number],
  ): CbtPracticeAttempt => ({
    session: link.sessionId
      ? (data.cbtSessions?.find((row) => row.record.id === link.sessionId && row.trashedAt === null)
          ?.record ?? null)
      : null,
    plan: link.planId
      ? (data.cbtPlans?.find((row) => row.record.id === link.planId && row.trashedAt === null)
          ?.record ?? null)
      : null,
  });
  function createAttempt(
    data: CbtSnapshot,
    id: string,
    date: string,
    exercise: CbtExercise,
    operationId: string,
    source: string | null = null,
  ): CbtPracticeAttempt {
    if (!isIsoDate(date)) fail('date');
    const old = data.cbtPracticeLinks?.find((link) => link.operationId === operationId);
    if (old) {
      if (old.practiceId !== id) fail('conflict');
      const previous = attempt(data, old);
      if (!previous.session && !previous.plan) fail('notFound');
      return clone(previous);
    }
    const result: CbtPracticeAttempt =
      exercise === 'thoughtRecord'
        ? {
            session: writers.session(data, newThoughtRecord(date, source)),
            plan: null,
          }
        : {
            session: null,
            plan: writers.plan(data, {
              ...newActionPlan(
                date,
                exercise === 'smallAction' ? 'activation' : 'problemSolving',
                data.preferences?.timeZone ?? 'Europe/Paris',
              ),
              sourceEntryId: source,
            }),
          };
    (data.cbtPracticeLinks ??= []).push({
      operationId,
      practiceId: id,
      sessionId: result.session?.id ?? null,
      planId: result.plan?.id ?? null,
    });
    return clone(result);
  }
  function createStart(
    data: CbtSnapshot,
    request: {
      operationId: string;
      target: string;
      date: string;
      exercise: CbtExercise;
    },
    analysis: CbtRetainedAnalysis | null = null,
  ) {
    const old = rows(data).find((row) => row.operationId === request.operationId);
    if (old) {
      find(data, old.record.id);
      const link =
        data.cbtPracticeLinks?.find((link) => link.operationId === request.operationId) ??
        fail('notFound');
      const current = attempt(data, link);
      if (!current.session && !current.plan) fail('notFound');
      return {
        practice: visible(old.record, entries()),
        attempt: clone(current),
      };
    }
    if (!request.target.trim() || !isIsoDate(request.date)) fail('cbt');
    const defaultTarget =
      analysis?.hypothesis.cycle.thought?.quote ?? analysis?.hypothesis.evidence[0]?.quote;
    const path: CbtPractice = {
      id: crypto.randomUUID(),
      revision: 1,
      target: request.target,
      targetOrigin: analysis && request.target === defaultTarget ? 'aiAccepted' : 'person',
      exercise: request.exercise,
      notes: '',
      status: 'active',
      reviewLocalTime: '',
      reviewTimeZone: 'UTC',
      reviewAt: null,
      createdAt: now(),
      updatedAt: now(),
      finishedAt: null,
      analysis,
    };
    record(data, path);
    rows(data).push({
      record: path,
      trashedAt: null,
      operationId: request.operationId,
    });
    return {
      practice: clone(path),
      attempt: createAttempt(
        data,
        path.id,
        request.date,
        request.exercise,
        request.operationId,
        analysis?.sources[0]?.selection.entryId ?? null,
      ),
    };
  }
  let generation = 0,
    lastFingerprint = '';
  let current: {
    preview: CbtAnalysisPreview;
    result: CbtAnalysisResult | null;
  } | null = null;
  function check(id: string) {
    const operation = current?.preview.id === id ? current : fail('aiCancelled');
    if (
      sourceManifest(entries(), operation.preview.manifest.sources).fingerprint !==
      operation.preview.manifest.fingerprint
    )
      fail('conflict');
    return operation;
  }
  return {
    async cbtJournalSources(from, to) {
      return journalSources(entries(), from, to);
    },
    async cbtSourceManifest(selections) {
      return sourceManifest(entries(), selections);
    },
    async cbtPractices() {
      return access((data) =>
        rows(data)
          .filter((row) => row.trashedAt === null)
          .map((row) => visible(row.record, entries()))
          .sort((a, b) => b.createdAt - a.createdAt),
      );
    },
    async cbtPractice(id) {
      return access((data) => visible(find(data, id).record, entries()));
    },
    async cbtPracticeHistory(id) {
      return access((data) => {
        if (!rows(data).some((row) => row.record.id === id)) fail('notFound');
        return (data.cbtPracticeHistory?.[id] ?? []).map((path) => visible(path, entries()));
      });
    },
    async cbtPracticeAttempts(id) {
      return access((data) => {
        find(data, id);
        return clone(
          (data.cbtPracticeLinks ?? [])
            .filter((link) => link.practiceId === id)
            .map((link) => attempt(data, link))
            .filter((a) => a.session || a.plan)
            .sort((a, b) =>
              (a.session?.date ?? a.plan!.date).localeCompare(b.session?.date ?? b.plan!.date),
            ),
        );
      });
    },
    async createCbtPractice(request) {
      return access((data) => createStart(data, request), true);
    },
    async saveCbtPractice(input) {
      return access((data) => {
        const row = find(data, input.id),
          previous = row.record;
        if (previous.revision !== input.revision) fail('conflict');
        const target =
          previous.targetOrigin === 'aiAccepted' &&
          input.targetOrigin === 'aiAccepted' &&
          (!input.target || !previous.analysis)
            ? previous.target
            : input.target;
        const path: CbtPractice = {
          ...clone(input),
          target,
          targetOrigin:
            input.targetOrigin === 'person' || target !== previous.target
              ? 'person'
              : previous.targetOrigin,
          analysis: clone(previous.analysis),
          createdAt: previous.createdAt,
          updatedAt: Math.max(now(), previous.updatedAt),
          revision: input.revision + 1,
          finishedAt: previous.finishedAt ?? (input.status === 'finished' ? now() : null),
          reviewAt: input.reviewLocalTime === previous.reviewLocalTime && input.reviewTimeZone === previous.reviewTimeZone
            ? previous.reviewAt : writers.instant(input.reviewLocalTime, input.reviewTimeZone),
        };
        record(data, path);
        row.record = path;
        return visible(path, entries());
      }, true);
    },
    async clearCbtPracticeAnalysis(id, revision) {
      return access((data) => {
        const row = find(data, id);
        if (row.record.revision !== revision) fail('conflict');
        const clear = (path: CbtPractice): CbtPractice => ({
          ...path,
          analysis: null,
          target: path.targetOrigin === 'aiAccepted' ? '' : path.target,
        });
        data.cbtPracticeHistory ??= {};
        data.cbtPracticeHistory[id] = (data.cbtPracticeHistory[id] ?? []).map(clear);
        const path = {
          ...clear(row.record),
          revision: revision + 1,
          updatedAt: Math.max(now(), row.record.updatedAt),
        };
        record(data, path);
        row.record = path;
        return clone(path);
      }, true);
    },
    async createCbtPracticeAttempt(id, revision, date, exercise, operationId) {
      return access((data) => {
        const path = find(data, id).record;
        if (
          !data.cbtPracticeLinks?.some((link) => link.operationId === operationId) &&
          path.revision !== revision
        )
          fail('conflict');
        return createAttempt(data, id, date, exercise, operationId);
      }, true);
    },
    async trashCbtPractice(id, revision) {
      access((data) => {
        const row = find(data, id);
        if (row.record.revision !== revision) fail('conflict');
        row.trashedAt = now();
      }, true);
    },
    async cbtPracticeTrash() {
      return access((data) =>
        rows(data)
          .filter((row) => row.trashedAt !== null)
          .map((row) => ({
            practice: visible(row.record, entries()),
            deletedAt: row.trashedAt!,
            expiresAt: row.trashedAt! + 30 * 86_400,
          })),
      );
    },
    async restoreCbtPractice(id) {
      return access((data) => {
        const row =
          rows(data).find(
            (row) =>
              row.record.id === id && row.trashedAt !== null && row.trashedAt > now() - 30 * 86_400,
          ) ?? fail('notFound');
        const path = {
          ...row.record,
          revision: row.record.revision + 1,
          updatedAt: Math.max(now(), row.record.updatedAt),
        };
        record(data, path);
        row.record = path;
        row.trashedAt = null;
        return visible(path, entries());
      }, true);
    },
    async deleteCbtPracticePermanently(id) {
      access((data) => {
        const index = rows(data).findIndex((row) => row.record.id === id && row.trashedAt !== null);
        if (index < 0) fail('notFound');
        rows(data).splice(index, 1);
        delete data.cbtPracticeHistory?.[id];
        data.cbtPracticeLinks = data.cbtPracticeLinks?.filter((link) => link.practiceId !== id);
      }, true);
    },
    async cbtAnalysisStatus() {
      return {
        enabled: !!fixture,
        ready: !!fixture,
        model: fixture?.model ?? null,
        promptVersion: 'journal-cbt-13',
        schemaVersion: 'journal-cbt-schema-7',
      };
    },
    async prepareCbtJournalAnalysis(model, selections) {
      if (!fixture || fixture.model !== model) fail('aiNotReady');
      const manifest = sourceManifest(entries(), selections);
      if (manifest.fingerprint === lastFingerprint) fail('aiNotReady');
      generation++;
      current = {
        preview: { id: crypto.randomUUID(), model, manifest },
        result: null,
      };
      return clone(current.preview);
    },
    async sendCbtJournalAnalysis(id) {
      if (!fixture) fail('aiNotReady');
      const operation = check(id),
        epoch = generation;
      if (operation.result) fail('aiNotReady');
      const output = checkedOutput(
        clone(await fixture.respond(clone(operation.preview.manifest))),
        operation.preview.manifest,
      );
      if (epoch !== generation) fail('aiCancelled');
      check(id);
      lastFingerprint = operation.preview.manifest.fingerprint;
      return clone(
        (operation.result = {
          id,
          model: fixture.model,
          promptVersion: 'journal-cbt-13',
          schemaVersion: 'journal-cbt-schema-7',
          ...output,
        }),
      );
    },
    async acceptCbtJournalAnalysis(request) {
      const operation = check(request.id),
        hypothesis = operation.result?.hypotheses[request.candidate] ?? fail('aiInvalidOutput');
      const analysis: CbtRetainedAnalysis = {
        model: operation.preview.model,
        promptVersion: operation.result!.promptVersion,
        schemaVersion: operation.result!.schemaVersion,
        hypothesis: clone(hypothesis),
        sources: operation.preview.manifest.sources.map((source) => ({
          selection: {
            entryId: source.entryId,
            revision: source.revision,
            field: source.field,
          },
          date: source.date,
          slot: source.slot,
        })),
      };
      return access((data) => createStart(data, request, analysis), true);
    },
    async cancelCbtJournalAnalysis() {
      generation++;
      current = null;
    },
  };
}
