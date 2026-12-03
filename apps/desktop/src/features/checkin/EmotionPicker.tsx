// Local discovery of the English emotion vocabulary. A chosen word is
// shown with a check mark and in words, never by colour alone, and is never
// corrected to match the scores. "Another emotion…" keeps the person's own word.

import { useEffect, useId, useRef, useState } from 'react';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';
import { EMOTIONS, emotionById, emotionsInFamily, familyById, type Emotion, type EmotionFamilyId } from '../../domain/emotions';
import { EmotionWheel } from './EmotionWheel';

interface EmotionPickerProps {
  emotion: string;
  anotherEmotion: string;
  onEmotionChange(id: string): void;
  onAnotherEmotionChange(text: string): void;
}

export function EmotionPicker({ emotion, anotherEmotion, onEmotionChange, onAnotherEmotionChange }: EmotionPickerProps) {
  const id = useId();
  const [hovered, setHovered] = useState<Emotion | null>(null);
  const [focused, setFocused] = useState<Emotion | null>(null);
  const [anotherOpen, setAnotherOpen] = useState(anotherEmotion !== '');
  const [focusAnother, setFocusAnother] = useState(false);
  const anotherRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');
  const [family, setFamily] = useState<EmotionFamilyId | null>(null);
  const returnContext = useRef<{ query: string; family: EmotionFamilyId } | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const wheelRef = useRef<HTMLDivElement>(null);
  const familyRefs = useRef<Partial<Record<EmotionFamilyId, HTMLButtonElement | null>>>({});
  const [focusRequest, setFocusRequest] = useState<'word' | 'back' | null>(null);
  const normalizedQuery = query.trim().toLocaleLowerCase('en');
  const results = normalizedQuery
    ? EMOTIONS.filter((item) => item.label.toLocaleLowerCase('en').includes(normalizedQuery))
    : family ? emotionsInFamily(family) : [];
  const chosen = emotionById(emotion) ?? null;
  const shown = hovered ?? focused ?? chosen;

  useEffect(() => {
    if (!focusAnother) return;
    setFocusAnother(false);
    anotherRef.current?.focus();
  }, [focusAnother]);

  useEffect(() => {
    if (!focusRequest) return;
    setFocusRequest(null);
    if (focusRequest === 'word') {
      const radios = Array.from(wheelRef.current?.querySelectorAll<HTMLInputElement>('input[type="radio"]') ?? []);
      const word = radios.find((radio) => radio.value === emotion) ?? radios[0];
      word?.focus({ preventScroll: true });
      // A selected word may be below the scrollable results' fold. Reveal only the nearest
      // necessary area, immediately even when the person's general scrolling is smooth.
      word?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
    } else {
      const invokingFamily = returnContext.current?.family;
      const control = (invokingFamily ? familyRefs.current[invokingFamily] : null) ?? searchRef.current;
      control?.focus({ preventScroll: true });
      control?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
      returnContext.current = null;
    }
  }, [focusRequest, emotion]);

  function browseQuery(value: string) {
    setQuery(value);
    setHovered(null);
    setFocused(null);
  }

  function exploreFamily(nextFamily: EmotionFamilyId) {
    returnContext.current = { query, family: nextFamily };
    setFamily(nextFamily);
    browseQuery('');
    setFocusRequest('word');
  }

  return (
    <fieldset className="emotion-picker" aria-describedby={`${id}-hint`}>
      <legend className="emotion-picker__legend">Which word fits?</legend>
      <p id={`${id}-hint`} className="emotion-picker__hint">
        Optional. Choose the word that feels closest, even if it doesn't match your scores.
      </p>
      <div className="emotion-picker__search">
        <TextField
          ref={searchRef}
          label="Search emotions"
          placeholder="Find a word…"
          value={query}
          onChange={(event) => browseQuery(event.currentTarget.value)}
        />
        {query ? (
          <Button variant="quiet" size="small" onClick={() => { browseQuery(''); searchRef.current?.focus(); }}>
            Clear search
          </Button>
        ) : null}
      </div>
      {family ? (
        <div className="emotion-picker__navigation">
          <Button
            variant="quiet"
            size="small"
            onClick={() => {
              setFamily(null);
              browseQuery(returnContext.current?.query ?? '');
              setFocusRequest('back');
            }}
          >
            Back to overview
          </Button>
          <p data-family={family}><span className="family-marker" aria-hidden="true" />{familyById(family).label}</p>
        </div>
      ) : null}
      {normalizedQuery ? (
        <p className="emotion-picker__result-count" role="status">
          {results.length ? `${results.length} ${results.length === 1 ? 'emotion matches' : 'emotions match'}.` : 'No emotions match. Try another word or clear your search.'}
        </p>
      ) : null}
      <EmotionWheel
        emotion={emotion}
        idPrefix={id}
        family={family}
        query={normalizedQuery}
        results={results}
        wheelRef={wheelRef}
        familyRefs={familyRefs}
        onExplore={exploreFamily}
        onChoose={onEmotionChange}
        onHover={setHovered}
        onFocusWord={setFocused}
      />
      {/* Read with each word (aria-describedby) without being read again on its own. */}
      <div hidden>
        {EMOTIONS.map((item) => (
          <span key={item.id} id={`${id}-${item.id}-description`}>
            {item.description}
          </span>
        ))}
      </div>
      <p className="emotion-picker__detail" aria-hidden="true">
        {shown ? (
          <>
            <strong>{shown.label}:</strong> {shown.description}
          </>
        ) : (
          'Hover over or focus a word to read what it means.'
        )}
      </p>
      {chosen ? (
        <div className="emotion-picker__chosen">
          <p>
            Chosen: <strong>{chosen.label}</strong>
          </p>
          <Button variant="quiet" size="small" aria-label={`Clear ${chosen.label}`} onClick={() => onEmotionChange('')}>
            Clear
          </Button>
        </div>
      ) : null}
      {anotherOpen ? (
        <TextField
          ref={anotherRef}
          label="Another emotion"
          hint="In your own words, in any language."
          value={anotherEmotion}
          onChange={(event) => onAnotherEmotionChange(event.currentTarget.value)}
        />
      ) : (
        <Button
          variant="quiet"
          size="small"
          className="emotion-picker__another"
          onClick={() => {
            setAnotherOpen(true);
            setFocusAnother(true);
          }}
        >
          Another emotion…
        </Button>
      )}
    </fieldset>
  );
}
