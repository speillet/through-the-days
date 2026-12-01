import { Check } from 'lucide-react';
import type { CSSProperties } from 'react';
import { classNames } from '../../components/classNames';
import { TAB_STOP } from '../../components/keyboard';
import { EMOTION_FAMILIES, emotionById, emotionsInFamily, type Emotion } from '../../domain/emotions';
import { EMOTION_SHAPES } from './emotionShapes';
import './emotion-wheel.css';

// A hand-spaced quarter of the cloud, mirrored across its two axes.
// Positions and silhouettes stay attached to the same words between visits.
const places = [
  [262, 60, 30], [156, 116, 30], [270, 122, 31],
  [100, 178, 29], [220, 178, 32], [67, 238, 28],
  [176, 241, 30], [273, 241, 28], [191, 294, 39],
] as const;

export function EmotionWheel({
  emotion,
  idPrefix,
  onChoose,
  onHover,
  onFocusWord,
}: {
  emotion: string;
  idPrefix: string;
  onChoose(id: string): void;
  onHover(emotion: Emotion | null): void;
  onFocusWord(emotion: Emotion | null): void;
}) {
  const chosen = emotionById(emotion);
  return (
    <div className="emotion-wheel" role="group" aria-label="Emotion word cloud">
      <div className="emotion-wheel__cloud">
        <div className="emotion-wheel__centre" role="group" aria-label="Chosen emotion">
          <span>{chosen?.label ?? 'Choose a word'}</span>
        </div>
        {EMOTION_FAMILIES.map((family) => (
          <div
            key={family.id}
            className="emotion-family"
            data-family={family.id}
            role="group"
            aria-labelledby={`${idPrefix}-${family.id}`}
          >
            <p id={`${idPrefix}-${family.id}`} className="emotion-family__label">
              <span className="family-marker" aria-hidden="true" />
              {family.label}
            </p>
            <div className="emotion-family__options">
              {emotionsInFamily(family.id).map((item, index) => {
                const [x, y, width] = places[index];
                const selected = item.id === emotion;
                const right = family.id.startsWith('pleasant-');
                const lower = family.id.endsWith('-low');
                return (
                  <label
                    key={item.id}
                    className={classNames('emotion-bubble', selected && 'emotion-bubble--selected')}
                    style={{
                      '--bubble-x': `${(right ? 320 - x : x) / 3.2}%`,
                      '--bubble-y': `${(lower ? 320 - y : y) / 3.2}%`,
                      '--bubble-width': `${item.id === 'discouraged' ? 34 : width}%`,
                    } as CSSProperties}
                    onMouseEnter={() => onHover(item)}
                    onMouseLeave={() => onHover(null)}
                  >
                    <svg className="emotion-bubble__shape" viewBox="0 0 120 72" preserveAspectRatio="none" aria-hidden="true" focusable="false">
                      <path d={EMOTION_SHAPES[item.id]} />
                    </svg>
                    <input
                      type="radio"
                      className="emotion-bubble__input"
                      name={`${idPrefix}-emotion`}
                      value={item.id}
                      checked={selected}
                      tabIndex={TAB_STOP}
                      aria-describedby={`${idPrefix}-${item.id}-description`}
                      onChange={() => onChoose(item.id)}
                      onFocus={() => onFocusWord(item)}
                      onBlur={() => onFocusWord(null)}
                    />
                    {selected ? <Check className="emotion-bubble__check" aria-hidden="true" size={12} strokeWidth={3} /> : null}
                    <span className="emotion-bubble__label">{item.label}</span>
                  </label>
                );
              })}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
