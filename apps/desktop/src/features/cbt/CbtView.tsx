import type { CbtPractice, CbtPracticeAttempt, CbtPracticeCreated } from '../../api/practice-types';
import type { GuidedExercise, GuidedTemplate, GuidedTrash } from '../../api/guided-types';
import type { CbtApproach } from '../../api/practice-types';
import { ActCatalogue } from './ActCatalogue';
import { GuidedCollection } from './GuidedCollection';
import { ExerciseLibrary } from './ExerciseLibrary';
import { GuidedRecord } from './GuidedRecord';
import { newGuidedExercise, guidedTemplate, guidedApproach } from '../../domain/guided';
import { PracticeView } from './PracticeView';
import { PracticeCollection } from './PracticeCollection';
import { PracticeContext } from './PracticeContext';
import { JournalAnalysis } from './JournalAnalysis';
import { flushAll, hasPending } from '../../state/flush';
import { useCallback, useEffect, useRef, useState } from 'react';
import { toCommandError, useJournalPort, usePracticePort } from '../../api/client';
import type { CbtActionPlan, CbtPlanTrashItem, CbtSession, CbtTrashItem } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { Notice } from '../../components/Notice';
import { newActionPlan, newThoughtRecord, outcomeLabel } from '../../domain/cbt';
import { useToday } from '../../state/clock';
import { useNavigation } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { ActionPlan } from './ActionPlan';
import { ThoughtRecord } from './ThoughtRecord';
import { recordedTime } from './RecordTools';
import { CbtSupport } from './Support';
import './cbt.css';

