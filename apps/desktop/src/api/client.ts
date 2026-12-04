// The renderer's only door to the journal. One method per native command
// (see src-tauri/src/commands.rs); implementations live in
// tauri.ts (native app) and memory.ts (browser preview and tests).

import { createContext, createElement, useContext, useMemo, type ReactNode } from 'react';
import type { CbtApi, OpenAiApi } from './cbt-types';
import type { CbtPracticeApi } from './practice-types';
import type { GuidedApi } from './guided-types';
import type {
  AiStatus,
  CorrectionRequest,
  CorrectionsResult,
  BackupRecord,
  BackupStatus,
  CommandError,
  Entry,
  ErrorCode,
  PickedBackup,
  Preferences,
  RestoreOutcome,
  RestoreSource,
  StartupStatus,
  TrashItem,
  SearchRequest,
  ReadingReport,
  WeeklyReview,
  Milestone,
} from './types';

export interface JournalApi extends CbtApi, OpenAiApi, CbtPracticeApi, GuidedApi {
  startupStatus(): Promise<StartupStatus>;
  /**
   * Opens the journal again when the launch failed or found a journal this version cannot
   * open; otherwise resolves with the current status unchanged.
   */
  retryStartup(): Promise<StartupStatus>;
  /** Current civil date (YYYY-MM-DD) in the configured journal time zone. */
  today(): Promise<string>;
  getPreferences(): Promise<Preferences>;
  setPreferences(preferences: Preferences): Promise<Preferences>;
  /** Active entries for one journal date, Morning first. */
  entriesOn(date: string): Promise<Entry[]>;
  /** Active entries, newest journal date first. */
  listEntries(): Promise<Entry[]>;
  searchEntries(request: SearchRequest): Promise<Entry[]>;
  readingReport(request: SearchRequest): Promise<ReadingReport>;
  weeklyReview(date: string): Promise<WeeklyReview>;
  /** Refused with conflict unless the week's notes are still at revision; advances it. */
  saveWeeklyNotes(date: string, notes: string, revision: number): Promise<WeeklyReview>;
  /**
   * Replaces the local summary. Saved notes and their revision are unchanged, but a week with no
   * stored review is created with empty notes at revision 1, so a caller holding revision 0 must
   * read the week again before saving.
   */
  generateWeeklySummary(date: string): Promise<WeeklyReview>;
  clearReadingSummaries(): Promise<void>;
  listMilestones(): Promise<Milestone[]>;
  saveMilestone(milestone: Milestone): Promise<Milestone>;
  deleteMilestone(id: string, revision: number): Promise<void>;
  /** Saves the whole aggregate; resolves with the acknowledged revision. */
  saveEntry(entry: Entry): Promise<Entry>;
  trashEntry(id: string, revision: number): Promise<void>;
  listTrash(): Promise<TrashItem[]>;
  restoreEntry(id: string): Promise<Entry>;
  deleteEntryPermanently(id: string): Promise<void>;
  purgeExpiredTrash(): Promise<void>;
  backupStatus(): Promise<BackupStatus>;
  /** Opens the native folder picker; cancelling leaves the status unchanged. */
  chooseBackupFolder(): Promise<BackupStatus>;
  /**
   * Keeps a new passphrase for this session, remembered in Keychain only when asked. A
   * Keychain failure never undoes the change; the status's keychainWarning reports it. Backup
   * settings that cannot be saved never undo it either; settingsNotSaved reports them.
   */
  setBackupPassphrase(passphrase: string, remember: boolean): Promise<BackupStatus>;
  /**
   * Forgets the session passphrase and removes it from Keychain; see keychainWarning and
   * settingsNotSaved.
   */
  forgetBackupPassphrase(): Promise<BackupStatus>;
  backupNow(): Promise<BackupStatus>;
  runDailyBackup(): Promise<BackupStatus>;
  listBackups(): Promise<BackupRecord[]>;
  /** Opens the native file picker; resolves null when cancelled. */
  chooseRestoreFile(): Promise<PickedBackup | null>;
  /**
   * Verifies the chosen backup, then replaces the journal with it. A backup that cannot be
   * reached is backupUnavailable; one that cannot be decrypted or validated is restore. When a
   * safety backup of the current journal is needed but cannot be made because that journal
   * cannot be read, the restore is refused (safetyBackupFailed) unless withoutSafetyBackup is
   * true. Any other safety-backup failure, such as backupFolder, cancels the restore whatever
   * withoutSafetyBackup says. Without an open journal (a failed or unsupported start, or an
   * older journal waiting for its upgrade), that journal is kept aside.
   */
  restoreBackup(
    source: RestoreSource,
    passphrase: string,
    withoutSafetyBackup?: boolean,
  ): Promise<RestoreOutcome>;
  /** A null passphrase uses the one already in this session (needsPassphrase when there is none). */
  migrateJournal(passphrase: string | null, remember: boolean): Promise<StartupStatus>;
  /**
   * Requires the exact confirmation text "ERASE". Also removes the AI key from Keychain, the AI
   * settings and the record of AI requests.
   */
  eraseAppData(confirmation: string): Promise<StartupStatus>;
  /** Whether AI assistance is connected, with the tested models offered. Never the key. */
  aiStatus(): Promise<AiStatus>;
  /**
   * Saves the API key in macOS Keychain, replacing any earlier one, then checks it with the
   * provider without sending journal content. A rejected or unchecked key stays saved; the
   * status says so.
   */
  saveAiKey(key: string): Promise<AiStatus>;
  /** Checks the saved key again (aiNoKey when none is saved). */
  checkAiKey(): Promise<AiStatus>;
  /** Removes the key from Keychain and turns AI assistance off. */
  removeAiKey(): Promise<AiStatus>;
  /** Chooses one of the offered tested models (aiModel otherwise). */
  selectAiModel(model: string): Promise<AiStatus>;
  /**
   * Sends one field for spelling, grammar and punctuation corrections, once the person consented
   * to exactly this request. Nothing is applied: the corrections come back for review. Rejected
   * with aiNotReady unless the key and the model the preview named are ready.
   */
  requestCorrections(request: CorrectionRequest): Promise<CorrectionsResult>;
  /** Records how many corrections the person accepted when the review closes. */
  finishCorrections(requestId: string, accepted: number): Promise<void>;
  /** Cancels the AI request in progress; its result is never applied. */
  cancelAiRequest(): Promise<void>;
  /** Subscribes to native quit requests; returns a synchronous unsubscribe. */
  onFlushRequest(callback: () => void | Promise<void>): () => void;
  /** Tells native code that pending saves were flushed and the app may quit. */
  confirmExit(): Promise<void>;
  /** Keeps the app open after a failed flush, allowing a later quit to retry. */
  cancelExit(): Promise<void>;
}

