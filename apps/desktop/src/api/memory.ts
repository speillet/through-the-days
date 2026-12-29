import { createMemoryPatternsAdapter } from "./memory/patterns";
import { createMemoryTopicRecallAdapter } from "./memory/topic-recall";
import {createMemorySemanticAdapter} from "./memory/semantic";
import { createMemoryMemoriesAdapter } from "./memory/memories";
import { createMemoryQuestionAdapter } from "./memory/questions";
import { createMemoryGoalAdapter } from "./memory/goals";
import { createMemoryKeywordAdapter } from "./memory/keywords";
import { createMemoryExplorationAdapter } from "./memory/exploration";
// Browser-preview and test implementation of JournalApi. Synthetic Web Storage
// reproduces native persistence, validation, conflict and lifecycle behavior.

import type { JournalApi } from "./contracts";
import { UNKNOWN_ERROR_MESSAGE } from "./errors";
import { MEMORY_STORAGE_KEY } from "./memory-key";
import type { CommandError, ErrorCode } from "./types";
import { createCbtPreview } from "./cbt-preview";
import { createMemoryAiAdapter } from "./memory/ai";
import { createMemoryDesktopAdapter } from "./memory/desktop";
import { createMemoryJournalAdapter } from "./memory/journal";
import { createMemoryPreservationAdapter } from "./memory/preservation";
import { createMemoryReadingAdapter } from "./memory/reading";
import { createMemorySession, type MemoryApiOptions } from "./memory/session";
import { createMemoryStorage, isRecord } from "./memory/storage";
import { createMemoryValidation } from "./memory/validation";

export { MEMORY_STORAGE_KEY };
export { createMemoryStorage };
export type { MemoryApiOptions } from "./memory/session";

export const OPEN_FAILED_MESSAGE =
  "The journal could not be opened. It has not been changed.";

/** English messages, identical to journal-core's and the native shell's for their codes. */
export const ERROR_MESSAGES: Readonly<Record<ErrorCode, string>> =
  Object.freeze({
    memory: "Looking Back could not check this request. Choose a smaller query or period and current permitted sources.",
    question: "The journal question could not be checked. Review the question and its selected passages.",
    semantic: "The topic analysis could not be checked. Review its sources and try again.",
    goal: "The goal could not be saved. Check its dates, settings and event confirmation.",
    cbt: "The exercise could not be saved. Check its answers and try again.",
    storage:
      "The journal could not be saved. Check available disk space and try again.",
    conflict:
      "This entry has changed. Reopen it before saving to avoid overwriting another revision.",
    occupied:
      "This date and slot already contain an entry. Choose a free slot.",
    notFound: "The entry is no longer available.",
    date: "Choose a valid journal date in YYYY-MM-DD format.",
    document: "The journal document has an unsupported structure.",
    migrationRequired:
      "This journal needs a protected migration before it can be opened.",
    unsupported:
      "This journal was created by a newer version of Through the Days or is not a journal database. It has not been changed.",
    score:
      "Mood and energy must be whole numbers from 0 to 10; pride and progress from 1 to 10.",
    completion:
      "Add some writing, a mood score and an energy score before marking this entry complete.",
    reflection: "Each action and small win needs a unique ID and some text.",
    emotion:
      "Choose an emotion from the list or describe it in your own words.",
    backup:
      "The backup could not be created. Check the selected folder and available disk space, then try again.",
    backupValidation:
      "Backup validation failed. The previous backups remain available.",
    restore:
      "The backup could not be restored. Check the passphrase and choose a complete supported backup. Your current journal is unchanged.",
    passphrase:
      "Choose a backup passphrase with at least 12 characters. Keep it somewhere safe for recovery.",
    damaged:
      "Part of the journal file is damaged and could not be read. You can restore your journal from a backup.",
    backupRegistry:
      "This folder's list of backups is damaged or was made by a newer version. Choose a different backup folder; the backups already in it can still be restored with Choose a backup file…",
    backupFolder:
      "The backup folder is not available or can't be written to. Reconnect the drive or choose another folder.",
    backupUnavailable:
      "The backup is not available. Reconnect the drive that holds it or choose another backup. Your current journal is unchanged.",
    safetyBackupFailed:
      "A safety backup of your current journal could not be made, so nothing was restored. If your current journal is damaged, you can restore without a safety backup.",
    notReady: "The journal is not open yet. Finish the step on screen first.",
    needsFolder: "Choose a backup folder first.",
    needsPassphrase: "Enter your backup passphrase first.",
    keychain:
      "macOS Keychain could not store or read the backup passphrase. You can still type it when needed.",
    confirmation: "Type ERASE in capital letters to confirm.",
    aiKeyFormat: "Paste the whole API key, without spaces or line breaks.",
    aiKeychain:
      "macOS Keychain could not store, read or remove the API key. Try again.",
    aiModel: "Choose one of the tested models listed in Settings.",
    aiNoKey: "Save an API key in Settings first.",
    aiNotReady:
      "AI assistance is not ready. Check the provider and model in Settings; nothing was sent.",
    aiUnavailable:
      "The AI provider could not be reached. Check your connection and try again; your text is unchanged.",
    aiKeyRejected:
      "The AI provider did not accept the saved API key. Replace it in Settings; your text is unchanged.",
    aiRequestFailed:
      "The AI provider could not process this request. Your text is unchanged.",
    aiRepeated:
      "There is no new information in these inputs. You can continue manually, choose an exercise, pause or return to your journal.",
    aiRefused: "The AI provider declined this request. Your text is unchanged.",
    aiInvalidOutput:
      "The AI response could not be checked, so no result is shown. Your text is unchanged.",
    aiCancelled: "The request was cancelled. Your text is unchanged.",
    aiTimedOut:
      "The AI provider took too long to answer. Your text is unchanged; you can try again.",
    aiModelUnavailable:
      "The chosen model is no longer available. Choose another model in Settings; nothing was sent.",
    aiTooLong:
      "This writing is longer than the chosen model can take, so nothing was sent.",
    unknown: UNKNOWN_ERROR_MESSAGE,
  });

