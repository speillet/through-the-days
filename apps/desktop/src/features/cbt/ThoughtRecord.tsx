import { useEffect, useRef, useState } from 'react';
import { usePracticePort } from '../../api/client';
import type { CbtSession } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { TextArea } from '../../components/TextField';
import { Toggle } from '../../components/Toggle';
import { TAB_STOP } from '../../components/keyboard';
import { CBT_STEPS } from '../../domain/cbt';
import { useLeaveGuard } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { ThoughtAi } from './ThoughtAi';
import { ThoughtAnswerEditor } from './ThoughtAnswerEditor';
import { CbtSupport } from './Support';
import { toCommandError } from '../../api/client';
import { useCbtDraft } from './drafts';
import { RecordHistory, SaveStatus, recordedTime } from './RecordTools';

export function ThoughtRecord({ initial, onClose, onJournal, onPlan }: {
  initial: CbtSession; onClose(): void; onJournal(session: CbtSession): Promise<void>; onPlan(session: CbtSession): Promise<void>;
}) {
  const api = usePracticePort();
  const { preferences } = usePreferences();
  const { value, draft, saving, replacement } = useCbtDraft('session', initial, (session) => api.saveCbtSession(session));
  const [actionError, setActionError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [correctionEpoch, setCorrectionEpoch] = useState(0);
  const question = useRef<HTMLHeadingElement>(null);
  useLeaveGuard(draft.flush);
  useEffect(() => { question.current?.focus(); }, [value.step]);
  const current = value.answers[value.step];
  function answer(change: Partial<typeof current>) {
    draft.update((session) => ({ ...session, answers: session.answers.map((old, index) => index === session.step ? { ...old, ...change } : old) }));
  }
  async function move(step: number) {
    if (busy) return;
    setCorrectionEpoch((epoch) => epoch + 1);
    if (!(await draft.flush())) return;
    const previous = draft.current().value.step;
    setBusy(true);
    draft.update((session) => ({ ...session, step }));
    if (!(await draft.flush())) draft.update((session) => ({ ...session, step: previous }));
    setBusy(false);
  }
  async function finish(status: CbtSession['status'], after: (session: CbtSession) => void | Promise<void>) {
    if (busy) return;
    setCorrectionEpoch((epoch) => epoch + 1);
    if (!(await draft.flush())) return;
    setBusy(true);
    draft.update((session) => ({ ...session, status }));
    try { if (await draft.flush()) await after(draft.current().value); }
    catch (caught) { setActionError(toCommandError(caught).message); }
    finally { setBusy(false); }
  }
  const prompt = preferences.gentle && value.step === 1 ? 'What emotions did you notice?' : CBT_STEPS[value.step].question;
  return <section aria-label="Thought record" className="cbt-record">
    <div className="cbt-record-header">
      <p className="reading-meta">Thought record · {value.date} · {value.status === 'completed' ? 'Completed' : 'In progress'}</p>
      <Button variant="quiet" onClick={() => void finish(value.status === 'completed' ? 'completed' : 'paused', onClose)}>Back to exercises</Button>
    </div>
    <div className="cbt-thought-layout">
      <nav aria-label="Thought record stages"><ol className="cbt-stages">
        {CBT_STEPS.map((step, index) => <li key={step.label}>
          <button type="button" tabIndex={TAB_STOP} aria-current={index === value.step ? 'step' : undefined}
            disabled={busy} onClick={() => void move(index)}><span aria-hidden="true">{index + 1}</span>{step.label}</button>
        </li>)}
      </ol></nav>
      <div className="cbt-question">
        <p className="reading-meta">Step {value.step + 1} of 7 · every answer is optional</p>
        <h2 ref={question} tabIndex={-1}>{prompt}</h2>
        <ThoughtAnswerEditor key={`${value.id}:${value.step}:${replacement}`} draft={draft} step={value.step} workEpoch={correctionEpoch} />
        {!preferences.gentle && [1, 6].includes(value.step) ? <label className="reading-field">
          Emotion intensity (0–10), optional
          <select tabIndex={TAB_STOP} value={current.intensity ?? ''} onChange={(event) => answer({ intensity: event.target.value === '' ? null : Number(event.target.value) })}>
            <option value="">Not recorded</option>{Array.from({ length: 11 }, (_, n) => <option key={n} value={n}>{n}</option>)}
          </select>
        </label> : null}
        {value.step === 6 ? <>
          <TextArea label="A small step you might try, optional" rows={3} value={current.nextStep} tabIndex={TAB_STOP}
            onChange={(event) => answer({ nextStep: event.target.value })} />
          <p className="reading-meta">Your feelings can stay the same. Completing a reflection does not require feeling better.</p>
        </> : null}
        {actionError ? <p role="alert">{actionError}</p> : null}
        <SaveStatus draft={draft} read={() => api.cbtSession(value.id)} onDiscard={onClose} />
        <div className="settings-actions cbt-step-actions">
          <Button disabled={value.step === 0 || busy} onClick={() => void move(value.step - 1)}>Previous</Button>
          {value.step < 6 ? <><Button disabled={busy} onClick={() => void move(value.step + 1)}>Skip</Button>
            <Button variant="primary" disabled={busy} onClick={() => void move(value.step + 1)}>Next</Button></> :
            <Button variant="primary" disabled={busy} onClick={() => void finish('completed', onClose)}>{value.status === 'completed' ? 'Save changes and close' : 'Complete thought record'}</Button>}
        </div>
        <div className="settings-actions cbt-exits">
          <Button disabled={busy || saving} onClick={() => void finish(value.status === 'completed' ? 'completed' : 'paused', onClose)}>Pause</Button>
          <Button variant="quiet" disabled={busy} onClick={() => void finish(value.status === 'completed' ? 'completed' : 'paused', onJournal)}>Return to Journal</Button>
          <Button variant="quiet" disabled={busy} onClick={() => void finish(value.status, onPlan)}>Plan a small action</Button>
        </div>
        <ThoughtAi reflectionId={value.id} step={value.step} text={current.text} retained={value.retainedPrompts} retain={(prompt) => draft.update((record) => ({ ...record, retainedPrompts: [...record.retainedPrompts, prompt] }))} />
        {value.retainedPrompts.filter((prompt) => prompt.step === value.step).map((prompt) => <div className="cbt-suggestion" key={prompt.id}>
          <p className="reading-meta">Saved AI prompt · {prompt.model} · {prompt.promptVersion} · editable by you</p>
          <blockquote className="cbt-preserve">{prompt.sourceQuote}</blockquote>
          <TextArea label="Saved AI prompt" value={prompt.text} rows={3} onChange={(event) => draft.update((record) => ({ ...record, retainedPrompts: record.retainedPrompts.map((item) => item.id === prompt.id ? { ...item, text: event.target.value } : item) }))} />
          <Button variant="quiet" onClick={() => draft.update((record) => ({ ...record, retainedPrompts: record.retainedPrompts.filter((item) => item.id !== prompt.id) }))}>Delete saved AI prompt</Button>
          <p className="reading-meta">Earlier saved versions remain in history until this worksheet is permanently deleted.</p>
        </div>)}
        <CbtSupport />
      </div>
    </div>
    <Toggle label="Include this worksheet in insights" checked={value.includeInInsights}
      onChange={(includeInInsights) => draft.update((session) => ({ ...session, includeInInsights }))} />
    <p className="reading-meta">Started {recordedTime(value.createdAt, preferences.timeZone)}{value.completedAt !== null ? ` · completed ${recordedTime(value.completedAt, preferences.timeZone)}` : ''}</p>
    <RecordHistory read={() => api.cbtSessionHistory(value.id)} render={(record) => <>
      {record.retainedPrompts.map((prompt) => <div key={prompt.id}><h4>Saved AI prompt · {CBT_STEPS[prompt.step].label}</h4>
        <p className="reading-meta">{prompt.model} · {prompt.promptVersion} · {recordedTime(prompt.savedAt, preferences.timeZone)}</p>
        <blockquote className="cbt-preserve">{prompt.sourceQuote}</blockquote><p className="cbt-preserve">{prompt.text}</p></div>)}
      {record.answers.map((answer, index) => answer.text || answer.nextStep || (!preferences.gentle && answer.intensity !== null) ? <div key={index}>
        <h4>{CBT_STEPS[index].label}</h4>{answer.text ? <p className="cbt-preserve">{answer.text}</p> : null}
        {!preferences.gentle && answer.intensity !== null ? <p>Intensity: {answer.intensity}</p> : null}
        {answer.nextStep ? <p className="cbt-preserve">{answer.nextStep}</p> : null}
      </div> : null)}
    </>} />
  </section>;
}
