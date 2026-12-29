import { BACKUPS_KEPT, PASSPHRASE_MIN_LENGTH } from "../../domain/backup";
import { todayIn } from "../../domain/dates";
import { newId } from "../../domain/entry";
import { PREVIEW_AI_STORAGE_KEY, PREVIEW_OPENAI_STORAGE_KEY, PREVIEW_OPENROUTER_STORAGE_KEY, type PreviewAiOptions } from "../ai-preview";
import { purgeCbt } from "../cbt-preview";
import { fnv1a } from "../reading-preview";
import type { JournalAnalysisFixture } from "../practice-preview";
import type {
  BackupState,
  BackupStatus,
  CommandError,
  Entry,
  ErrorCode,
  StartupState,
  StartupStatus,
} from "../types";
import type { Loaded, PersistedState, StoredEntry } from "./context";
import { TRASH_RETENTION_SECONDS } from "./context";
import type { MemoryPreservationState } from "./preservation";
import {
  createMemoryStore,
  defaultStorage,
  entriesOf as storedEntriesOf,
  initialState,
} from "./storage";

const SYNTHETIC_BACKUP_FOLDER = "Synthetic backups";
const SYNTHETIC_BACKUP_PATH = "~/Documents/Synthetic backups";
const PREVIEW_DATA_LOCATION = "Browser preview storage (synthetic data only)";
const ERASE_CONFIRMATION = "ERASE";

export interface MemoryApiOptions {
  journalQuestions?: import("./questions").QuestionFixture;
  /** Explicit synthetic journal-analysis transport for isolated browser tests only. */
  journalAnalysis?: JournalAnalysisFixture;
  semanticTopics?: import("./semantic").SemanticFixture;
  /** Defaults to window.localStorage (or a private in-memory store when unavailable). */
  storage?: Storage;
  /** Clock for today, trash retention and backup times. */
  now?: () => Date;
  /**
   * Simulates the state found at launch. A failed/unsupported launch remains on the
   * startup screen until retry/restore/erase; needsMigration waits for migrateJournal.
   */
  startup?: Partial<StartupStatus>;
  /** The synthetic AI provider: tested and available models, reachability. */
  ai?: PreviewAiOptions;
}

interface SessionDependencies {
  failure(code: ErrorCode): CommandError;
  isFailure(value: unknown): value is CommandError;
  errors: Readonly<Record<ErrorCode, string>>;
  openFailedMessage: string;
}

