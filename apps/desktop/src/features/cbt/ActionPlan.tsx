import { useState } from 'react';
import { toCommandError, usePracticePort } from '../../api/client';
import type { CbtActionPlan, CbtOutcome } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { TextArea, TextField } from '../../components/TextField';
import { Toggle } from '../../components/Toggle';
import { TAB_STOP } from '../../components/keyboard';
import { CBT_OUTCOMES, outcomeLabel } from '../../domain/cbt';
import { useLeaveGuard, useNavigation } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { CbtSupport } from './Support';
import { useCbtDraft } from './drafts';
import { RecordHistory, SaveStatus, recordedTime } from './RecordTools';

export function ActionPlan({ initial, onClose, onJournal }: { initial: CbtActionPlan; onClose(): void; onJournal(plan: CbtActionPlan): Promise<void> }) {
  const api = usePracticePort();
  const { preferences } = usePreferences();
  const { navigate } = useNavigation();
  const { value, draft } = useCbtDraft('plan', initial, (plan) => api.saveCbtActionPlan(plan));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  useLeaveGuard(draft.flush);
  const update = (change: Partial<CbtActionPlan>) => draft.update((plan) => ({ ...plan, ...change }));
  const plannedZone = value.plannedLocalTime ? value.plannedTimeZone : preferences.timeZone;
  const reviewZone = value.reviewLocalTime ? value.reviewTimeZone : preferences.timeZone;
  async function close(journal = false) {
    if (busy) return;
    setBusy(true); setError(null);
    try { if (await draft.flush()) { if (journal) await onJournal(draft.current().value); else onClose(); } }
    catch (caught) { setError(toCommandError(caught).message); }
    finally { setBusy(false); }
  }
  return <section aria-label="Small action plan" className="cbt-record">
    <div className="cbt-record-header"><div><h2>A small action, then a chance to learn</h2>
      <p className="reading-meta">{value.date} · {outcomeLabel(value.outcome)}</p></div>
      <Button variant="quiet" onClick={() => void close()}>Back to exercises</Button></div>
    {value.guidedExerciseId ? <aside className="cbt-practice-context"><p>This finite action came from an ACT reflection. Its outcome is separate from the reflection and any personally chosen value.</p><Button variant="quiet" disabled={busy} onClick={() => { void draft.flush().then((saved) => { if (saved) navigate('cbt', { guidedId: value.guidedExerciseId! }); }); }}>Open originating ACT reflection</Button></aside> : null}
    <div className="cbt-plan-grid">
      <fieldset className="cbt-fieldset"><legend>The small step</legend>
        <label className="reading-field">Kind of plan<select tabIndex={TAB_STOP} value={value.kind}
          onChange={(event) => update({ kind: event.target.value as CbtActionPlan['kind'] })}>
          <option value="activation">Behavioural activation</option><option value="problemSolving">Problem solving</option>
        </select></label>
        {value.kind === 'problemSolving' ? <>
          <TextArea label="What is the specific problem?" value={value.problem} tabIndex={TAB_STOP} onChange={(event) => update({ problem: event.target.value })} />
          <TextArea label="What can you influence?" value={value.controllable} tabIndex={TAB_STOP} onChange={(event) => update({ controllable: event.target.value })} />
          <TextArea label="What is outside your control?" value={value.uncontrollable} tabIndex={TAB_STOP} onChange={(event) => update({ uncontrollable: event.target.value })} />
          <p className="reading-meta">Consider two or three options, then choose one feasible step. More checking does not have to be the answer.</p>
          {value.options.map((option, index) => <TextField key={index} label={`Possible option ${index + 1}${index === 2 ? ', optional' : ''}`} value={option} tabIndex={TAB_STOP}
            onChange={(event) => update({ options: value.options.map((old, at) => at === index ? event.target.value : old) })} />)}
        </> : null}
        <TextArea label="What small step would you like to try?" value={value.step} rows={4} tabIndex={TAB_STOP} onChange={(event) => update({ step: event.target.value })} />
        <TextArea label="What do you predict might happen?" value={value.prediction} tabIndex={TAB_STOP} onChange={(event) => update({ prediction: event.target.value })} />
        {!preferences.gentle ? <label className="reading-field">Estimated effort, optional<select tabIndex={TAB_STOP} value={value.effort ?? ''}
          onChange={(event) => update({ effort: event.target.value === '' ? null : event.target.value as CbtActionPlan['effort'] })}>
          <option value="">Not recorded</option><option value="low">Low</option><option value="medium">Medium</option><option value="high">High</option>
        </select></label> : null}
        <TextField type="datetime-local" label="When might you try it? Optional" value={value.plannedLocalTime} tabIndex={TAB_STOP}
          hint={`In ${plannedZone}. You can also leave it unscheduled.`}
          onChange={(event) => update({ plannedLocalTime: event.target.value, plannedTimeZone: plannedZone })} />
        <TextArea label="What might get in the way?" value={value.obstacles} tabIndex={TAB_STOP} onChange={(event) => update({ obstacles: event.target.value })} />
        <TextArea label="How could you make it smaller or adapt it?" value={value.adaptation} tabIndex={TAB_STOP} onChange={(event) => update({ adaptation: event.target.value })} />
      </fieldset>
      <fieldset className="cbt-fieldset"><legend>When you return to it</legend>
        <TextField type="datetime-local" label="Optional review time" value={value.reviewLocalTime} tabIndex={TAB_STOP}
          hint={`In ${reviewZone}. A clock-change time that is ambiguous or does not exist needs a different choice.`}
          onChange={(event) => update({ reviewLocalTime: event.target.value, reviewTimeZone: reviewZone, reminderEnabled: event.target.value ? value.reminderEnabled : false })} />
        <Toggle label="Offer one reminder at a check-in" checked={value.reminderEnabled}
          disabled={!value.reviewLocalTime || value.reminderConsumedAt !== null}
          hint={value.reminderConsumedAt !== null ? 'This plan’s one reminder has already been offered.' : 'Off by default. Inside the app only; Skip dismisses it without an outcome.'}
          onChange={(reminderEnabled) => update({ reminderEnabled })} />
        <label className="reading-field">What happened?<select tabIndex={TAB_STOP} value={value.outcome ?? ''}
          onChange={(event) => update({ outcome: event.target.value === '' ? null : event.target.value as CbtOutcome })}>
          <option value="">Not reviewed</option>{CBT_OUTCOMES.map((item) => <option key={item.value} value={item.value}>{item.label}</option>)}
        </select></label>
        <p className="reading-meta">Not yet and a missing review stay unknown. They are not failure scores.</p>
        <TextArea label="What did you try or observe?" value={value.observation} rows={4} tabIndex={TAB_STOP} onChange={(event) => update({ observation: event.target.value })} />
        <TextArea label="What would you like to remember or try differently?" value={value.lesson} rows={4} tabIndex={TAB_STOP} onChange={(event) => update({ lesson: event.target.value })} />
        {value.outcomeAt !== null ? <p className="reading-meta">First reviewed {recordedTime(value.outcomeAt, preferences.timeZone)}. Later edits keep this time.</p> : null}
      </fieldset>
    </div>
    {error ? <p role="alert">{error}</p> : null}
    <SaveStatus draft={draft} read={() => api.cbtActionPlan(value.id)} onDiscard={onClose} />
    <Toggle label="Include this plan in insights" checked={value.includeInInsights} onChange={(includeInInsights) => update({ includeInInsights })} />
    <div className="settings-actions"><Button variant="primary" busy={busy} onClick={() => void close()}>Save and return to exercises</Button>
      <Button onClick={() => void close(true)}>Return to Journal</Button></div>
    <p className="reading-meta">Started {recordedTime(value.createdAt, preferences.timeZone)}</p>
    <CbtSupport />
    <RecordHistory read={() => api.cbtActionPlanHistory(value.id)} render={(record) => <>
      <p>{record.kind === 'activation' ? 'Behavioural activation' : 'Problem solving'}</p>
      {[['Problem', record.problem], ['Within your influence', record.controllable], ['Outside your control', record.uncontrollable], ...record.options.map((option, index) => [`Option ${index + 1}`, option]), ['Obstacles', record.obstacles], ['Adaptation', record.adaptation]].filter(([, text]) => text).map(([label, text]) => <p key={label} className="cbt-preserve">{label}: {text}</p>)}
      {!preferences.gentle && record.effort ? <p>Effort: {record.effort}</p> : null}
      {record.plannedAt !== null ? <p>Planned: {recordedTime(record.plannedAt, record.plannedTimeZone)}</p> : null}
      {record.reviewAt !== null ? <p>Review: {recordedTime(record.reviewAt, record.reviewTimeZone)}</p> : null}
      <p className="cbt-preserve">{record.step}</p>{record.prediction ? <p className="cbt-preserve">Prediction: {record.prediction}</p> : null}
      <p>{outcomeLabel(record.outcome)}</p>{record.observation ? <p className="cbt-preserve">{record.observation}</p> : null}
      {record.lesson ? <p className="cbt-preserve">{record.lesson}</p> : null}
    </>} />
  </section>;
}
