import type { CbtSession } from '../../api/cbt-types';
import { TextArea } from '../../components/TextField';
import { TAB_STOP } from '../../components/keyboard';
import { PlainTextCorrectionTarget } from '../corrections/PlainTextTarget';
import { TextEditHistory, usePlainTextTarget } from '../corrections/usePlainTextTarget';
import { WritingCorrections } from '../corrections/WritingCorrections';
import type { CbtDraft } from './drafts';

export function ThoughtAnswerEditor({
  draft,
  step,
  workEpoch,
}: {
  draft: CbtDraft<CbtSession>;
  step: number;
  workEpoch: number;
}) {
  const snapshot = draft.current();
  const { target, editor, field, onChange, onKeyDown } = usePlainTextTarget(
    () =>
      new PlainTextCorrectionTarget(
        () => draft.current().value.answers[step].text,
        (text) =>
          draft.update((record) =>
            record.step === step
              ? {
                  ...record,
                  answers: record.answers.map((answer, index) =>
                    index === step ? { ...answer, text } : answer,
                  ),
                }
              : record,
          ),
        () => {
          const current = draft.current();
          return current.value.step === step && !['conflict', 'notFound'].includes(current.error?.code ?? '');
        },
      ),
  );
  const stale = ['conflict', 'notFound'].includes(snapshot.error?.code ?? '');
  return (
    <>
      <TextArea
        ref={field}
        label="Your answer"
        rows={7}
        value={snapshot.value.answers[step].text}
        tabIndex={TAB_STOP}
        onChange={onChange}
        onKeyDown={onKeyDown}
      />
      <TextEditHistory target={target} subject="answer" />
      <WritingCorrections
        key={`${workEpoch}:${stale ? 'stale' : 'ready'}`}
        editor={editor}
        document={snapshot.value.answers[step].text}
        readOnly={stale}
        surface="cbtAnswer"
        showSupport={false}
      />
    </>
  );
}