export function createMemorySession(
  options: MemoryApiOptions,
  dependencies: SessionDependencies,
) {
  const { failure, isFailure, errors, openFailedMessage } = dependencies;
  const storage = options.storage ?? defaultStorage();
  const { load, commit } = createMemoryStore(storage, failure);
  const now = options.now ?? (() => new Date());
  const nowUnix = () => Math.floor(now().getTime() / 1000);
  const requested = options.startup ?? {};
  const dataLocation = requested.dataLocation ?? PREVIEW_DATA_LOCATION;
  let simulatedNewerJournal = requested.state === "unsupported";

  const startupStatusOf = (
    state: StartupState,
    message: string | null = null,
    fromVersion: number | null = null,
  ): StartupStatus => ({ state, fromVersion, message, dataLocation });

  const openJournal = (): StartupStatus => {
    if (simulatedNewerJournal) {
      return startupStatusOf("unsupported", errors.unsupported);
    }
    if (load().damagedJournal !== undefined) {
      return startupStatusOf("failed", errors.damaged);
    }
    return startupStatusOf("ready");
  };

  let startup: StartupStatus = requested.state
    ? startupStatusOf(
        requested.state,
        requested.message ??
          (requested.state === "unsupported"
            ? errors.unsupported
            : requested.state === "failed"
              ? openFailedMessage
              : null),
        requested.fromVersion ??
          (requested.state === "needsMigration" ? 1 : null),
      )
    : openJournal();

  const launched = load();
  let planUnreadable = launched.damagedPlan !== undefined;
  let sessionFingerprint: string | null =
    launched.state.plan.rememberedFingerprint;
  let lastError: CommandError | null = null;
  let pickedBackup: string | null = null;
  let automaticFailureAt: number | null = null;

  const preservationState: MemoryPreservationState = {
    get startup() {
      return startup;
    },
    set startup(value) {
      startup = value;
    },
    get planUnreadable() {
      return planUnreadable;
    },
    set planUnreadable(value) {
      planUnreadable = value;
    },
    get simulatedNewerJournal() {
      return simulatedNewerJournal;
    },
    set simulatedNewerJournal(value) {
      simulatedNewerJournal = value;
    },
    get sessionFingerprint() {
      return sessionFingerprint;
    },
    set sessionFingerprint(value) {
      sessionFingerprint = value;
    },
    get lastError() {
      return lastError;
    },
    set lastError(value) {
      lastError = value;
    },
    get pickedBackup() {
      return pickedBackup;
    },
    set pickedBackup(value) {
      pickedBackup = value;
    },
    get automaticFailureAt() {
      return automaticFailureAt;
    },
    set automaticFailureAt(value) {
      automaticFailureAt = value;
    },
  };

  const requireReady = (): void => {
    if (startup.state !== "ready") throw failure("notReady");
  };

  const copy = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

  const entriesOf = (state: PersistedState): StoredEntry[] =>
    storedEntriesOf(state, failure);

  const sortBySlot = (a: StoredEntry, b: StoredEntry): number =>
    a.entry.slot === b.entry.slot ? 0 : a.entry.slot === "morning" ? -1 : 1;

  const journalToday = (state: PersistedState): string =>
    todayIn(state.journal.preferences.timeZone, now());

  const statusOf = ({ state }: Loaded): BackupStatus => {
    const { plan } = state;
    let backupState: BackupState;
    if (planUnreadable) backupState = "settingsUnreadable";
    else if (!plan.folderChosen) backupState = "needsFolder";
    else if (plan.lastSuccessDate === journalToday(state)) {
      backupState = "upToDate";
    } else if (sessionFingerprint === null) {
      backupState = "needsPassphrase";
    } else if (lastError) {
      backupState = "failed";
    } else {
      backupState = "due";
    }
    return {
      state: backupState,
      folderName: plan.folderChosen ? SYNTHETIC_BACKUP_FOLDER : null,
      folderPath: plan.folderChosen ? SYNTHETIC_BACKUP_PATH : null,
      passphraseAvailable: sessionFingerprint !== null,
      remembered: plan.rememberedFingerprint !== null,
      keychainPending: false,
      keychainWarning: null,
      settingsNotSaved: false,
      lastSuccessDate: plan.lastSuccessDate,
      lastSuccessAt: plan.lastSuccessAt,
      lastError: lastError ? { ...lastError } : null,
      retentionWarning: plan.retentionWarning,
      backupCount: plan.folderChosen ? state.folder.length : 0,
    };
  };

  const folderChosen = (state: PersistedState): boolean =>
    !planUnreadable && state.plan.folderChosen;

  const addBackup = (
    state: PersistedState,
    passphraseFingerprint: string,
  ): void => {
    const createdAt = nowUnix();
    const snapshot = copy({ ...state.journal, entries: entriesOf(state) });
    state.folder.push({
      name: `ttd-${createdAt}-${newId()}.ttd.age`,
      createdAt,
      sizeBytes: JSON.stringify(snapshot).length,
      fingerprint: passphraseFingerprint,
      snapshot,
    });
    state.folder.sort((a, b) => a.createdAt - b.createdAt);
    while (state.folder.length > BACKUPS_KEPT) state.folder.shift();
  };

  const publishBackup = (
    loaded: Loaded,
    passphraseFingerprint: string,
  ): void => {
    const { state } = loaded;
    try {
      addBackup(state, passphraseFingerprint);
      state.plan.lastSuccessDate = journalToday(state);
      state.plan.lastSuccessAt = nowUnix();
      state.plan.retentionWarning = false;
      commit(loaded);
    } catch (caught) {
      lastError =
        isFailure(caught) && caught.code === "damaged"
          ? failure("damaged")
          : failure("backup");
      throw lastError;
    }
    lastError = null;
  };

  const purgeExpired = (state: PersistedState): boolean => {
    const cutoff = nowUnix() - TRASH_RETENTION_SECONDS;
    const entries = entriesOf(state);
    const kept = entries.filter(
      (item) => item.trashedAt === null || item.trashedAt > cutoff,
    );
    state.journal.entries = kept;
    return purgeCbt(state.journal, nowUnix()) || kept.length !== entries.length;
  };

  const findActive = (
    state: PersistedState,
    id: string,
  ): StoredEntry | undefined =>
    entriesOf(state).find(
      (item) => item.entry.id === id && item.trashedAt === null,
    );

  const findTrashed = (
    state: PersistedState,
    id: string,
  ): StoredEntry | undefined =>
    entriesOf(state).find(
      (item) => item.entry.id === id && item.trashedAt !== null,
    );

  const slotTaken = (
    state: PersistedState,
    entry: Entry,
    exceptId?: string,
  ): boolean =>
    entriesOf(state).some(
      (item) =>
        item.trashedAt === null &&
        item.entry.date === entry.date &&
        item.entry.slot === entry.slot &&
        item.entry.id !== exceptId,
    );

  const activeCount = (state: PersistedState): number =>
    entriesOf(state).filter((item) => item.trashedAt === null).length;

  const holdsReadingRecords = (state: PersistedState): boolean =>
    Object.keys(state.journal.memoryIds ?? {}).length > 0 ||
    Object.keys(state.journal.questionIds ?? {}).length > 0 ||
    (state.journal.goalIds?.length ?? 0) > 0 ||
    (state.journal.semanticIds?.length ?? 0) > 0 ||
    (state.journal.keywords?.keywords.length ?? 0) > 0 ||
    (state.journal.tags?.tags.length ?? 0) > 0 ||
    (state.journal.milestones ?? []).length > 0 ||
    Object.values(state.journal.weeklyReviews ?? {}).some(
      (review) => review.notes !== "",
    ) ||
    (state.journal.cbtSessions ?? []).length > 0 ||
    (state.journal.cbtPlans ?? []).length > 0 ||
    (state.journal.cbtPractices ?? []).length > 0 ||
    (state.journal.guidedExercises ?? []).length > 0;

  const activeEntries = (state: PersistedState): Entry[] => {
    requireReady();
    return entriesOf(state)
      .filter((item) => item.trashedAt === null)
      .sort((a, b) =>
        a.entry.date === b.entry.date
          ? sortBySlot(a, b)
          : a.entry.date < b.entry.date
            ? 1
            : -1,
      )
      .map((item) => item.entry);
  };

  const fingerprint = (passphrase: string): string =>
    fnv1a(passphrase).toString(16).padStart(8, "0");

  const validatePassphrase = (passphrase: string): void => {
    if (
      typeof passphrase !== "string" ||
      Array.from(passphrase).length < PASSPHRASE_MIN_LENGTH
    ) {
      throw failure("passphrase");
    }
  };

  const readStartupStatus = (): StartupStatus => ({ ...startup });

  const retryStartupStatus = (): StartupStatus => {
    if (startup.state === "failed" || startup.state === "unsupported") {
      startup = openJournal();
    }
    return { ...startup };
  };

  const desktopToday = (): string => {
    requireReady();
    return journalToday(load().state);
  };

  const eraseApplicationData = (confirmation: string): StartupStatus => {
    if (confirmation !== ERASE_CONFIRMATION) throw failure("confirmation");
    const { state } = load();
    commit({
      state: { ...initialState(), folder: state.folder },
      damagedJournal: undefined,
      damagedPlan: undefined,
    });
    sessionFingerprint = null;
    lastError = null;
    pickedBackup = null;
    planUnreadable = false;
    automaticFailureAt = null;
    simulatedNewerJournal = false;
    try {
      storage.removeItem(PREVIEW_AI_STORAGE_KEY);
      storage.removeItem(PREVIEW_OPENAI_STORAGE_KEY);
      storage.removeItem(PREVIEW_OPENROUTER_STORAGE_KEY);
    } catch {
      // The synthetic state is already erased when Web Storage refuses removal.
    }
    startup = startupStatusOf("ready");
    return { ...startup };
  };

  return {
    storage,
    load,
    commit,
    nowUnix,
    requireReady,
    entriesOf,
    journalToday,
    statusOf,
    folderChosen,
    addBackup,
    publishBackup,
    purgeExpired,
    findActive,
    findTrashed,
    slotTaken,
    activeCount,
    holdsReadingRecords,
    activeEntries,
    fingerprint,
    validatePassphrase,
    copy,
    preservationState,
    startupStatusOf,
    readStartupStatus,
    retryStartupStatus,
    desktopToday,
    eraseApplicationData,
    aiOptions: options.ai ?? {},
    journalAnalysis: options.journalAnalysis,
  };
}
