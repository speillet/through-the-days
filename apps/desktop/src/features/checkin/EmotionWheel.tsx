import { Check } from 'lucide-react';
import type { CSSProperties, RefObject } from 'react';
import { Button } from '../../components/Button';
import { classNames } from '../../components/classNames';
import { TAB_STOP } from '../../components/keyboard';
import {
  EMOTION_FAMILIES,
  OVERVIEW_EMOTION_IDS,
  emotionById,
  type Emotion,
  type EmotionFamilyId,
} from '../../domain/emotions';
import { EMOTION_SHAPES } from './emotionShapes';
import './emotion-wheel.css';

// The original nine positions remain attached to the original overview words.
// Focus and search use natural wrapping instead of extending this fixed map.
const places = [
  [262, 60, 30], [156, 116, 30], [270, 122, 31],
  [100, 178, 29], [220, 178, 32], [67, 238, 28],
  [176, 241, 30], [273, 241, 28], [191, 294, 39],
] as const;

interface EmotionWheelProps {
  emotion: string;
  idPrefix: string;
  family: EmotionFamilyId | null;
  query: string;
  results: readonly Emotion[];
  wheelRef: RefObject<HTMLDivElement | null>;
  familyRefs: RefObject<Partial<Record<EmotionFamilyId, HTMLButtonElement | null>>>;
  onExplore(family: EmotionFamilyId): void;
  onChoose(id: string): void;
  onHover(emotion: Emotion | null): void;
  onFocusWord(emotion: Emotion | null): void;
}

export function EmotionWheel({
  emotion, idPrefix, family, query, results, wheelRef, familyRefs,
  onExplore, onChoose, onHover, onFocusWord,
}: EmotionWheelProps) {
  const chosen = emotionById(emotion);
  const overview = !family && !query;

  function bubble(item: Emotion, position?: readonly [number, number, number]) {
    const selected = item.id === emotion;
    const right = item.family.startsWith('pleasant-');
    const lower = item.family.endsWith('-low');
    const style = position ? {
      '--bubble-x': `${(right ? 320 - position[0] : position[0]) / 3.2}%`,
      '--bubble-y': `${(lower ? 320 - position[1] : position[1]) / 3.2}%`,
      '--bubble-width': `${item.id === 'discouraged' ? 34 : position[2]}%`,
    } as CSSProperties : undefined;
    return (
      <label
        key={item.id}
        className={classNames('emotion-bubble', selected && 'emotion-bubble--selected')}
        data-emotion={item.id}
        data-family={item.family}
        style={style}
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
        <span className="emotion-bubble__label" data-label={item.label}><span>{item.label}</span></span>
      </label>
    );
  }

  return (
    <div
      ref={wheelRef}
      className={classNames('emotion-wheel', overview ? 'emotion-wheel--overview' : 'emotion-wheel--explore')}
      data-view={query ? 'search' : family ? 'family' : 'overview'}
      role="group"
      aria-label="Emotion word cloud"
    >
      {!overview && !family ? (
        <div className="emotion-wheel__family-links" role="group" aria-label="Explore emotion families">
          {EMOTION_FAMILIES.map((item) => (
            <Button
              key={item.id}
              ref={(node) => { familyRefs.current[item.id] = node; }}
              variant="quiet"
              size="small"
              data-family={item.id}
              onClick={() => onExplore(item.id)}
              aria-label={`Explore ${item.label}`}
            >
              <span className="family-marker" aria-hidden="true" />{item.label}
            </Button>
          ))}
        </div>
      ) : null}
      <div className="emotion-wheel__cloud">
        {overview ? (
          <>
            <div className="emotion-wheel__centre" role="group" aria-label="Chosen emotion">
              <span>{chosen?.label ?? 'Choose a word'}</span>
            </div>
            {EMOTION_FAMILIES.map((item) => (
              <div
                key={item.id}
                className="emotion-family"
                data-family={item.id}
                role="group"
                aria-label={item.label}
              >
                <p id={`${idPrefix}-${item.id}`} className="emotion-family__label">
                  <Button
                    ref={(node) => { familyRefs.current[item.id] = node; }}
                    variant="quiet"
                    size="small"
                    aria-label={`Explore ${item.label}`}
                    onClick={() => onExplore(item.id)}
                  >
                    <span className="family-marker" aria-hidden="true" />{item.label}
                  </Button>
                </p>
                <div className="emotion-family__options">
                  {OVERVIEW_EMOTION_IDS[item.id].map((emotionId, index) => {
                    const word = emotionById(emotionId);
                    return word ? bubble(word, places[index]) : null;
                  })}
                </div>
              </div>
            ))}
          </>
        ) : (
          <div className="emotion-wheel__results" role="group" aria-label={query ? 'Matching emotions' : 'Focused family emotions'}>
            {results.map((item) => bubble(item))}
          </div>
        )}
      </div>
    </div>
  );
}
