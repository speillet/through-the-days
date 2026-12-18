import { useEffect } from 'react';
import { TAB_STOP } from '../../components/keyboard';
import { WritingCorrections } from '../corrections/WritingCorrections';
import type { WeeklyNotesStore } from './notes';
import { PlainTextCorrectionTarget } from '../corrections/PlainTextTarget';
import { TextEditHistory, usePlainTextTarget } from '../corrections/usePlainTextTarget';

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
  const { target, editor, field, onChange, onKeyDown } = usePlainTextTarget(
    () =>
      new PlainTextCorrectionTarget(
        () => notes.get(week).value,
        (text) => notes.change(week, text),
        () => notes.get(week).conflict === null,
      ),
  );
  useEffect(() => () => onWriting(false), [onWriting]);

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
          onChange={onChange}
          onKeyDown={onKeyDown}
          placeholder="What would you like to remember about this week?"
        />
      </label>
      <TextEditHistory target={target} subject="notes" />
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
