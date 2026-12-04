import type { CbtPractice, CbtPracticeAttempt, CbtPracticeCreated, CbtPracticeTrash, CbtJournalSource, CbtSourceManifest, CbtAnalysisStatus, CbtAnalysisPreview, CbtAnalysisResult } from './practice-types';
import type { CbtResult, CbtEvidence } from "./cbt-types";
import type { CbtSession, CbtTrashItem, CbtActionPlan, CbtPlanTrashItem } from './cbt-types';
import type { GuidedExercise, GuidedTrash } from './guided-types';
// Native implementation of JournalApi. Argument objects use the camelCase names
// Tauri maps onto the Rust command parameters; the renderer never sends paths.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { JournalApi } from './contracts';
import { isCommandError, toCommandError } from './errors';
import type {
  AiStatus,
  CorrectionsResult,
  BackupRecord,
  BackupStatus,
  CommandError,
  Entry,
  PickedBackup,
  Preferences,
  RestoreOutcome,
  RestoreSource,
  StartupStatus,
  TrashItem,
  ReadingReport,
  WeeklyReview,
  Milestone,
} from './types';

export const FLUSH_REQUEST_EVENT = 'app://flush-request';

/**
 * A save the native side never received as a command, for example because the webview could
 * not encode the entry. Retrying the same entry fails the same way, so the message asks for
 * the last change to be undone instead of offering a plain retry.
 */
export const ENTRY_NOT_SENT: Readonly<CommandError> = Object.freeze({
  code: 'document',
  message: 'The entry could not be sent to the journal. Undo your last change and try again.',
});

/**
 * Invokes a native command. A rejection that is not a native command error (an invoke or
 * encoding failure) becomes `fallback`, or the generic English message.
 */
async function call<T>(command: string, args?: Record<string, unknown>, fallback?: CommandError): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (fallback && !isCommandError(error)) throw { ...fallback };
    throw toCommandError(error);
  }
}

