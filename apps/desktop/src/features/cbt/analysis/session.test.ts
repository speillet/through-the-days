// @vitest-environment node
import { expect, it, vi } from 'vitest';
import { createMemoryApi, createMemoryStorage } from '../../../api/memory';
import type { CbtAnalysisOutput, CbtSourceManifest } from '../../../api/practice-types';
import { newDraft } from '../../../domain/entry';
import { JournalAnalysisSession } from './session';

const DATE = '2026-11-22';
const TARGET = 'Explore one fictional manageable action.';
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((answer) => {
    resolve = answer;
  });
  return { promise, resolve };
}
function output(manifest: CbtSourceManifest): CbtAnalysisOutput {
  const evidence = { source: 'source-1', quote: manifest.sources[0].text };
  return {
    acuteSupport: false,
    stance: 'explore',
    hypotheses: [
      {
        kind: 'actExperience',
        recurring: false,
        evidence: [evidence],
        qualifying: [],
        cycle: {
          situation: null,
          thought: evidence,
          feeling: null,
          response: null,
          shortTerm: null,
          longerTerm: null,
        },
        exercises: ['actDefusion', 'actValuesAction'],
      },
    ],
  };
}
async function setup(respond = vi.fn(async (manifest: CbtSourceManifest) => output(manifest))) {
  const api = createMemoryApi({
    storage: createMemoryStorage(),
    now: () => new Date('2026-11-22T09:00:00Z'),
    journalAnalysis: { model: 'synthetic-model', respond },
  });
  const entry = await api.saveEntry({
    ...newDraft(DATE, 'morning', 'Europe/Paris'),
    document: {
      type: 'doc',
      content: [{ type: 'paragraph', content: [{ type: 'text', text: 'I set the fictional draft aside.' }] }],
    },
  });
  const session = new JournalAnalysisSession(api, DATE, entry.id);
  await session.start();
  await session.changeApproach('act');
  return { session, api, respond, entry };
}

it('runs the consent-to-practice journey without React, a browser or transport-specific knowledge', async () => {
  expect(typeof window).toBe('undefined');
  expect(typeof document).toBe('undefined');
  const { session, api, respond } = await setup();
  try {
    const selected = session.current();
    expect(selected.selected).toHaveLength(1);
    expect(session.current()).toBe(selected);
    await session.prepare();
    expect(respond).not.toHaveBeenCalled();
    expect(session.current().preview?.manifest.sources[0].text).toBe('I set the fictional draft aside.');
    await session.send();
    session.choose(0);
    session.editChoice({ target: TARGET, exercise: 'actValuesAction', attemptDate: '2026-11-25' });
    const created = await session.save();
    expect(created?.practice).toMatchObject({
      target: TARGET,
      targetOrigin: 'person',
      exercise: 'actValuesAction',
      analysis: { approach: 'act' },
    });
    expect(created?.attempt.guided).toMatchObject({ templateId: 'act.values-action.v1', date: '2026-11-25' });
    expect(await api.cbtPractices()).toHaveLength(1);
    expect(session.current().targetEdited).toBe(false);
    session.discard();
    expect(await session.save()).toBeNull();
    expect(await api.cbtPractices()).toHaveLength(1);
    await session.prepare();
    expect(session.current().same).toBe(true);
    expect(session.current().preview).toBeNull();
    expect(respond).toHaveBeenCalledOnce();
  } finally {
    session.dispose();
  }
});

it('keeps authored exercise choices while revoked evidence becomes a manual path', async () => {
  const { session, api, respond, entry } = await setup();
  try {
    await session.prepare();
    await session.send();
    session.choose(0);
    session.editChoice({ target: TARGET, exercise: 'actValuesAction', attemptDate: '2026-11-25' });
    await api.saveEntry({ ...entry, includeInInsights: false });
    const refresh = session.refresh('journalChanged');
    expect(session.current().sourcesHidden).toBe(true);
    await refresh;
    expect(session.current()).toMatchObject({
      result: null,
      preview: null,
      target: TARGET,
      targetEdited: true,
      exercise: 'actValuesAction',
      attemptDate: '2026-11-25',
    });
    const created = await session.save();
    expect(created?.practice).toMatchObject({ target: TARGET, targetOrigin: 'person', analysis: null });
    expect(created?.attempt.guided).toMatchObject({ templateId: 'act.values-action.v1', date: '2026-11-25' });
    expect(respond).toHaveBeenCalledOnce();
  } finally {
    session.dispose();
  }
});

it('ignores a provider reply after disposal without publishing it to subscribers', async () => {
  const reply = deferred<CbtAnalysisOutput>();
  const { session, respond } = await setup(vi.fn(() => reply.promise));
  await session.prepare();
  const manifest = session.current().preview!.manifest;
  const sending = session.send();
  expect(respond).toHaveBeenCalledOnce();
  session.dispose();
  const changed = vi.fn(),
    stop = session.subscribe(changed);
  reply.resolve(output(manifest));
  await sending;
  expect(session.current().result).toBeNull();
  expect(changed).not.toHaveBeenCalled();
  stop();
});

it('returns no navigation result when a committed save is acknowledged after disposal', async () => {
  const { session, api } = await setup();
  await session.prepare();
  await session.send();
  session.choose(0);
  session.editChoice({ target: TARGET });
  const saved = api.acceptCbtJournalAnalysis,
    reply = deferred<void>();
  vi.spyOn(api, 'acceptCbtJournalAnalysis').mockImplementation(async (request) => {
    const created = await saved(request);
    await reply.promise;
    return created;
  });
  const saving = session.save();
  await vi.waitFor(async () => expect(await api.cbtPractices()).toHaveLength(1));
  session.dispose();
  reply.resolve();
  expect(await saving).toBeNull();
  expect(await api.cbtPractices()).toHaveLength(1);
});

it('does not preselect a removed entry context after the initial source read failed', async () => {
  const { api, entry, session: initial } = await setup();
  initial.dispose();
  vi.spyOn(api, 'cbtJournalSources').mockRejectedValueOnce({
    code: 'storage',
    message: 'Synthetic source read failure.',
  });
  const session = new JournalAnalysisSession(api, DATE, entry.id);
  try {
    await session.start();
    expect(session.current().error).toBe('Synthetic source read failure.');
    await session.start({});
    expect(session.current().sources).toHaveLength(1);
    expect(session.current().selected).toEqual([]);
    expect(session.current().error).toBeNull();
  } finally {
    session.dispose();
  }
});

it('cannot create a practice from choices that were explicitly discarded', async () => {
  const { session, api } = await setup();
  try {
    await session.prepare();
    await session.send();
    session.choose(0);
    session.editChoice({ target: TARGET });
    session.discard();
    expect(await session.save()).toBeNull();
    expect(await api.cbtPractices()).toEqual([]);
  } finally {
    session.dispose();
  }
});
