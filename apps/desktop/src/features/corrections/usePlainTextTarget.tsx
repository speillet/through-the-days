import { useEffect, useRef, useState, type ChangeEvent, type KeyboardEvent } from 'react';
import { Button } from '../../components/Button';
import { PlainTextCorrectionTarget } from './PlainTextTarget';

/** Shared keyboard/history behavior; each caller binds its own authored field authority. */
export function usePlainTextTarget(create: () => PlainTextCorrectionTarget) {
  const [target] = useState(create);
  const editor = useRef(target);
  const field = useRef<HTMLTextAreaElement>(null);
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
  function onChange(event: ChangeEvent<HTMLTextAreaElement>) {
    const type = (event.nativeEvent as InputEvent).inputType;
    if (type === 'historyUndo') target.undo();
    else if (type === 'historyRedo') target.redo();
    else target.change(event.target.value);
  }
  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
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
  }
  return { target, editor, field, onChange, onKeyDown };
}

export function TextEditHistory({
  target,
  subject,
}: {
  target: PlainTextCorrectionTarget;
  subject: 'notes' | 'answer';
}) {
  return (
    <div
      className="reading-actions"
      role="group"
      aria-label={subject === 'notes' ? 'Note editing' : 'Answer editing'}
    >
      <Button size="small" variant="quiet" disabled={!target.canUndo} onClick={target.undo}>
        Undo {subject} edit
      </Button>
      <Button size="small" variant="quiet" disabled={!target.canRedo} onClick={target.redo}>
        Redo {subject} edit
      </Button>
    </div>
  );
}
