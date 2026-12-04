import { useState } from 'react';
import type { GuidedTemplate } from '../../api/guided-types';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';
import { ACT_FRAMING, ACT_TEMPLATES } from '../../domain/guided';

/** Reading the catalogue and its questions never creates a record or contacts a provider. */
export function ActCatalogue({ date, busy, onStart }: { date: string; busy: boolean; onStart(template: GuidedTemplate, date: string): Promise<void> }) {
  const [selected, setSelected] = useState<GuidedTemplate | null>(null);
  const [chosenDate, setDate] = useState(date);
  return <section aria-label="Manual ACT exercises" className="act-catalogue">
    <h2>ACT reflections</h2>
    <p>{ACT_FRAMING}</p>
    <p className="reading-meta">These brief reflection tools work offline without AI. They do not diagnose a condition or prescribe treatment.</p>
    <ul className="cbt-records">
      {ACT_TEMPLATES.map((template) => <li key={template.id}>
        <div><h3>{template.title}</h3><p>{template.purpose}</p><p className="reading-meta">{template.steps.length} optional questions</p></div>
        <Button disabled={busy} aria-pressed={selected?.id === template.id} onClick={() => setSelected(template)}>Preview {template.title}</Button>
      </li>)}
    </ul>
    {selected ? <div className="act-preview" aria-label={`${selected.title} preview`}>
      <h3>{selected.title}</h3>
      <ol>{selected.steps.map((step) => <li key={step.key}><p>{step.question}</p>{step.support ? <p className="reading-meta">{step.support}</p> : null}</li>)}</ol>
      <TextField label="Reflection date" type="date" min="0001-01-01" max="9999-12-31" disabled={busy} value={chosenDate} onChange={(event) => setDate(event.target.value)} />
      <div className="settings-actions"><Button variant="primary" busy={busy} onClick={() => void onStart(selected, chosenDate)}>Start ACT reflection</Button>
        <Button variant="quiet" disabled={busy} onClick={() => setSelected(null)}>Close preview</Button></div>
    </div> : null}
  </section>;
}
