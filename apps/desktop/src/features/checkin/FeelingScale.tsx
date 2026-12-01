import { Check } from 'lucide-react';
import { useId, type CSSProperties } from 'react';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import type { ScaleWording } from './scales';
import './feeling-scale.css';

/** A compact native radio scale: missing input never stands in for a midpoint. */
export function FeelingScale({
  wording,
  value,
  kind,
  onChange,
}: {
  wording: ScaleWording;
  value: number | null;
  kind: 'mood' | 'energy';
  onChange(value: number | null): void;
}) {
  const id = useId();
  return (
    <fieldset className="feeling-scale" data-kind={kind} aria-describedby={`${id}-hint`}>
      <legend className="score-scale__legend">{wording.legend}</legend>
      <p id={`${id}-hint`} className="score-scale__hint">
        {wording.hint}
      </p>
      <div className="feeling-scale__options">
        {Array.from({ length: 11 }, (_, option) => (
          <label
            key={option}
            className={`feeling-scale__option${option === value ? ' feeling-scale__option--checked' : ''}`}
          >
            <input
              type="radio"
              className="score-scale__input"
              name={id}
              value={option}
              checked={value === option}
              tabIndex={TAB_STOP}
              aria-label={`${option}, ${wording.describe(option)}`}
              onChange={() => onChange(option)}
            />
            <span aria-hidden="true">{option}</span>
          </label>
        ))}
      </div>
      <div className="feeling-scale__meter" aria-hidden="true">
        {value !== null ? (
          <span style={{ '--score-fill': value === 0 ? '3px' : `${value * 10}%` } as CSSProperties} />
        ) : null}
      </div>
      <div className="score-scale__summary feeling-scale__summary">
        <p>
          {value === null ? (
            'Not recorded'
          ) : (
            <>
              <Check aria-hidden="true" size={14} />
              Selected: {value}, {wording.describe(value)}
            </>
          )}
        </p>
        {value !== null ? (
          <Button
            variant="quiet"
            size="small"
            aria-label={wording.clearLabel}
            onClick={() => onChange(null)}
          >
            Clear
          </Button>
        ) : null}
      </div>
    </fieldset>
  );
}
