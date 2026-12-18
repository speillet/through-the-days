import type { CbtPractice } from '../../api/practice-types';
import type { GuidedExercise } from '../../api/guided-types';
// Acknowledged autosave for the two authored CBT aggregates. Pending input outlives a view.
import { useEffect, useState, useSyncExternalStore } from 'react';
import { toCommandError, usePracticePort, type PracticePort } from '../../api/client';
import type { CbtActionPlan, CbtSession } from '../../api/cbt-types';
import type { CommandError } from '../../api/types';
import { wellFormed } from '../../state/autosave';
import { registerFlusher } from '../../state/flush';

type Record = CbtSession | CbtActionPlan | CbtPractice | GuidedExercise;
type Kind = 'session' | 'plan' | 'practice' | 'guided';
interface Snapshot<T> {
  value: T; pending: boolean; saving: boolean; error: CommandError | null;
  /** Explicit conflict replacement, independent of ordinary acknowledged save revisions. */
  replacement: number;
}
interface LiveDraft {
  readonly api: PracticePort; readonly kind: Kind;
  current(): Snapshot<Record>; flush(): Promise<boolean>; discard(): void;
}
const live = new Set<LiveDraft>();

export class CbtDraft<T extends Record> {
  private value: T;
  private edits = 0;
  private acknowledged = 0;
  private replacement = 0;
  private inFlight: Promise<boolean> | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private error: CommandError | null = null;
  private saving = false;
  private discarded = false;
  private listeners = new Set<() => void>();
  private unregister: (() => void) | null = null;
  private snapshot: Snapshot<T>;
  constructor(readonly api: PracticePort, readonly kind: Kind, initial: T, private save: (value: T) => Promise<T>) {
    this.value = initial;
    this.snapshot = this.makeSnapshot();
  }
  subscribe = (listener: () => void) => { this.listeners.add(listener); return () => { this.listeners.delete(listener); }; };
  current = () => this.snapshot;
  private makeSnapshot(): Snapshot<T> { return { value: this.value, pending: this.edits !== this.acknowledged || this.saving, saving: this.saving, error: this.error, replacement: this.replacement }; }
  private emit() { this.snapshot = this.makeSnapshot(); for (const listener of this.listeners) listener(); }
  private clearTimer() { if (this.timer) clearTimeout(this.timer); this.timer = null; }
  private track() {
    live.add(this);
    this.unregister ??= registerFlusher({ flush: this.flush, hasPending: () => this.current().pending,
      pendingInput: () => this.current().pending ? { kind: 'cbt', recordKind: this.kind, id: this.value.id } : null });
  }
  attach = () => {
    this.track();
    return () => { void this.flush(); };
  };
  update = (change: (value: T) => T) => {
    if (this.discarded) return;
    const next = change(this.value);
    if (next === this.value) return;
    this.value = wellFormed(next); this.edits++; this.track(); this.emit(); this.clearTimer();
    if (this.error?.code !== 'conflict' && this.error?.code !== 'notFound') this.timer = setTimeout(() => void this.flush(), 700);
  };
  flush = (): Promise<boolean> => {
    this.clearTimer();
    if (this.discarded) return Promise.resolve(true);
    return this.inFlight ??= this.drain();
  };
  private async drain(): Promise<boolean> {
    await Promise.resolve();
    try {
      while (!this.discarded && this.edits !== this.acknowledged) {
        if (this.error?.code === 'conflict' || this.error?.code === 'notFound') return false;
        const sent = this.value;
        const edits = this.edits;
        this.saving = true; this.emit();
        try {
          const saved = await this.save(sent);
          if (this.discarded) return true;
          this.acknowledged = edits;
          this.value = edits === this.edits ? saved : { ...this.value, revision: saved.revision,
            createdAt: saved.createdAt, updatedAt: saved.updatedAt,
            ...('completedAt' in saved ? { completedAt: saved.completedAt } : 'outcomeAt' in saved ? {
              outcomeAt: saved.outcomeAt, reminderConsumedAt: saved.reminderConsumedAt, reviewAt: saved.reviewAt, plannedAt: saved.plannedAt } : {
              finishedAt: saved.finishedAt, reviewAt: saved.reviewAt, analysis: saved.analysis, targetOrigin: saved.targetOrigin }) };
          this.error = null;
        } catch (error) {
          this.error = toCommandError(error);
          return false;
        } finally { this.saving = false; this.emit(); }
      }
      return true;
    } finally {
      this.inFlight = null;
      if (!this.current().pending) { this.unregister?.(); this.unregister = null; live.delete(this); }
    }
  }
  /** An explicit conflict choice, never an automatic overwrite. */
  load = (saved: T, keepLocal = false) => {
    this.replacement++;
    this.value = keepLocal ? { ...this.value, revision: saved.revision } : saved;
    this.error = null; this.edits++; if (!keepLocal) this.acknowledged = this.edits;
    this.emit();
    if (keepLocal) void this.flush();
  };
  discard = () => {
    this.discarded = true; this.clearTimer(); this.unregister?.(); this.unregister = null;
    live.delete(this);
  };
}

export function discardCbtDrafts() { for (const draft of [...live]) draft.discard(); }

export function useCbtDraft<T extends Record>(kind: Kind, initial: T, save: (value: T) => Promise<T>) {
  const api = usePracticePort();
  const [draft] = useState(() => [...live].find((item) => item.api === api && item.kind === kind && item.current().value.id === initial.id) as CbtDraft<T> | undefined ?? new CbtDraft(api, kind, initial, save));
  useEffect(() => draft.attach(), [draft]);
  const snapshot = useSyncExternalStore(draft.subscribe, draft.current, draft.current);
  return { ...snapshot, draft };
}
