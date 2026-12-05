import { useEffect, useRef, useState } from 'react';
import { toCommandError, usePracticePort } from '../../api/client';
import type {
  CbtExercise,
  CbtPractice,
  CbtPracticeCreated,
  CbtPracticeTrash,
} from '../../api/practice-types';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { Notice } from '../../components/Notice';
import { TextArea, TextField } from '../../components/TextField';
import { EXERCISES } from '../../domain/practice';
import { recordedTime } from './RecordTools';
import { usePreferences } from '../../state/preferences';
import { useCreationGuard } from './creationGuard';
export function PracticeCollection({
  date,
  onOpen,
  onCreated,
}: {
  date: string;
  onOpen(path: CbtPractice): void;
  onCreated(created: CbtPracticeCreated): void;
}) {
  const api = usePracticePort(),
    { preferences } = usePreferences();
  const [paths, setPaths] = useState<CbtPractice[]>([]),
    [trash, setTrash] = useState<CbtPracticeTrash[]>([]),
    [loading, setLoading] = useState(true),
    [error, setError] = useState<string | null>(null),
    [busy, setBusy] = useState(false),
    [creating, setCreating] = useState(false);
  const [target, setTarget] = useState(''),
    [exercise, setExercise] = useState<CbtExercise>('thoughtRecord'),
    [chosenDate, setDate] = useState(date),
    [deletion, setDeletion] = useState<CbtPractice | null>(null);
  const creation = useCreationGuard(creating && target.length > 0, () =>
    setError(
      'Create this practice path or cancel the new path before leaving. Your target is still here.',
    ),
  );
  const serial = useRef(0),
    operation = useRef(crypto.randomUUID());
  useEffect(() => {
    const load = async () => {
      const token = ++serial.current;
      setPaths([]);
      setTrash([]);
      setLoading(true);
      try {
        const [current, deleted] = await Promise.all([api.cbtPractices(), api.cbtPracticeTrash()]);
        if (token === serial.current) {
          setPaths(current);
          setTrash(deleted);
          setError(null);
        }
      } catch (caught) {
        if (token === serial.current) setError(toCommandError(caught).message);
      } finally {
        if (token === serial.current) setLoading(false);
      }
    };
    void load();
    window.addEventListener('journal-changed', load);
    window.addEventListener('focus', load);
    return () => {
      serial.current++;
      window.removeEventListener('journal-changed', load);
      window.removeEventListener('focus', load);
    };
  }, [api]);
  async function act(work: () => Promise<unknown>) {
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (caught) {
      setError(toCommandError(caught).message);
    } finally {
      setBusy(false);
    }
  }
  return (
    <section aria-label="Practice paths">
      <h2>Practice paths</h2>
      <p>
        Return to one reflection target over time. Each attempt keeps its own date and observation.
      </p>
      <Button
        onClick={() => {
          if (creating) {
            creation.release();
            setTarget('');
          }
          setCreating(!creating);
        }}
      >
        {creating ? 'Cancel new path' : 'New practice path'}
      </Button>
      {creating ? (
        <div className="cbt-retain">
          <h3>Choose your own starting point</h3>
          <TextArea
            label="New reflection target"
            value={target}
            onChange={(event) => {
              setTarget(event.target.value);
              operation.current = crypto.randomUUID();
            }}
          />
          <TextField
            label="First attempt date"
            type="date"
            min="0001-01-01"
            max="9999-12-31"
            value={chosenDate}
            onChange={(event) => {
              setDate(event.target.value);
              operation.current = crypto.randomUUID();
            }}
          />
          <label className="field">
            <span className="field__label">First exercise</span>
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
            disabled={!target.trim()}
            onClick={() =>
              void act(async () => {
                const created = await api.createCbtPractice({
                  operationId: operation.current,
                  target,
                  date: chosenDate,
                  exercise,
                });
                creation.release();
                setTarget('');
                onCreated(created);
              })
            }
          >
            Create practice path
          </Button>
        </div>
      ) : null}
      {error ? <Notice tone="error">{error}</Notice> : null}
      {loading ? (
        <p role="status">Opening practice paths…</p>
      ) : !paths.length ? (
        <p>
          No saved practice paths yet. You can start from selected journal text or choose your own
          target.
        </p>
      ) : (
        <ul className="cbt-records">
          {paths.map((path) => (
            <li key={path.id}>
              <div>
                <h3>{path.target || 'Earlier AI target unavailable'}</h3>
                <p className="reading-meta">
                  {path.status === 'active'
                    ? 'Active'
                    : path.status === 'paused'
                      ? 'Paused'
                      : 'Finished'}
                  {path.reviewAt
                    ? ` · optional review ${recordedTime(path.reviewAt, path.reviewTimeZone)}`
                    : ''}
                </p>
              </div>
              <div className="settings-actions">
                <Button onClick={() => onOpen(path)}>Open practice path</Button>
                <Button
                  variant="quiet"
                  disabled={busy}
                  onClick={() => void act(() => api.trashCbtPractice(path.id, path.revision))}
                >
                  Move path to Trash
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
      <details>
        <summary>Practice path trash</summary>
        <p>
          Paths are restorable for 30 days. Their linked exercises and journal entries keep their
          own lifecycle.
        </p>
        {!trash.length ? (
          <p>No practice paths in Trash.</p>
        ) : (
          <ul className="cbt-records">
            {trash.map((item) => (
              <li key={item.practice.id}>
                <div>
                  <h3>{item.practice.target || 'Practice path'}</h3>
                  <p className="reading-meta">
                    Restorable until {recordedTime(item.expiresAt, preferences.timeZone)}
                  </p>
                </div>
                <div className="settings-actions">
                  <Button
                    disabled={busy}
                    onClick={() => void act(() => api.restoreCbtPractice(item.practice.id))}
                  >
                    Restore practice path
                  </Button>
                  <Button variant="quiet" onClick={() => setDeletion(item.practice)}>
                    Delete path permanently
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </details>
      <ConfirmDialog
        open={deletion !== null}
        title="Delete this practice path permanently?"
        confirmLabel="Delete path permanently"
        tone="danger"
        onCancel={() => setDeletion(null)}
        onConfirm={async () => {
          if (deletion) await api.deleteCbtPracticePermanently(deletion.id);
          setDeletion(null);
        }}
      >
        Its target, notes, retained AI content and path history leave the live journal. Linked
        exercises and source entries stay available. Independent encrypted backups may contain an
        earlier copy.
      </ConfirmDialog>
    </section>
  );
}