type Selection = { kind: 'session'; record: CbtSession } | { kind: 'plan'; record: CbtActionPlan } | { kind: 'guided'; record: GuidedExercise };
export function CbtView({ initialPracticeId, initialSessionId, initialPlanId, initialGuidedId, sourceEntryId, initialDate }: {
  initialPracticeId?: string; initialGuidedId?: string;
  initialSessionId?: string; initialPlanId?: string; sourceEntryId?: string; initialDate?: string;
}) {
  const api = usePracticePort();
  const journal = useJournalPort();
  const { today } = useToday();
  const { preferences } = usePreferences();
  const { navigate } = useNavigation();
  const [sessions, setSessions] = useState<CbtSession[]>([]);
  const [guided, setGuided] = useState<GuidedExercise[]>([]);
  const [plans, setPlans] = useState<CbtActionPlan[]>([]);
  const [trash, setTrash] = useState<{ sessions: CbtTrashItem[]; plans: CbtPlanTrashItem[]; guided: GuidedTrash[] }>({ sessions: [], plans: [], guided: [] });
  const [section, setSection] = useState<'sessions' | 'plans' | 'trash' | 'paths' | 'analyse' | 'guided' | 'library'>('sessions');
  const [selected, setSelected] = useState<Selection | null>(null);
  const [practice, setPractice] = useState<CbtPractice | null>(null);
  const [returnPracticeId, setReturnPracticeId] = useState<string | null>(null);
  const [deletion, setDeletion] = useState<Selection | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const serial = useRef(0);
  const guidedCreation = useRef<GuidedExercise | null>(null);
  const startingGuided = useRef(false);
  const pendingPlan = useRef<CbtActionPlan | null>(null);
  const startingPlan = useRef(false);
  const load = useCallback(async () => {
    const request = ++serial.current;
    try {
      const [records, actions, deleted, deletedPlans, reflections, deletedGuided] = await Promise.all([api.cbtSessions(), api.cbtActionPlans(), api.cbtTrash(), api.cbtPlanTrash(), api.guidedExercises(), api.guidedTrash()]);
      if (request !== serial.current) return;
      setSessions(records); setPlans(actions); setGuided(reflections); setTrash({ sessions: deleted, plans: deletedPlans, guided: deletedGuided }); setError(null);
    } catch (caught) { if (request === serial.current) setError(toCommandError(caught).message); }
    finally { if (request === serial.current) setLoading(false); }
  }, [api]);
  useEffect(() => { void load(); const refresh = () => void load(); window.addEventListener('journal-changed', refresh);
    return () => { serial.current++; window.removeEventListener('journal-changed', refresh); }; }, [load]);
  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    const open = async () => {
      try {
        if (initialPracticeId) { setSection('paths'); setPractice(await api.cbtPractice(initialPracticeId)); }
        else if (initialGuidedId) { const record = await api.guidedExercise(initialGuidedId); setSection(guidedApproach(record.templateId) === 'ACT' ? 'guided' : 'library'); setSelected({ kind: 'guided', record }); }
        else if (initialSessionId) setSelected({ kind: 'session', record: await api.cbtSession(initialSessionId) });
        else if (initialPlanId) {
          const record = await api.cbtActionPlan(initialPlanId);
          setSection('plans');
          setSelected({ kind: 'plan', record });
        }
        else if (sourceEntryId) setSection('analyse');
      } catch (caught) { setError(toCommandError(caught).message); }
    };
    void open();
  }, [api, initialPracticeId, initialSessionId, initialPlanId, initialGuidedId, sourceEntryId, initialDate, today]);
  async function changeContent(work: () => void) {
    await flushAll();
    if (!hasPending()) work();
  }
  async function perform(work: () => Promise<unknown>) {
    await flushAll();
    if (hasPending()) return;
    setBusy(true); setError(null);
    try { await work(); await load(); } catch (caught) { setError(toCommandError(caught).message); }
    finally { setBusy(false); }
  }
  function close() {
    setSelected(null);
    if (returnPracticeId) void api.cbtPractice(returnPracticeId).then(setPractice).catch(caught => { setError(toCommandError(caught).message); setReturnPracticeId(null); });
    void load();
  }
  function openAttempt(pathId: string, attempt: CbtPracticeAttempt) {
    setReturnPracticeId(pathId); setPractice(null);
    if (attempt.session) setSelected({ kind: 'session', record: attempt.session });
    else if (attempt.plan) setSelected({ kind: 'plan', record: attempt.plan });
    else if (attempt.guided) setSelected({ kind: 'guided', record: attempt.guided });
  }
  function created(result: CbtPracticeCreated) { setSection('paths'); openAttempt(result.practice.id, result.attempt); }

  async function smallAction(session?: CbtSession, date = session?.date ?? initialDate ?? today) {
    if (startingPlan.current) return;
    startingPlan.current = true;
    try {
      const previous = pendingPlan.current;
      const plan = previous && previous.date === date && previous.sessionId === (session?.id ?? null)
        ? previous : newActionPlan(date, 'activation', preferences.timeZone, session?.id ?? null);
      pendingPlan.current = plan;
      if (session) plan.step = session.answers[6].nextStep;
      let record: CbtActionPlan;
      try { record = await api.saveCbtActionPlan(plan); }
      catch (caught) {
        if (toCommandError(caught).code !== 'conflict') throw caught;
        // A lost creation reply may precede this retry. Open the acknowledged
        // record with the same identity; never overwrite later authored edits.
        const acknowledged = await api.cbtActionPlan(plan.id);
        if (acknowledged.date !== plan.date || acknowledged.sessionId !== plan.sessionId ||
          (acknowledged.guidedExerciseId ?? null) !== (plan.guidedExerciseId ?? null)) throw caught;
        record = acknowledged;
      }
      pendingPlan.current = null;
      setSection('plans'); setSelected({ kind: 'plan', record });
    } finally { startingPlan.current = false; }
  }
  async function returnToJournal(record: CbtSession | CbtActionPlan | GuidedExercise) {
    const entries = record.sourceEntryId ? await journal.listEntries() : [];
    const entry = entries.find((entry) => entry.id === record.sourceEntryId);
    navigate('today', { date: entry?.date ?? record.date, slot: entry?.slot });
  }
  async function trashRecord(selection: Selection) {
    await perform(async () => {
      if (selection.kind === 'session') await api.trashCbtSession(selection.record.id, selection.record.revision);
      else if (selection.kind === 'guided') await api.trashGuidedExercise(selection.record.id, selection.record.revision);
      else await api.trashCbtActionPlan(selection.record.id, selection.record.revision);
    });
  }
  async function startGuided(template: GuidedTemplate, date: string) {
    if (startingGuided.current) return;
    startingGuided.current = true;
    const pending = guidedCreation.current;
    const exercise = pending && pending.templateId === template.id && pending.date === date && pending.sourceEntryId === (sourceEntryId ?? null)
      ? pending : newGuidedExercise(template, date, sourceEntryId);
    guidedCreation.current = exercise;
    // A failed reply can follow a committed save. Retry this exact draft identity
    // until acknowledged, or until a different template/date/source is confirmed.
    try {
      await perform(async () => {
        const record = await api.saveGuidedExercise(exercise);
        guidedCreation.current = null;
        setSection(guidedApproach(template.id) === 'ACT' ? 'guided' : 'library');
        setSelected({ kind: 'guided', record });
      });
    } finally { startingGuided.current = false; }
  }
  function manual(approach: CbtApproach = 'cbt') {
    if (approach === 'cbt') void perform(async () => setSelected({ kind: 'session', record: await api.saveCbtSession(newThoughtRecord(initialDate ?? today, sourceEntryId)) }));
    else void changeContent(() => setSection('guided'));
  }
  return <div className="view cbt-view">
    <header className="view-header"><div><h1 className="view-title">CBT &amp; ACT Exercises</h1>
      <p className="view-subtitle">CBT and ACT reflection, a person-chosen small step, and space to return to it later.</p></div>
      {!selected && !practice ? <div className="settings-actions"><Button variant="primary" disabled={busy} onClick={() => void perform(async () => setSelected({ kind: 'session', record: await api.saveCbtSession(newThoughtRecord(initialDate ?? today, sourceEntryId)) }))}>New thought record</Button>
        <Button disabled={busy} onClick={() => void perform(() => smallAction())}>New small action</Button>
        <Button onClick={() => void changeContent(() => setSection('guided'))}>New ACT reflection</Button>
        <Button onClick={() => void changeContent(() => setSection('analyse'))}>Analyse journal for CBT or ACT</Button></div> : null}
    </header>
    {error ? <Notice tone="error" actions={<Button onClick={() => void load()}>Try again</Button>}>{error}</Notice> : null}
    {selected && returnPracticeId ? <PracticeContext id={returnPracticeId} onBack={() => { void flushAll().then(() => { if (!hasPending()) close(); }); }} /> : null}
    {practice ? <PracticeView key={practice.id} initial={practice} onClose={() => { setPractice(null); setReturnPracticeId(null); setSection('paths'); }} onOpen={attempt => openAttempt(practice.id, attempt)} /> : selected?.kind === 'session' ? <ThoughtRecord key={selected.record.id} initial={selected.record} onClose={close} onJournal={returnToJournal} onPlan={smallAction} /> :
      selected?.kind === 'guided' ? <GuidedRecord key={selected.record.id} initial={selected.record} onClose={close} onJournal={returnToJournal} onPlan={(record) => { setSection('plans'); setSelected({ kind: 'plan', record }); }} /> : selected?.kind === 'plan' ? <ActionPlan key={selected.record.id} initial={selected.record} onClose={close} onJournal={returnToJournal} /> : <>
        <div role="group" aria-label="Exercise collections" className="cbt-collections">
          {(['sessions', 'guided', 'library', 'plans', 'paths', 'trash'] as const).map((tab) => <Button key={tab} aria-pressed={section === tab} onClick={() => void changeContent(() => setSection(tab))}>{tab === 'sessions' ? 'Thought records' : tab === 'guided' ? 'ACT reflections' : tab === 'library' ? 'Exercise library' : tab === 'plans' ? 'Small actions' : tab === 'paths' ? 'Practice paths' : 'Exercise trash'}</Button>)}
        </div>
        <p className="reading-meta">Optional reflection, at your pace. Skip and Pause are always available. Your journal prose stays separate.</p>
        {section === 'paths' ? <PracticeCollection date={initialDate ?? today} onOpen={(path) => void changeContent(() => setPractice(path))} onCreated={created} /> : section === 'analyse' ? <JournalAnalysis date={initialDate ?? today} entryId={sourceEntryId} onCreated={created} onManual={manual} /> : loading ? <p role="status">Opening your exercises…</p> : section === 'library' ? <><ExerciseLibrary date={initialDate ?? today} busy={busy} onStart={startGuided} onExperiment={(date) => perform(() => smallAction(undefined, date))} />
          <GuidedCollection records={guided} approach="CBT" busy={busy} onOpen={record => setSelected({ kind: 'guided', record })} onTrash={record => void trashRecord({ kind: 'guided', record })} /></> : section === 'guided' ? <><ActCatalogue date={initialDate ?? today} busy={busy} onStart={startGuided} />
          <GuidedCollection records={guided} approach="ACT" busy={busy} onOpen={record => setSelected({ kind: 'guided', record })} onTrash={record => void trashRecord({ kind: 'guided', record })} /></> : section === 'sessions' ? <>
          {!sessions.length ? <div className="cbt-empty"><h2>Start with one situation</h2><p>Seven optional questions, saved as you go. You can pause and return another day.</p></div> :
            <ul className="cbt-records">{sessions.map((record) => <li key={record.id}>
              <div><h2>{record.answers[0].text.trim() || 'Thought record'}</h2><p className="reading-meta">{record.date} · {record.status === 'completed' ? 'Completed' : record.status === 'paused' ? 'Paused' : 'In progress'} · step {record.step + 1} of 7</p></div>
              <div className="settings-actions"><Button onClick={() => setSelected({ kind: 'session', record })}>{record.status === 'completed' ? 'Open thought record' : 'Resume thought record'}</Button>
                <Button variant="quiet" disabled={busy} onClick={() => void trashRecord({ kind: 'session', record })}>Move worksheet to Trash</Button></div>
            </li>)}</ul>}
        </> : section === 'plans' ? <>
          {!plans.length ? <div className="cbt-empty"><h2>One manageable action</h2><p>Record a prediction, choose an optional review time, and decide later what happened.</p></div> :
            <ul className="cbt-records">{plans.map((record) => <li key={record.id}>
              <div><h2>{record.step.trim() || 'Small action plan'}</h2><p className="reading-meta">{record.date} · {outcomeLabel(record.outcome)}{record.reviewAt !== null ? ` · review ${recordedTime(record.reviewAt, record.reviewTimeZone)}` : ''}</p>
                {record.lesson ? <p className="cbt-preserve">{record.lesson}</p> : null}</div>
              <div className="settings-actions"><Button onClick={() => setSelected({ kind: 'plan', record })}>Review small action</Button>
                <Button variant="quiet" disabled={busy} onClick={() => void trashRecord({ kind: 'plan', record })}>Move plan to Trash</Button></div>
            </li>)}</ul>}
        </> : <>
          <h2>Exercise trash</h2><p>Thought records, CBT and ACT reflections and plans can be restored for 30 days. Their source journal entries stay unchanged.</p>
          {!trash.sessions.length && !trash.plans.length && !trash.guided.length ? <p>No exercises in Trash.</p> : null}
          <ul className="cbt-records">{[
            ...trash.sessions.map((item) => ({ kind: 'session' as const, record: item.session, expiresAt: item.expiresAt })),
            ...trash.plans.map((item) => ({ kind: 'plan' as const, record: item.plan, expiresAt: item.expiresAt })),
            ...trash.guided.map((item) => ({ kind: 'guided' as const, record: item.exercise, expiresAt: item.expiresAt })),
          ].map((item) => <li key={`${item.kind}-${item.record.id}`}><div><h3>{item.kind === 'session' ? 'Thought record' : item.kind === 'guided' ? guidedTemplate(item.record.templateId)?.title ?? 'Unsupported reflection' : 'Small action plan'} · {item.record.date}</h3>
            <p className="reading-meta">Restorable until {recordedTime(item.expiresAt, preferences.timeZone)}</p></div><div className="settings-actions">
              <Button disabled={busy} onClick={() => void perform(async () => { if (item.kind === 'session') await api.restoreCbtSession(item.record.id); else if (item.kind === 'guided') await api.restoreGuidedExercise(item.record.id); else await api.restoreCbtActionPlan(item.record.id); })}>Restore exercise</Button>
              <Button variant="quiet" onClick={() => setDeletion(item)}>Delete exercise permanently</Button>
            </div></li>)}</ul>
        </>}
      </>}
    {!selected && !practice ? <CbtSupport /> : null}
    <ConfirmDialog open={deletion !== null} title="Delete this exercise permanently?" confirmLabel="Delete permanently" tone="danger"
      onCancel={() => setDeletion(null)} onConfirm={async () => {
        if (!deletion) return;
        if (deletion.kind === 'session') await api.deleteCbtSessionPermanently(deletion.record.id);
        else if (deletion.kind === 'guided') await api.deleteGuidedExercise(deletion.record.id);
        else await api.deleteCbtActionPlanPermanently(deletion.record.id);
        setDeletion(null); await load();
      }}>Its answers and correction history will leave the live journal. Independent encrypted backups may keep earlier copies. The source journal entry is unchanged.</ConfirmDialog>
  </div>;
}
