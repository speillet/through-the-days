import { guidedApproach } from '../../domain/guided';
import type { CbtEvidence } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { outcomeLabel } from '../../domain/cbt';
import { formatLongDate } from '../../domain/dates';
import { useNavigation } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { recordedTime } from '../cbt/RecordTools';

/** Bounded excerpts from the same authorised projection used by the native weekly summary. */
export function CbtSources({ worksheets, plans, guided = [] }: Pick<CbtEvidence, 'worksheets' | 'plans' | 'guided'>) {
  const { navigate } = useNavigation();
  const { preferences } = usePreferences();
  return <div className="cbt-source-list">
    {worksheets.map((record) => <article key={record.id} className="cbt-source" aria-label="Thought record source">
      <h3>Thought record</h3>
      <p className="reading-meta">{formatLongDate(record.date)} · {record.status === 'completed' ? 'Completed' : record.status === 'paused' ? 'Paused' : 'In progress'}</p>
      {record.situation ? <p className="cbt-source-excerpt">{record.situation}</p> : null}
      {record.completedAt !== null ? <p className="reading-meta">Completed {recordedTime(record.completedAt, preferences.timeZone)}</p> : null}
      <Button size="small" variant="quiet" onClick={() => navigate('cbt', { sessionId: record.id })}>Open worksheet</Button>
    </article>)}
    {guided.map((record) => <article key={record.id} className="cbt-source" aria-label={`${guidedApproach(record.templateId)} reflection source`}>
      <h3>{guidedApproach(record.templateId)} · {record.title}</h3>
      <p className="reading-meta">{formatLongDate(record.date)} · {record.status === 'completed' ? 'Completed' : record.status === 'paused' ? 'Paused' : 'In progress'}</p>
      {record.excerpt ? <p className="cbt-source-excerpt">{record.excerpt}</p> : null}
      {record.completedAt !== null ? <p className="reading-meta">Completed {recordedTime(record.completedAt, preferences.timeZone)}</p> : null}
      <Button size="small" variant="quiet" onClick={() => navigate('cbt', { guidedId: record.id })}>Open {guidedApproach(record.templateId)} reflection</Button>
    </article>)}
    {plans.map((record) => <article key={record.id} className="cbt-source" aria-label="Action plan source">
      <h3>{record.guidedExerciseId ? 'Reflection-origin action · ' : ''}{record.kind === 'activation' ? 'Behavioural activation plan' : 'Problem-solving plan'}</h3>
      <p className="reading-meta">{formatLongDate(record.date)} · {outcomeLabel(record.outcome)}</p>
      {record.step ? <p className="cbt-source-excerpt">{record.step}</p> : null}
      {record.prediction ? <p className="cbt-source-excerpt"><strong>Prediction: </strong>{record.prediction}</p> : null}
      {record.observation ? <p className="cbt-source-excerpt"><strong>Observation: </strong>{record.observation}</p> : null}
      {record.lesson ? <p className="cbt-source-excerpt"><strong>Lesson: </strong>{record.lesson}</p> : null}
      {record.outcomeAt !== null ? <p className="reading-meta">First reviewed {recordedTime(record.outcomeAt, record.reviewTimeZone)}</p> : null}
      <Button size="small" variant="quiet" onClick={() => navigate('cbt', { planId: record.id })}>Open action plan</Button>
    </article>)}
  </div>;
}