/** True inside the Tauri webview, false in a plain browser or jsdom. */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

const ERROR_CODES: ReadonlySet<string> = new Set<ErrorCode>([
  'cbt',
  'storage',
  'conflict',
  'occupied',
  'notFound',
  'date',
  'document',
  'migrationRequired',
  'unsupported',
  'score',
  'completion',
  'reflection',
  'emotion',
  'backup',
  'backupValidation',
  'restore',
  'passphrase',
  'damaged',
  'backupRegistry',
  'backupFolder',
  'backupUnavailable',
  'safetyBackupFailed',
  'notReady',
  'needsFolder',
  'needsPassphrase',
  'keychain',
  'confirmation',
  'aiKeyFormat',
  'aiKeychain',
  'aiModel',
  'aiNoKey',
  'aiNotReady',
  'aiUnavailable',
  'aiKeyRejected',
  'aiRequestFailed',
  'aiRepeated',
  'aiRefused',
  'aiInvalidOutput',
  'aiCancelled',
  'aiTimedOut',
  'aiModelUnavailable',
  'aiTooLong',
  'unknown',
]);

export const UNKNOWN_ERROR_MESSAGE = 'Something went wrong. Please try again.';

export function isCommandError(value: unknown): value is CommandError {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === 'string' &&
    ERROR_CODES.has(candidate.code) &&
    typeof candidate.message === 'string' &&
    candidate.message.trim() !== ''
  );
}

/**
 * Normalises anything a command can reject with. Native command errors keep their
 * code and English message; anything else (an invoke failure, a programming error)
 * becomes a generic English message so internal details never reach the interface.
 */
export function toCommandError(error: unknown): CommandError {
  if (isCommandError(error)) return { code: error.code, message: error.message };
  return { code: 'unknown', message: UNKNOWN_ERROR_MESSAGE };
}

const ApiContext = createContext<JournalApi | null>(null);

export function ApiProvider({ api, children }: { api: JournalApi; children?: ReactNode }) {
  const observable = useMemo(() => {
    const mutations = new Set([
      'saveEntry',
      'trashEntry',
      'restoreEntry',
      'deleteEntryPermanently',
      'restoreBackup',
      'eraseAppData',
      'saveMilestone',
      'deleteMilestone',
      'clearReadingSummaries',
      'saveCbtSession', 'trashCbtSession', 'restoreCbtSession', 'deleteCbtSessionPermanently',
      'saveCbtActionPlan', 'trashCbtActionPlan', 'restoreCbtActionPlan', 'deleteCbtActionPlanPermanently',
      'dismissCbtReviewReminder',
      'saveGuidedExercise', 'trashGuidedExercise', 'restoreGuidedExercise', 'deleteGuidedExercise', 'createActionFromGuided',
      'saveCbtPractice', 'clearCbtPracticeAnalysis', 'createCbtPracticeAttempt', 'trashCbtPractice', 'restoreCbtPractice', 'deleteCbtPracticePermanently', 'acceptCbtJournalAnalysis',
    ]);
    return new Proxy(api, {
      get(target, property) {
        const original = Reflect.get(target, property);
        if (typeof original !== 'function' || !mutations.has(String(property))) return original;
        return async (...args: unknown[]) => {
          const result = await original.apply(target, args);
          window.dispatchEvent(new Event('journal-changed'));
          return result;
        };
      },
    });
  }, [api]);
  return createElement(ApiContext.Provider, { value: observable }, children);
}

export function useApi(): JournalApi {
  const api = useContext(ApiContext);
  if (!api) throw new Error('useApi must be used inside <ApiProvider>.');
  return api;
}