function failure(code: ErrorCode): CommandError {
  return { code, message: ERROR_MESSAGES[code] };
}

function isFailure(value: unknown): value is CommandError {
  return (
    isRecord(value) &&
    typeof value.code === "string" &&
    typeof value.message === "string"
  );
}

export function createMemoryApi(options: MemoryApiOptions = {}): JournalApi {
  const session = createMemorySession(options, {
    failure,
    isFailure,
    errors: ERROR_MESSAGES,
    openFailedMessage: OPEN_FAILED_MESSAGE,
  });
  const validation = createMemoryValidation(failure);
  const memoryContext={load:session.load,commit:session.commit,requireReady:session.requireReady,nowUnix:session.nowUnix,activeEntries:session.activeEntries,failure};
  const memories=createMemoryMemoriesAdapter(memoryContext);
  const questions=createMemoryQuestionAdapter(memoryContext,memories,options.journalQuestions);
  const {cancel:cancelSemantic,topicChoices,topicEvidence,...semantic}=createMemorySemanticAdapter({load:session.load,commit:session.commit,requireReady:session.requireReady,nowUnix:session.nowUnix,activeEntries:session.activeEntries,failure},options.semanticTopics);
  const ai = createMemoryAiAdapter({
    storage: session.storage,
    options: session.aiOptions,
    cancelOpenai: () => {
      cancelSemantic();
      void questions.cancelJournalQuestion();
    },
    failure,
    isFailure,
  });
  const cancelAi = () => {
    void ai.cancelAiRequest();
    void ai.cancelOpenaiRequest();
    void ai.cancelOpenrouterRequest();
  };
  return {
    ...createCbtPreview(
      (work, write = false) => {
        session.requireReady();
        const loaded = session.load();
        session.entriesOf(loaded.state);
        const result = work(loaded.state.journal);
        if (write) session.commit(loaded);
        return result;
      },
      session.nowUnix,
      () => session.activeEntries(session.load().state),
      session.journalAnalysis,
    ),
    ...createMemoryJournalAdapter({
      load: session.load,
      commit: session.commit,
      requireReady: session.requireReady,
      nowUnix: session.nowUnix,
      failure,
      normaliseEntry: validation.normaliseEntry,
      normalisePreferences: validation.normalisePreferences,
      validateEntry: validation.validateEntry,
      copy: session.copy,
      entriesOf: session.entriesOf,
      findActive: session.findActive,
      findTrashed: session.findTrashed,
      slotTaken: session.slotTaken,
      activeEntries: session.activeEntries,
      purgeExpired: session.purgeExpired,
    }),
    ...createMemoryExplorationAdapter({
      load: session.load,
      commit: session.commit,
      requireReady: session.requireReady,
      failure,
      activeEntries: session.activeEntries,
    }),
    ...semantic,
    ...memories,
    ...questions,
    ...createMemoryPatternsAdapter(memoryContext),
    ...createMemoryTopicRecallAdapter({choices:()=>topicChoices(),topic:id=>topicChoices(false).find(k=>k.id===id),evidence:topicEvidence,failure}),
    prepareSemanticTopics: async (...args) => {await questions.cancelJournalQuestion();return semantic.prepareSemanticTopics(...args);},
    prepareJournalQuestion: async (...args) => {cancelSemantic();return questions.prepareJournalQuestion(...args);},
    ...createMemoryGoalAdapter({load: session.load, commit: session.commit, requireReady: session.requireReady, nowUnix: session.nowUnix, failure}),
    ...createMemoryKeywordAdapter({
      load: session.load, commit: session.commit, requireReady: session.requireReady,
      nowUnix: session.nowUnix, failure, activeEntries: session.activeEntries,
    }),
    ...createMemoryReadingAdapter({
      load: session.load,
      commit: session.commit,
      requireReady: session.requireReady,
      failure,
      activeEntries: session.activeEntries,
    }),
    ...ai,
    ...createMemoryPreservationAdapter({
      state: session.preservationState,
      cancelAi,
      load: session.load,
      commit: session.commit,
      requireReady: session.requireReady,
      nowUnix: session.nowUnix,
      failure,
      copy: session.copy,
      fingerprint: session.fingerprint,
      validatePassphrase: session.validatePassphrase,
      entriesOf: session.entriesOf,
      statusOf: session.statusOf,
      folderChosen: session.folderChosen,
      journalToday: session.journalToday,
      addBackup: session.addBackup,
      publishBackup: session.publishBackup,
      purgeExpired: session.purgeExpired,
      activeCount: session.activeCount,
      holdsReadingRecords: session.holdsReadingRecords,
      startupStatusOf: session.startupStatusOf,
    }),
    ...createMemoryDesktopAdapter({
      startupStatus: session.readStartupStatus,
      retryStartup: session.retryStartupStatus,
      today: session.desktopToday,
      eraseAppData: confirmation=>{
        const status=session.eraseApplicationData(confirmation);
        cancelAi();
        return status;
      },
    }),
  };
}