export function createTauriApi(): JournalApi {
  return {
    guidedExercises: () => call<GuidedExercise[]>('guided_exercises'),
    guidedExercise: (id) => call<GuidedExercise>('guided_exercise', { id }),
    saveGuidedExercise: (exercise) => call<GuidedExercise>('save_guided_exercise', { exercise }),
    guidedExerciseHistory: (id) => call<GuidedExercise[]>('guided_exercise_history', { id }),
    trashGuidedExercise: async (id, revision) => { await call<null>('trash_guided_exercise', { id, revision }); },
    guidedTrash: () => call<GuidedTrash[]>('guided_trash'),
    restoreGuidedExercise: (id) => call<GuidedExercise>('restore_guided_exercise', { id }),
    deleteGuidedExercise: async (id) => { await call<null>('delete_guided_exercise', { id }); },
    createActionFromGuided: (request) => call<CbtActionPlan>('create_action_from_guided', { request }),
    createCbtPractice: (request) => call<CbtPracticeCreated>('create_cbt_practice', { request }),
    cbtJournalSources: (from,to) => call<CbtJournalSource[]>('cbt_journal_sources', { from,to }),
    cbtSourceManifest: (selections) => call<CbtSourceManifest>('cbt_source_manifest', { selections }),
    cbtPractices: () => call<CbtPractice[]>('cbt_practices'),
    cbtPractice: (id) => call<CbtPractice>('cbt_practice', { id }),
    saveCbtPractice: (practice) => call<CbtPractice>('save_cbt_practice', { practice }),
    clearCbtPracticeAnalysis: (id, revision) => call<CbtPractice>('clear_cbt_practice_analysis', { id, revision }),
    cbtPracticeHistory: (id) => call<CbtPractice[]>('cbt_practice_history', { id }),
    cbtPracticeAttempts: (id) => call<CbtPracticeAttempt[]>('cbt_practice_attempts', { id }),
    createCbtPracticeAttempt: (id,revision,date,exercise,operationId) => call<CbtPracticeAttempt>('create_cbt_practice_attempt', { id,revision,date,exercise,operationId }),
    trashCbtPractice: async (id,revision) => { await call<null>('trash_cbt_practice', { id,revision }); },
    cbtPracticeTrash: () => call<CbtPracticeTrash[]>('cbt_practice_trash'),
    restoreCbtPractice: (id) => call<CbtPractice>('restore_cbt_practice', { id }),
    deleteCbtPracticePermanently: async (id) => { await call<null>('delete_cbt_practice_permanently', { id }); },
    cbtAnalysisStatus: (approach = 'cbt') => call<CbtAnalysisStatus>('cbt_analysis_status', { approach }),
    prepareCbtJournalAnalysis: (model,selections,approach = 'cbt') => call<CbtAnalysisPreview>('prepare_cbt_journal_analysis', { model,selections,approach }),
    sendCbtJournalAnalysis: (id) => call<CbtAnalysisResult>('send_cbt_journal_analysis', { id }),
    acceptCbtJournalAnalysis: (request) => call<CbtPracticeCreated>('accept_cbt_journal_analysis', { request }),
    cancelCbtJournalAnalysis: async () => { await call<null>('cancel_cbt_journal_analysis'); },
    cbtEvidence: (from, to) => call<CbtEvidence>('cbt_evidence', { from, to }),
    cbtSessions: () => call<CbtSession[]>('cbt_sessions'),
    cbtSession: (id) => call<CbtSession>('cbt_session', { id }),
    saveCbtSession: (session) => call<CbtSession>('save_cbt_session', { session }),
    cbtSessionHistory: (id) => call<CbtSession[]>('cbt_session_history', { id }),
    trashCbtSession: async (id, revision) => { await call<null>('trash_cbt_session', { id, revision }); },
    cbtTrash: () => call<CbtTrashItem[]>('cbt_trash'),
    restoreCbtSession: (id) => call<CbtSession>('restore_cbt_session', { id }),
    deleteCbtSessionPermanently: async (id) => { await call<null>('delete_cbt_session_permanently', { id }); },
    cbtActionPlans: () => call<CbtActionPlan[]>('cbt_action_plans'),
    cbtActionPlan: (id) => call<CbtActionPlan>('cbt_action_plan', { id }),
    saveCbtActionPlan: (plan) => call<CbtActionPlan>('save_cbt_action_plan', { plan }),
    cbtActionPlanHistory: (id) => call<CbtActionPlan[]>('cbt_action_plan_history', { id }),
    trashCbtActionPlan: async (id, revision) => { await call<null>('trash_cbt_action_plan', { id, revision }); },
    cbtPlanTrash: () => call<CbtPlanTrashItem[]>('cbt_plan_trash'),
    restoreCbtActionPlan: (id) => call<CbtActionPlan>('restore_cbt_action_plan', { id }),
    deleteCbtActionPlanPermanently: async (id) => { await call<null>('delete_cbt_action_plan_permanently', { id }); },
    cbtReviewReminders: () => call<CbtActionPlan[]>('cbt_review_reminders'),
    dismissCbtReviewReminder: (id, revision) => call<CbtActionPlan>('dismiss_cbt_review_reminder', { id, revision }),
    startupStatus: () => call<StartupStatus>('startup_status'),
    retryStartup: () => call<StartupStatus>('retry_startup'),
    today: () => call<string>('today'),
    getPreferences: () => call<Preferences>('get_preferences'),
    setPreferences: (preferences) => call<Preferences>('set_preferences', { preferences }),
    entriesOn: (date) => call<Entry[]>('entries_on', { date }),
    listEntries: () => call<Entry[]>('list_entries'),
    searchEntries: (request) => call<Entry[]>('search_entries', { request }),
    readingReport: (request) => call<ReadingReport>('reading_report', { request }),
    weeklyReview: (date) => call<WeeklyReview>('weekly_review', { date }),
    saveWeeklyNotes: (date, notes, revision) =>
      call<WeeklyReview>('save_weekly_notes', { date, notes, revision }),
    generateWeeklySummary: (date) => call<WeeklyReview>('generate_weekly_summary', { date }),
    clearReadingSummaries: async () => {
      await call<null>('clear_reading_summaries');
    },
    listMilestones: () => call<Milestone[]>('list_milestones'),
    saveMilestone: (milestone) => call<Milestone>('save_milestone', { milestone }),
    deleteMilestone: async (id, revision) => {
      await call<null>('delete_milestone', { id, revision });
    },
    saveEntry: (entry) => call<Entry>('save_entry', { entry }, ENTRY_NOT_SENT),
    trashEntry: async (id, revision) => {
      await call<null>('trash_entry', { id, revision });
    },
    listTrash: () => call<TrashItem[]>('list_trash'),
    restoreEntry: (id) => call<Entry>('restore_entry', { id }),
    deleteEntryPermanently: async (id) => {
      await call<null>('delete_entry_permanently', { id });
    },
    purgeExpiredTrash: async () => {
      await call<null>('purge_expired_trash');
    },
    backupStatus: () => call<BackupStatus>('backup_status'),
    chooseBackupFolder: () => call<BackupStatus>('choose_backup_folder'),
    setBackupPassphrase: (passphrase, remember) =>
      call<BackupStatus>('set_backup_passphrase', { passphrase, remember }),
    forgetBackupPassphrase: () => call<BackupStatus>('forget_backup_passphrase'),
    backupNow: () => call<BackupStatus>('backup_now'),
    runDailyBackup: () => call<BackupStatus>('run_daily_backup'),
    listBackups: () => call<BackupRecord[]>('list_backups'),
    chooseRestoreFile: () => call<PickedBackup | null>('choose_restore_file'),
    restoreBackup: (source: RestoreSource, passphrase, withoutSafetyBackup = false) =>
      call<RestoreOutcome>('restore_backup', { source, passphrase, withoutSafetyBackup }),
    migrateJournal: (passphrase, remember) =>
      call<StartupStatus>('migrate_journal', { passphrase, remember }),
    eraseAppData: (confirmation) => call<StartupStatus>('erase_app_data', { confirmation }),
    openaiStatus: () => call<AiStatus>('openai_status'),
    saveOpenaiKey: (key) => call<AiStatus>('save_openai_key', { key }),
    checkOpenaiKey: () => call<AiStatus>('check_openai_key'),
    removeOpenaiKey: () => call<AiStatus>('remove_openai_key'),
    selectOpenaiModel: (model) => call<AiStatus>('select_openai_model', { model }),
    requestCbtSuggestions: (request) => call<CbtResult>('request_cbt_suggestions', { request }),
    cancelOpenaiRequest: async () => { await call<null>('cancel_openai_request'); },
    aiStatus: () => call<AiStatus>('ai_status'),
    saveAiKey: (key) => call<AiStatus>('save_ai_key', { key }),
    checkAiKey: () => call<AiStatus>('check_ai_key'),
    removeAiKey: () => call<AiStatus>('remove_ai_key'),
    selectAiModel: (model) => call<AiStatus>('select_ai_model', { model }),
    requestCorrections: (request) => call<CorrectionsResult>('request_corrections', { request }),
    finishCorrections: async (requestId, accepted) => {
      await call<null>('finish_corrections', { requestId, accepted });
    },
    cancelAiRequest: async () => {
      await call<null>('cancel_ai_request');
    },
    onFlushRequest(callback) {
      let unlisten: (() => void) | null = null;
      let cancelled = false;
      listen(FLUSH_REQUEST_EVENT, () => {
        Promise.resolve()
          .then(callback)
          .catch(() => {
            // Keep the journal open when a save or flush listener fails.
          });
      }).then(
        (stop) => {
          if (cancelled) stop();
          else unlisten = stop;
        },
        () => {
          // A missing listener must not turn a failed save into a forced quit.
        },
      );
      return () => {
        cancelled = true;
        unlisten?.();
      };
    },
    confirmExit: async () => {
      await call<null>('confirm_exit');
    },
    cancelExit: async () => {
      await call<null>('cancel_exit');
    },
  };
}
