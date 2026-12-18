import { useEffect, useRef, useState } from 'react';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import { WritingCorrections } from '../corrections/WritingCorrections';
import type { WeeklyNotesStore } from './notes';
import { NotesCorrectionTarget } from './noteCorrections';

export function WeeklyNotesEditor({
  week,
  notes,
  onWriting,
}: {
  week: string;
  notes: WeeklyNotesStore;
  onWriting(writing: boolean): void;
}) {
  const draft = notes.get(week);
  const field = useRef<HTMLTextAreaElement>(null);
  const [target] = useState(
    () =>
      new NotesCorrectionTarget(
        () => notes.get(week).value,
        (text) => notes.change(week, text),
        () => notes.get(week).conflict === null,
      ),
  );
  const editor = useRef(target);
  useEffect(() => () => onWriting(false), [onWriting]);
  useEffect(() => {
    const node = field.current;
    if (!node) return;
    const history = (event: InputEvent) => {
      if (!['historyUndo', 'historyRedo'].includes(event.inputType) || !event.cancelable) return;
      event.preventDefault();
      if (event.inputType === 'historyUndo') target.undo();
      else target.redo();
    };
    node.addEventListener('beforeinput', history);
    return () => node.removeEventListener('beforeinput', history);
  }, [target]);

  return (
    <>
      <label className="reading-field">
        Your notes
        <textarea
          ref={field}
          tabIndex={TAB_STOP}
          rows={7}
          value={draft.value}
          onFocus={() => onWriting(true)}
          onBlur={() => onWriting(false)}
          onChange={(event) => {
            const type = (event.nativeEvent as InputEvent).inputType;
            if (type === 'historyUndo') target.undo();
            else if (type === 'historyRedo') target.redo();
            else target.change(event.target.value);
          }}
          onKeyDown={(event) => {
            if (
              !(event.metaKey || event.ctrlKey) ||
              event.altKey ||
              event.nativeEvent.isComposing ||
              event.key.toLowerCase() !== 'z'
            )
              return;
            event.preventDefault();
            if (event.shiftKey) target.redo();
            else target.undo();
          }}
          placeholder="What would you like to remember about this week?"
        />
      </label>
      <div className="reading-actions" role="group" aria-label="Note editing">
        <Button size="small" variant="quiet" disabled={!target.canUndo} onClick={target.undo}>
          Undo notes edit
        </Button>
        <Button size="small" variant="quiet" disabled={!target.canRedo} onClick={target.redo}>
          Redo notes edit
        </Button>
      </div>
      <WritingCorrections
        key={draft.conflict ? 'conflict' : 'editable'}
        editor={editor}
        document={draft.value}
        readOnly={draft.conflict !== null}
        surface="weeklyNotes"
      />
    </>
  );
}
