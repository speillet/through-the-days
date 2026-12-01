import type { CSSProperties } from 'react';
import { TAB_STOP } from '../../components/keyboard';
import { EMOTION_FAMILIES, type EmotionFamilyId } from '../../domain/emotions';

const sectors: Record<EmotionFamilyId, { rotation: number; left: string; top: string }> = {
  'unpleasant-high': { rotation: 180, left: '25%', top: '25%' },
  'pleasant-high': { rotation: 270, left: '75%', top: '25%' },
  'unpleasant-low': { rotation: 90, left: '25%', top: '75%' },
  'pleasant-low': { rotation: 0, left: '75%', top: '75%' },
};

export function EmotionWheel({
  chosen,
  onExplore,
}: {
  chosen: string | null;
  onExplore(family: EmotionFamilyId): void;
}) {
  return (
    <div className="emotion-wheel" role="group" aria-label="Explore emotion families">
      <svg viewBox="0 0 280 280" aria-hidden="true" focusable="false">
        {EMOTION_FAMILIES.map((family) => (
          <circle
            key={family.id}
            cx="140"
            cy="140"
            r="98"
            fill="none"
            stroke={`var(--family-${family.id}-soft)`}
            strokeWidth="76"
            strokeDasharray="148 468"
            transform={`rotate(${sectors[family.id].rotation} 140 140)`}
          />
        ))}
      </svg>
      <div className="emotion-wheel__centre" role="group" aria-label="Chosen emotion">
        {chosen || 'Choose a word'}
      </div>
      {EMOTION_FAMILIES.map((family) => (
        <button
          key={family.id}
          type="button"
          className="emotion-wheel__family"
          tabIndex={TAB_STOP}
          style={
            {
              left: sectors[family.id].left,
              top: sectors[family.id].top,
              '--wheel-colour': `var(--family-${family.id}-strong)`,
            } as CSSProperties
          }
          aria-label={`Explore ${family.label.toLowerCase()} emotions`}
          onClick={() => onExplore(family.id)}
        >
          {family.label}
        </button>
      ))}
    </div>
  );
}
