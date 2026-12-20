import type { GuidedExercise } from '../../api/guided-types';
import { Button } from '../../components/Button';
import { guidedApproach, guidedExcerpt, guidedTemplate } from '../../domain/guided';

export function GuidedCollection({ records, approach, busy, onOpen, onTrash }: {
  records: GuidedExercise[]; approach: 'CBT' | 'ACT'; busy: boolean;
  onOpen(record: GuidedExercise): void; onTrash(record: GuidedExercise): void;
}) {
  const saved = records.filter(record => guidedApproach(record.templateId) === approach);
  return <>
    <h2>Saved {approach} reflections</h2>
    {!saved.length ? <p>No saved {approach} reflections yet. Preview a template to begin.</p> : <ul className="cbt-records">{saved.map(record => <li key={record.id}>
      <div><h3>{guidedTemplate(record.templateId)?.title ?? 'Unsupported reflection'}</h3>
        <p className="reading-meta">{record.date} · {record.status === 'completed' ? 'Completed' : record.status === 'paused' ? 'Paused' : 'In progress'}</p>
        {guidedExcerpt(record) ? <p className="cbt-source-excerpt">{guidedExcerpt(record)}</p> : null}
      </div>
      <div className="settings-actions"><Button onClick={() => onOpen(record)}>{record.status === 'completed' ? 'Open' : 'Resume'} {approach} reflection</Button>
        <Button variant="quiet" disabled={busy} onClick={() => onTrash(record)}>Move {approach} reflection to Trash</Button></div>
    </li>)}</ul>}
  </>;
}
