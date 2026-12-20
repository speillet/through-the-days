import { useEffect, useRef, useState } from 'react';
import { toCommandError, usePracticePort } from '../../api/client';
import type { CbtExercise, CbtPractice, CbtPracticeAttempt } from '../../api/practice-types';
import { Button } from '../../components/Button';
import { Notice } from '../../components/Notice';
import { TextArea, TextField } from '../../components/TextField';
import { guidedTemplate, guidedApproach } from '../../domain/guided';
import { EXERCISES } from '../../domain/practice';
import { outcomeLabel } from '../../domain/cbt';
import { useToday } from '../../state/clock';
import { useLeaveGuard, useNavigation } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';
import { useCbtDraft } from './drafts';
import { RecordHistory, SaveStatus, recordedTime } from './RecordTools';
import { HypothesisEvidence } from './HypothesisEvidence';
import { ConfirmDialog } from '../../components/ConfirmDialog';

export function PracticeView({
  initial,
  onClose,
  onOpen,
}: {
  initial: CbtPractice;
  onClose(): void;
  onOpen(attempt: CbtPracticeAttempt): void;
}) {
  const api = usePracticePort(),
    { today } = useToday(),
    { preferences } = usePreferences(),
    { navigate } = useNavigation();
  const { value, draft, saving } = useCbtDraft('practice', initial, (path) =>
    api.saveCbtPractice(path),
  );
  const [fresh, setFresh] = useState<CbtPractice | null>(null),
    [attempts, setAttempts] = useState<CbtPracticeAttempt[]>([]),
    [loading, setLoading] = useState(true),
    [error, setError] = useState<string | null>(null),
    [busy, setBusy] = useState(false);
  const [date, setDate] = useState(today),
    [exercise, setExercise] = useState<CbtExercise>(initial.exercise);
  const serial = useRef(0),
    operation = useRef(crypto.randomUUID());
  const [clearAnalysis, setClearAnalysis] = useState(false);
  useLeaveGuard(draft.flush);
  useEffect(() => {
    const refresh = async () => {
      const token = ++serial.current;
      setFresh(null);
      setLoading(true);
      try {
        const [path, records] = await Promise.all([
          api.cbtPractice(initial.id),
          api.cbtPracticeAttempts(initial.id),
        ]);
        if (token === serial.current) {
          setFresh(path);
          setAttempts(records);
          setError(null);
        }
      } catch (caught) {
        if (token === serial.current) setError(toCommandError(caught).message);
      } finally {
        if (token === serial.current) setLoading(false);
      }
    };
    void refresh();
    window.addEventListener('journal-changed', refresh);
    window.addEventListener('focus', refresh);
    return () => {
      serial.current++;
      window.removeEventListener('journal-changed', refresh);
      window.removeEventListener('focus', refresh);
    };
  }, [api, initial.id]);
  async function leave() {
    if (await draft.flush()) onClose();
  }
  async function start() {
    if (busy || !(await draft.flush())) return;
    setBusy(true);
    setError(null);
    try {
      const current = draft.current().value;
      const attempt = await api.createCbtPracticeAttempt(
        current.id,
        current.revision,
        date,
        exercise,
        operation.current,
      );
      operation.current = crypto.randomUUID();
      onOpen(attempt);
    } catch (caught) {
      setError(toCommandError(caught).message);
    } finally {
      setBusy(false);
    }
  }
  const targetVisible = value.targetOrigin === 'person' || fresh?.analysis != null;
  return (
    <section aria-label="Practice path" className="cbt-practice">
      <div className="settings-actions">
        <h2>Practice path</h2>
        <Button variant="quiet" onClick={() => void leave()}>
          Back to practice paths
        </Button>
      </div>
      <p>
        One target, with room for different attempts. You choose when to continue, pause or finish.
      </p>
      <SaveStatus draft={draft} read={() => api.cbtPractice(initial.id)} onDiscard={onClose} />
      <TextArea
        label="My reflection target"
        value={targetVisible ? value.target : ''}
        placeholder="Write your own target, or revisit your selected evidence."
        onChange={(event) =>
          draft.update((path) => ({
            ...path,
            target: event.target.value,
            targetOrigin: 'person',
          }))
        }
      />
      {!targetVisible ? (
        <p role="status">
          The earlier AI starting point is unavailable while its sources are being checked or have
          changed. Your own notes and attempts remain available.
        </p>
      ) : value.targetOrigin === 'aiAccepted' ? (
        <p className="reading-meta">
          AI-suggested starting point, accepted by you. You can edit it.
        </p>
      ) : null}
      <label className="field">
        <span className="field-label">Path status</span>
        <select
          value={value.status}
          onChange={(event) =>
            draft.update((path) => ({
              ...path,
              status: event.target.value as CbtPractice['status'],
            }))
          }
        >
          <option value="active">Active</option>
          <option value="paused">Paused</option>
          <option value="finished">Finished</option>
        </select>
      </label>
      <TextArea
        label="My review notes"
        value={value.notes}
        onChange={(event) => draft.update((path) => ({ ...path, notes: event.target.value }))}
      />
      <TextField
        label="Optional next review"
        type="datetime-local"
        value={value.reviewLocalTime}
        onChange={(event) =>
          draft.update((path) => ({
            ...path,
            reviewLocalTime: event.target.value,
            reviewTimeZone: path.reviewLocalTime ? path.reviewTimeZone : preferences.timeZone,
          }))
        }
      />
      <TextField
        label="Review time zone"
        value={value.reviewLocalTime ? value.reviewTimeZone : preferences.timeZone}
        onChange={(event) =>
          draft.update((path) => ({
            ...path,
            reviewTimeZone: event.target.value,
          }))
        }
      />
      <p className="reading-meta">
        This review date is optional. It creates no notification; a linked action plan can have its
        own single opt-in reminder.
      </p>
      {error ? <Notice tone="error">{error}</Notice> : null}
      {fresh?.analysis ? (
        <details>
          <summary>Selected AI hypothesis and sources</summary>
          <p className="reading-meta">
            AI interpretation · {fresh.analysis.model} · {fresh.analysis.promptVersion} ·{' '}
            {fresh.analysis.schemaVersion}
          </p>
          <HypothesisEvidence
            hypothesis={fresh.analysis.hypothesis}
            sources={fresh.analysis.sources.map((source) => ({
              ...source.selection,
              date: source.date,
              slot: source.slot,
            }))}
            onSource={(index) => {
              const source = fresh.analysis!.sources[index];
              navigate('today', { date: source.date, slot: source.slot });
            }}
          />
        </details>
      ) : null}
      <details>
        <summary>Saved AI material</summary>
        <p>
          You can clear any retained hypothesis, quotes and unedited AI starting point from this
          path and its correction history. Your own target, notes, journal and saved exercises stay
          available. Earlier backup files remain independent snapshots.
        </p>
        <Button disabled={busy || saving} onClick={() => setClearAnalysis(true)}>
          Clear saved AI material
        </Button>
      </details>
      <ConfirmDialog
        open={clearAnalysis}
        title="Clear saved AI material?"
        confirmLabel="Clear AI material"
        tone="danger"
        onCancel={() => setClearAnalysis(false)}
        onConfirm={async () => {
          if (!(await draft.flush()))
            throw { code: 'cbt', message: 'Save your current edits before clearing AI material.' };
          const current = draft.current().value;
          const cleared = await api.clearCbtPracticeAnalysis(current.id, current.revision);
          draft.load(cleared);
          setFresh(cleared);
          setClearAnalysis(false);
        }}
      >
        This permanently clears generated material in this path, including hidden source material
        and earlier revisions. Your authored notes and saved attempts are kept.
      </ConfirmDialog>
      <h3>Saved attempts</h3>
      {loading ? (
        <p role="status">Checking saved attempts…</p>
      ) : !attempts.length ? (
        <p>No active attempts. Trashed exercises remain in Exercise trash.</p>
      ) : (
        <ul className="cbt-records">
          {attempts.map((attempt) => {
            const record = attempt.session ?? attempt.plan ?? attempt.guided!;
            return (
              <li key={record.id}>
                <div>
                  <h4>
                    {attempt.session ? 'Thought record' : attempt.guided ? guidedTemplate(attempt.guided.templateId)?.title ?? 'Unsupported reflection' : attempt.plan!.step || 'Small action plan'}
                  </h4>
                  <p className="reading-meta">
                    {attempt.guided ? `${guidedApproach(attempt.guided.templateId)} reflection · ` : ''}{record.date} ·{' '}
                    {(attempt.session || attempt.guided)
                      ? (attempt.session ?? attempt.guided)!.status === 'completed'
                        ? 'Completed'
                        : (attempt.session ?? attempt.guided)!.status === 'paused'
                          ? 'Paused'
                          : 'In progress'
                      : outcomeLabel(attempt.plan!.outcome)}
                  </p>
                  {attempt.plan?.observation ? (
                    <p className="cbt-preserve">{attempt.plan.observation}</p>
                  ) : null}
                  {attempt.plan?.lesson ? (
                    <p className="cbt-preserve">{attempt.plan.lesson}</p>
                  ) : null}
                  {attempt.plan?.outcomeAt ? (
                    <p className="reading-meta">
                      Outcome recorded{' '}
                      {recordedTime(attempt.plan.outcomeAt, preferences.timeZone)}
                    </p>
                  ) : null}
                </div>
                <Button
                  onClick={() => {
                    void draft.flush().then((saved) => {
                      if (saved) onOpen(attempt);
                    });
                  }}
                >
                  Open saved attempt
                </Button>
              </li>
            );
          })}
        </ul>
      )}
      <fieldset className="cbt-attempt">
        <legend>Another optional attempt</legend>
        <TextField
          label="Attempt date"
          type="date"
          min="0001-01-01"
          max="9999-12-31"
          value={date}
          onChange={(event) => {
            setDate(event.target.value);
            operation.current = crypto.randomUUID();
          }}
        />
        <label className="field">
          <span className="field-label">Exercise for this attempt</span>
          <select
            value={exercise}
            onChange={(event) => {
              setExercise(event.target.value as CbtExercise);
              operation.current = crypto.randomUUID();
            }}
          >
            {Object.entries(EXERCISES).map(([id, label]) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <Button
          variant="primary"
          busy={busy}
          disabled={saving || value.status !== 'active'}
          onClick={() => void start()}
        >
          Start another attempt
        </Button>
        {value.status !== 'active' ? (
          <p>Choose Active to continue this path when you want to.</p>
        ) : null}
      </fieldset>
      <RecordHistory
        read={() => api.cbtPracticeHistory(initial.id)}
        render={(path) => (
          <>
            {path.targetOrigin === 'person' ? <p className="cbt-preserve">{path.target}</p> : null}
            <p className="cbt-preserve">{path.notes}</p>
            <p>{path.status}</p>
          </>
        )}
      />
    </section>
  );
}
