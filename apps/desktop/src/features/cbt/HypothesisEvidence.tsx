import type { CbtHypothesis, CbtJournalSource, CbtQuote } from '../../api/practice-types';
import { Button } from '../../components/Button';
import { HYPOTHESES, SOURCE_FIELDS } from '../../domain/practice';
export function HypothesisEvidence({
  hypothesis,
  sources,
  onSource,
}: {
  hypothesis: CbtHypothesis;
  sources: Pick<CbtJournalSource, 'date' | 'slot' | 'field'>[];
  onSource(index: number): void;
}) {
  function quote(quote: CbtQuote) {
    const index = Number(quote.source.replace('source-', '')) - 1,
      source = sources[index];
    return (
      <div className="cbt-citation">
        <blockquote className="cbt-preserve">{quote.quote}</blockquote>
        {source ? (
          <Button variant="quiet" size="small" onClick={() => onSource(index)}>
            {source.date} · {source.slot === 'morning' ? 'Morning' : 'Evening'} ·{' '}
            {SOURCE_FIELDS[source.field]}
          </Button>
        ) : (
          <p>Source unavailable</p>
        )}
      </div>
    );
  }
  const components = [
    ['Situation', hypothesis.cycle.situation],
    ['Thought', hypothesis.cycle.thought],
    ['Feeling', hypothesis.cycle.feeling],
    ['Response', hypothesis.cycle.response],
    ['Possible short-term consequence', hypothesis.cycle.shortTerm],
    ['Possible longer-term consequence', hypothesis.cycle.longerTerm],
  ] as const;
  return (
    <>
      <p>{HYPOTHESES[hypothesis.kind]}</p>
      <p className="reading-meta">
        {hypothesis.recurring
          ? 'Possible recurrence in these selected records'
          : 'A situation-specific hypothesis'}{' '}
        · Connections remain tentative.
      </p>
      <h3>Supporting passages</h3>
      {hypothesis.evidence.map((q, i) => (
        <div key={i}>{quote(q)}</div>
      ))}
      {hypothesis.qualifying.length ? (
        <>
          <h3>Qualifying passages and exceptions</h3>
          {hypothesis.qualifying.map((q, i) => (
            <div key={i}>{quote(q)}</div>
          ))}
        </>
      ) : null}
      <details>
        <summary>Inspect the possible cycle</summary>
        <dl className="cbt-cycle">
          {components.map(([label, value]) => (
            <div key={label}>
              <dt>{label}</dt>
              <dd>{value ? quote(value) : 'Not reported in these selected passages.'}</dd>
            </div>
          ))}
        </dl>
        <p className="reading-meta">
          These links are possibilities to check, not an established causal chain. What missing
          detail would you want to clarify?
        </p>
      </details>
    </>
  );
}
