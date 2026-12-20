import { useState } from 'react';
import type { GuidedTemplate } from '../../api/guided-types';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';
import { CBT_FRAMING, CBT_TEMPLATES, guidedApproach, guidedFraming, guidedTemplate } from '../../domain/guided';

const EXPERIMENT = {
  id: 'experiment', title: 'Behavioural experiment',
  purpose: 'Compare a prediction with what you observe in a small step you choose.',
};
// Reuse the canonical definition, including its original ACT title and questions.
const VALUES = guidedTemplate('act.values-action.v1')!;
const choices = [EXPERIMENT, ...CBT_TEMPLATES, { ...VALUES, title: 'Values-to-action reflection' }];

/** Previewing a choice does not create records or request a model. */
export function ExerciseLibrary({ date, busy, onStart, onExperiment }: {
  date: string; busy: boolean;
  onStart(template: GuidedTemplate, date: string): Promise<void>;
  onExperiment(date: string): Promise<void>;
}) {
  const [selected, setSelected] = useState<string | null>(null);
  const [chosenDate, setDate] = useState(date);
  const choice = choices.find(item => item.id === selected);
  const template = selected ? guidedTemplate(selected) : undefined;
  return <section aria-label="Offline exercise library" className="act-catalogue">
    <h2>Explore an exercise</h2>
    <p>{CBT_FRAMING}</p>
    <p className="reading-meta">These are reflection tools, not a diagnosis or a treatment prescription. An unanswered question or an unreviewed action is not a failure. All choices work offline without AI.</p>
    <ul className="cbt-records">{choices.map(item => <li key={item.id}>
      <div><h3>{item.title}</h3><p>{item.purpose}</p></div>
      <Button disabled={busy} aria-pressed={selected === item.id} onClick={() => setSelected(item.id)}>Preview {item.title}</Button>
    </li>)}</ul>
    {choice ? <div className="act-preview" aria-label={`${choice.title} preview`}>
      <h3>{template?.title ?? choice.title}</h3>
      {template ? <><p>{guidedFraming(template.id)}</p><ol>{template.steps.map(step => <li key={step.key}><p>{step.question}</p>{step.support ? <p className="reading-meta">{step.support}</p> : null}</li>)}</ol></> : <>
        <p>Choose only a step that feels safe and manageable. You can adapt it, leave it unscheduled or decide not to try it. This is not an instruction to confront a fear, change treatment or take a risk.</p>
        <p>The existing action plan keeps your chosen step, prediction, optional review, observation and learning together.</p>
      </>}
      <TextField label={template ? 'Reflection date' : 'Plan date'} type="date" min="0001-01-01" max="9999-12-31" disabled={busy} value={chosenDate} onChange={event => setDate(event.target.value)} />
      <div className="settings-actions"><Button variant="primary" busy={busy} onClick={() => void (template ? onStart(template, chosenDate) : onExperiment(chosenDate))}>
        {template ? `Start ${guidedApproach(template.id)} reflection` : 'Start behavioural experiment'}
      </Button><Button variant="quiet" disabled={busy} onClick={() => setSelected(null)}>Close preview</Button></div>
    </div> : null}
  </section>;
}
