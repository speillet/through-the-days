import { useEffect, useRef, useState } from 'react';
import { toCommandError, usePracticePort } from '../../api/client';
import type { CbtActionPlan } from '../../api/cbt-types';
import type { GuidedActionRequest, GuidedExercise } from '../../api/guided-types';
import { Button } from '../../components/Button';
import { Notice } from '../../components/Notice';
import { TextArea } from '../../components/TextField';
import { Toggle } from '../../components/Toggle';
import { TAB_STOP } from '../../components/keyboard';
import { guidedFraming, guidedApproach, guidedTemplate } from '../../domain/guided';
import { useLeaveGuard } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { RecordHistory, SaveStatus, recordedTime } from './RecordTools';
import { CbtSupport } from './Support';
import { useCbtDraft } from './drafts';
import { useCreationGuard } from './creationGuard';

export function GuidedRecord({ initial, onClose, onJournal, onPlan }: {
  initial: GuidedExercise; onClose(): void; onJournal(exercise: GuidedExercise): Promise<void>; onPlan(plan: CbtActionPlan): void;
}) {
  const api = usePracticePort(), { preferences } = usePreferences();
  const { value, draft, saving } = useCbtDraft('guided', initial, (exercise) => api.saveGuidedExercise(exercise));
  const template = guidedTemplate(value.templateId);
  const approach = guidedApproach(value.templateId);
  const question = useRef<HTMLHeadingElement>(null);
  const [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const [planning, setPlanning] = useState(false), [step, setStep] = useState('');
  const operation = useRef(crypto.randomUUID());
  const pendingPlan = useRef<GuidedActionRequest | null>(null);
  const creation = useCreationGuard(planning && step.length > 0, () => setError('Create this action plan or cancel it before leaving. Your proposed step is still here.'));
  useLeaveGuard(draft.flush);
  useEffect(() => { question.current?.focus(); }, [value.step]);
  if (!template || !template.steps.some((step) => step.key === value.step)) return <section aria-label="Unsupported reflection"><Notice tone="error">This reflection uses a template this version cannot interpret. Its saved answers have not been changed.</Notice><Button onClick={onClose}>Back to exercises</Button></section>;
  const index = template.steps.findIndex((step) => step.key === value.step), current = template.steps[index];
  async function move(next: number) {
    if (busy || !template || !(await draft.flush())) return;
    const previous = draft.current().value.step;
    setBusy(true); draft.update((record) => ({ ...record, step: template.steps[next].key }));
    if (!(await draft.flush())) draft.update((record) => ({ ...record, step: previous }));
    setBusy(false);
  }
  async function finish(status: GuidedExercise['status'], after: (exercise: GuidedExercise) => void | Promise<void>) {
    if (planning && step.length > 0) { setError('Create this action plan or cancel it before leaving. Your proposed step is still here.'); return; }
    if (busy || !(await draft.flush())) return;
    setBusy(true); setError(null); draft.update((record) => ({ ...record, status }));
    try { if (await draft.flush()) await after(draft.current().value); }
    catch (caught) { setError(toCommandError(caught).message); }
    finally { setBusy(false); }
  }
  async function plan() {
    if (busy) return;
    setBusy(true); setError(null);
    const confirmedStep = step, operationId = operation.current;
    try {
      if (!(await draft.flush())) return;
      const acknowledged = draft.current().value;
      pendingPlan.current ??= { guidedId: acknowledged.id, revision: acknowledged.revision, operationId, step: confirmedStep };
      const plan = await api.createActionFromGuided(pendingPlan.current);
      creation.release(); onPlan(plan);
    }
    catch (caught) {
      const error = toCommandError(caught);
      if (error.code === 'conflict') pendingPlan.current = null;
      setError(error.message);
    }
    finally { setBusy(false); }
  }
  const pause = value.status === 'completed' ? 'completed' : 'paused';
  return <section aria-label={`${approach} reflection`} className="cbt-record act-record">
    <div className="cbt-record-header"><div><p className="reading-meta">{approach} reflection · {value.date} · {value.status === 'completed' ? 'Completed' : value.status === 'paused' ? 'Paused' : 'In progress'}</p><h2>{template.title}</h2></div>
      <Button variant="quiet" onClick={() => void finish(pause, onClose)}>Back to exercises</Button></div>
    <p>{template.purpose}</p><p className="reading-meta">{guidedFraming(value.templateId)}</p>
    <div className="cbt-thought-layout"><nav aria-label={`${approach} reflection stages`}><ol className="cbt-stages">
      {template.steps.map((item, at) => <li key={item.key}><button type="button" tabIndex={TAB_STOP} aria-current={at === index ? 'step' : undefined} disabled={busy} onClick={() => void move(at)}><span aria-hidden="true">{at + 1}</span>{item.label}</button></li>)}
    </ol></nav><div className="cbt-question">
      <p className="reading-meta">Step {index + 1} of {template.steps.length} · every answer is optional</p>
      <h3 ref={question} tabIndex={-1}>{current.question}</h3>
      {current.support ? <p className="act-support">{current.support}</p> : null}
      <TextArea label={`Your ${approach} answer`} rows={7} value={value.answers[current.key] ?? ''} onChange={(event) => draft.update((record) => ({ ...record, answers: { ...record.answers, [current.key]: event.target.value } }))} />
      {error ? <Notice tone="error">{error}</Notice> : null}
      <SaveStatus draft={draft} read={() => api.guidedExercise(value.id)} onDiscard={onClose} />
      <div className="settings-actions cbt-step-actions"><Button disabled={busy || index === 0} onClick={() => void move(index - 1)}>Previous</Button>
        {index < template.steps.length - 1 ? <><Button disabled={busy} onClick={() => void move(index + 1)}>Skip</Button><Button variant="primary" disabled={busy} onClick={() => void move(index + 1)}>Next</Button></> : <>
          <Button disabled={busy} onClick={() => void finish(pause, onClose)}>Skip</Button><Button variant="primary" disabled={busy} onClick={() => void finish('completed', onClose)}>{value.status === 'completed' ? 'Save changes and close' : 'Complete reflection'}</Button></>}
      </div>
      <div className="settings-actions cbt-exits"><Button disabled={busy || saving} onClick={() => void finish(pause, onClose)}>Pause</Button><Button variant="quiet" disabled={busy} onClick={() => void finish(pause, onJournal)}>Return to Journal</Button>
        <Button variant="quiet" disabled={busy || planning} onClick={() => { setPlanning(true); setStep(value.answers.action ?? value.answers.next ?? ''); operation.current = crypto.randomUUID(); pendingPlan.current = null; }}>Plan a small action</Button></div>
      {planning ? <section className="act-action-preview" aria-label={`Review ${approach === 'ACT' ? 'an ACT' : 'a CBT'} action`}><h3>One finite action, chosen by you</h3><p>Your reflection and any value remain separate. Only confirming this step creates a plan; scheduling and outcomes stay with that plan.</p>
        <TextArea label="Action to plan" rows={3} value={step} disabled={busy} onChange={(event) => { setStep(event.target.value); operation.current = crypto.randomUUID(); pendingPlan.current = null; }} />
        <div className="settings-actions"><Button variant="primary" busy={busy} disabled={!step.trim()} onClick={() => void plan()}>Create action plan</Button><Button disabled={busy} variant="quiet" onClick={() => { creation.release(); setPlanning(false); setStep(''); }}>Cancel action plan</Button></div></section> : null}
      <CbtSupport />
    </div></div>
    <Toggle label={`Include this ${approach} reflection in insights`} checked={value.includeInInsights} onChange={(includeInInsights) => draft.update((record) => ({ ...record, includeInInsights }))} />
    <p className="reading-meta">Started {recordedTime(value.createdAt, preferences.timeZone)}{value.completedAt !== null ? ` · completed ${recordedTime(value.completedAt, preferences.timeZone)}` : ''}. Completion records this reflection only; it does not report an action, value achievement or improvement.</p>
    <RecordHistory read={() => api.guidedExerciseHistory(value.id)} render={(record) => <>{template.steps.map((item) => record.answers[item.key] ? <div key={item.key}><h4>{item.question}</h4><p className="cbt-preserve">{record.answers[item.key]}</p></div> : null)}</>} />
  </section>;
}
