import type { CbtPractice } from '../../api/practice-types';
import type { GuidedExercise } from '../../api/guided-types';
import { useState, type ReactNode } from 'react';
import { toCommandError } from '../../api/client';
import type { CbtActionPlan, CbtSession } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { ConfirmDialog } from '../../components/ConfirmDialog';
import { Notice } from '../../components/Notice';
import { usePreferences } from '../../state/preferences';
import type { CbtDraft } from './drafts';

export function recordedTime(seconds: number, timeZone: string): string {
  try { return new Intl.DateTimeFormat('en-GB', { dateStyle: 'medium', timeStyle: 'short', timeZone }).format(new Date(seconds * 1000)); }
  catch { return 'Recorded time unavailable'; }
}

export function SaveStatus<T extends CbtSession | CbtActionPlan | CbtPractice | GuidedExercise>({ draft, read, onDiscard }: {
  draft: CbtDraft<T>; read(): Promise<T>; onDiscard(): void;
}) {
  const { pending, saving, error } = draft.current();
  const [readError, setReadError] = useState<string | null>(null);
  const [discard, setDiscard] = useState(false);
  async function resolve(keep: boolean) {
    try { draft.load(await read(), keep); setReadError(null); }
    catch (caught) { setReadError(toCommandError(caught).message); }
  }
  const stale = error?.code === 'conflict' || error?.code === 'notFound';
  return <>
    <div className="cbt-save-status">
      <p role="status" aria-label="Exercise save status">{error ? 'Not saved' : saving ? 'Saving…' : pending ? 'Changes waiting to be saved' : 'Saved'}</p>
      {!stale ? <Button size="small" onClick={() => void draft.flush()} busy={saving}>{error ? 'Retry saving' : 'Save now'}</Button> : null}
    </div>
    {error ? <Notice tone="error">
      <p>Your local answers are still here. {error.message}</p>
      {stale ? <div className="settings-actions">
        <Button onClick={() => void resolve(true)}>Keep my text</Button>
        <Button onClick={() => void resolve(false)}>Load saved text</Button>
        <Button variant="quiet" onClick={() => setDiscard(true)}>Discard local changes</Button>
      </div> : null}
    </Notice> : null}
    {readError ? <Notice tone="error">{readError}</Notice> : null}
    <ConfirmDialog open={discard} title="Discard these local changes?" confirmLabel="Discard local changes" tone="danger"
      onCancel={() => setDiscard(false)} onConfirm={() => { draft.discard(); onDiscard(); }}>
      Copy anything you want to keep first. The saved record will not be changed.
    </ConfirmDialog>
  </>;
}

export function RecordHistory<T extends { revision: number; updatedAt: number }>({ read, render }: {
  read(): Promise<T[]>; render(record: T): ReactNode;
}) {
  const { preferences } = usePreferences();
  const [records, setRecords] = useState<T[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  async function load() {
    try { setRecords(await read()); setError(null); }
    catch (caught) { setError(toCommandError(caught).message); }
  }
  return <details className="cbt-history" onToggle={(event) => { if (event.currentTarget.open) void load(); }}>
    <summary>Correction history</summary>
    <p className="reading-meta">Earlier acknowledged answers keep their original recording times until permanent deletion.</p>
    {error ? <Notice tone="error" actions={<Button onClick={() => void load()}>Try again</Button>}>{error}</Notice> : null}
    {records ? <ol>{records.map((record) => <li key={record.revision}>
      <h3>Revision {record.revision}</h3><p className="reading-meta">{recordedTime(record.updatedAt, preferences.timeZone)}</p>
      {render(record)}
    </li>)}</ol> : <p role="status">Open history to read earlier answers.</p>}
  </details>;
}
