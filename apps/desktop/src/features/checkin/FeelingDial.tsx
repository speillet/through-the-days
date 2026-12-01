import { CircleDashed, Frown, Meh, Smile, Zap } from 'lucide-react';
import { useId, type CSSProperties } from 'react';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import type { ScaleWording } from './scales';

const COLOURS = [
  '#c2413b',
  '#c6533f',
  '#c46b42',
  '#bb7c35',
  '#b28a35',
  '#96933c',
  '#7b984b',
  '#5f985d',
  '#42946d',
  '#328866',
  '#2a7a58',
];
const points = COLOURS.map((colour, value) => {
  const radians = ((135 + value * 27) * Math.PI) / 180;
  return { colour, x: 160 + 126 * Math.cos(radians), y: 150 + 126 * Math.sin(radians) };
});
const arc = (index: number) => {
  const start = points[index],
    end = points[index + 1];
  return `M ${start.x.toFixed(2)} ${start.y.toFixed(2)} A 126 126 0 0 1 ${end.x.toFixed(2)} ${end.y.toFixed(2)}`;
};

/** Native radio choices follow the dial; the arc never substitutes for the saved value. */
export function FeelingDial({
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
  const Icon =
    value === null
      ? CircleDashed
      : kind === 'energy'
        ? Zap
        : value < 5
          ? Frown
          : value === 5
            ? Meh
            : Smile;
  return (
    <fieldset className="score-scale score-scale--dial" aria-describedby={`${id}-hint`}>
      <legend className="score-scale__legend">{wording.legend}</legend>
      <p id={`${id}-hint`} className="score-scale__hint">
        {wording.hint}
      </p>
      <div className="feeling-dial">
        <svg
          viewBox="0 0 320 300"
          className="feeling-dial__arc"
          aria-hidden="true"
          focusable="false"
        >
          <defs>
            {points.slice(0, -1).map((point, index) => (
              <linearGradient
                key={index}
                id={`${id}-arc-${index}`}
                gradientUnits="userSpaceOnUse"
                x1={point.x}
                y1={point.y}
                x2={points[index + 1].x}
                y2={points[index + 1].y}
              >
                <stop stopColor={point.colour} />
                <stop offset="1" stopColor={points[index + 1].colour} />
              </linearGradient>
            ))}
          </defs>
          {points.slice(0, -1).map((_, index) => (
            <path
              key={index}
              d={arc(index)}
              fill="none"
              stroke={
                value !== null && index < value
                  ? `url(#${id}-arc-${index})`
                  : 'var(--color-divider)'
              }
              strokeWidth="9"
              strokeLinecap="round"
            />
          ))}
        </svg>
        <div className="feeling-dial__reading" aria-hidden="true">
          <Icon size={22} strokeWidth={1.5} />
          <span className="feeling-dial__value">{value ?? '—'}</span>
          <span className="feeling-dial__meaning">
            {value === null ? 'Not recorded' : wording.describe(value)}
          </span>
          {value !== null ? <span className="feeling-dial__out-of">out of 10</span> : null}
        </div>
        {points.map((point, option) => (
          <label
            key={option}
            className={`score-scale__option feeling-dial__option${option === value ? ' score-scale__option--checked' : ''}`}
            style={
              {
                left: `${point.x / 3.2}%`,
                top: `${point.y / 3}%`,
                '--dial-colour': point.colour,
              } as CSSProperties
            }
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
            <span className="score-scale__number" aria-hidden="true">
              {option}
            </span>
          </label>
        ))}
      </div>
      <div className="feeling-dial__endpoints" aria-hidden="true">
        <span>{wording.captions.start}</span>
        <span>{wording.captions.end}</span>
      </div>
      <div className="score-scale__summary feeling-dial__summary">
        <p>{value === null ? 'Not recorded' : `Selected: ${value}, ${wording.describe(value)}`}</p>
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
