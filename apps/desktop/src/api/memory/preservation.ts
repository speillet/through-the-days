import { validSemanticSnapshot } from "./semantic-validation";
import { validMemorySnapshot } from "./memories-validation";
import { validQuestionSnapshot } from "./questions-validation";
import { validGoalSnapshot } from "../goal-preview/validation";
import { validKeywordSnapshot } from "../keyword-preview/validation";
import { validateTagSnapshot } from "../tags-preview";
import { GUIDED_TEMPLATES } from "../../domain/guided";
import { validateGuidedSnapshot } from "../guided-preview";
import type { PreservationPort } from "../ports/preservation";
import { validatePracticeSnapshot } from "../practice-preview";
import type {
  BackupStatus,
  CommandError,
  ErrorCode,
  RestoreOutcome,
  StartupStatus,
} from "../types";
import type { Loaded, PersistedState, StoredEntry } from "./context";

export interface MemoryPreservationState {
  startup: StartupStatus;
  planUnreadable: boolean;
  simulatedNewerJournal: boolean;
  sessionFingerprint: string | null;
  lastError: CommandError | null;
  pickedBackup: string | null;
  automaticFailureAt: number | null;
}

export interface MemoryPreservationContext {
  state: MemoryPreservationState;
  cancelAi(): void;
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  failure(code: ErrorCode): CommandError;
  copy<T>(value: T): T;
  fingerprint(passphrase: string): string;
  validatePassphrase(passphrase: string): void;
  entriesOf(state: PersistedState): StoredEntry[];
  statusOf(loaded: Loaded): BackupStatus;
  folderChosen(state: PersistedState): boolean;
  journalToday(state: PersistedState): string;
  addBackup(state: PersistedState, passphraseFingerprint: string): void;
  publishBackup(loaded: Loaded, passphraseFingerprint: string): void;
  purgeExpired(state: PersistedState): boolean;
  activeCount(state: PersistedState): number;
  holdsReadingRecords(state: PersistedState): boolean;
  startupStatusOf(
    state: StartupStatus["state"],
    message?: string | null,
    fromVersion?: number | null,
  ): StartupStatus;
}

const AUTOMATIC_RETRY_SECONDS = 60 * 60;

export function createMemoryPreservationAdapter(
  context: MemoryPreservationContext,
): PreservationPort {
  const state = context.state;
  return {
    async backupStatus() {
      return context.statusOf(context.load());
    },

    async chooseBackupFolder() {
      const loaded = context.load();
      state.planUnreadable = false;
      loaded.damagedPlan = undefined;
      loaded.state.plan.folderChosen = true;
      state.automaticFailureAt = null;
      context.commit(loaded);
      return context.statusOf(loaded);
    },

    async setBackupPassphrase(passphrase, remember) {
      context.validatePassphrase(passphrase);
      const loaded = context.load();
      state.sessionFingerprint = context.fingerprint(passphrase);
      loaded.state.plan.rememberedFingerprint = remember
        ? state.sessionFingerprint
        : null;
      loaded.damagedPlan = undefined;
      state.lastError = null;
      state.automaticFailureAt = null;
      context.commit(loaded);
      return context.statusOf(loaded);
    },

    async forgetBackupPassphrase() {
      const loaded = context.load();
      state.sessionFingerprint = null;
      loaded.state.plan.rememberedFingerprint = null;
      loaded.damagedPlan = undefined;
      context.commit(loaded);
      return context.statusOf(loaded);
    },

    async backupNow() {
      context.requireReady();
      const loaded = context.load();
      if (!context.folderChosen(loaded.state))
        throw context.failure("needsFolder");
      if (state.sessionFingerprint === null)
        throw context.failure("needsPassphrase");
      context.publishBackup(loaded, state.sessionFingerprint);
      return context.statusOf(loaded);
    },

    async runDailyBackup() {
      context.requireReady();
      const loaded = context.load();
      const due =
        loaded.state.plan.lastSuccessDate !==
        context.journalToday(loaded.state);
      if (
        !due ||
        !context.folderChosen(loaded.state) ||
        state.sessionFingerprint === null
      ) {
        return context.statusOf(loaded);
      }
      if (
        state.automaticFailureAt !== null &&
        context.nowUnix() - state.automaticFailureAt < AUTOMATIC_RETRY_SECONDS
      ) {
        return context.statusOf(loaded);
      }
      try {
        context.publishBackup(loaded, state.sessionFingerprint);
      } catch {
        state.automaticFailureAt = context.nowUnix();
        return context.statusOf(context.load());
      }
      state.automaticFailureAt = null;
      return context.statusOf(loaded);
    },

    async listBackups() {
      const { state: stored } = context.load();
      if (!context.folderChosen(stored)) return [];
      return [...stored.folder]
        .sort((a, b) => b.createdAt - a.createdAt)
        .map(({ name, createdAt, sizeBytes }) => ({
          name,
          createdAt,
          sizeBytes,
        }));
    },

    async chooseRestoreFile() {
      const newest = [...context.load().state.folder].sort(
        (a, b) => b.createdAt - a.createdAt,
      )[0];
      state.pickedBackup = newest?.name ?? null;
      return newest ? { name: newest.name } : null;
    },

    async restoreBackup(
      source,
      passphrase,
      withoutSafetyBackup = false,
    ): Promise<RestoreOutcome> {
      context.cancelAi();
      const loaded = context.load();
      const stored = loaded.state;
      let name: string | null;
      if (source.kind === "registered") {
        if (!context.folderChosen(stored)) throw context.failure("needsFolder");
        name = source.name;
      } else {
        name = state.pickedBackup;
      }
      const backup = stored.folder.find((item) => item.name === name);
      if (!backup) throw context.failure("backupUnavailable");
      if (
        typeof passphrase !== "string" ||
        context.fingerprint(passphrase) !== backup.fingerprint
      ) {
        throw context.failure("restore");
      }
      try {
        if (!validateTagSnapshot(backup.snapshot)) throw new Error("Invalid tags");
        if (!validSemanticSnapshot(backup.snapshot)) throw new Error("Invalid semantic metadata");
        if (!validMemorySnapshot(backup.snapshot)) throw new Error("Invalid memory metadata");
        if (!validQuestionSnapshot(backup.snapshot)) throw new Error("Invalid question metadata");
        if (!validGoalSnapshot(backup.snapshot)) throw new Error("Invalid goals");
        if (!validKeywordSnapshot(backup.snapshot)) throw new Error("Invalid keywords");
        validatePracticeSnapshot(backup.snapshot);
        validateGuidedSnapshot(backup.snapshot, GUIDED_TEMPLATES);
      } catch {
        throw context.failure("restore");
      }

      if (state.startup.state !== "ready") {
        const setAside = `journal.unreadable-${context.nowUnix()}.sqlite`;
        stored.setAside.push({
          name: setAside,
          journal: loaded.damagedJournal ?? context.copy(stored.journal),
        });
        loaded.damagedJournal = undefined;
        stored.journal = context.copy(backup.snapshot);
        context.purgeExpired(stored);
        context.commit(loaded);
        state.simulatedNewerJournal = false;
        state.startup = context.startupStatusOf("ready");
        state.pickedBackup = null;
        return {
          entries: context.activeCount(stored),
          safetyBackup: false,
          setAside,
        };
      }

      let safetyBackup = false;
      if (context.folderChosen(stored) && state.sessionFingerprint !== null) {
        let entries: StoredEntry[] | null = null;
        try {
          entries = context.entriesOf(stored);
        } catch {
          if (!withoutSafetyBackup) throw context.failure("safetyBackupFailed");
        }
        if (
          entries &&
          (entries.length > 0 || context.holdsReadingRecords(stored))
        ) {
          context.addBackup(stored, state.sessionFingerprint);
          safetyBackup = true;
        }
      }
      stored.journal = context.copy(backup.snapshot);
      context.purgeExpired(stored);
      context.commit(loaded);
      state.pickedBackup = null;
      return {
        entries: context.activeCount(stored),
        safetyBackup,
        setAside: null,
      };
    },

    async migrateJournal(passphrase, remember) {
      if (state.startup.state !== "needsMigration") return { ...state.startup };
      const loaded = context.load();
      if (!context.folderChosen(loaded.state))
        throw context.failure("needsFolder");
      let print: string;
      if (passphrase === null) {
        if (state.sessionFingerprint === null)
          throw context.failure("needsPassphrase");
        print = state.sessionFingerprint;
        if (remember) loaded.state.plan.rememberedFingerprint = print;
      } else {
        context.validatePassphrase(passphrase);
        print = context.fingerprint(passphrase);
        state.sessionFingerprint = print;
        loaded.state.plan.rememberedFingerprint = remember ? print : null;
      }
      context.addBackup(loaded.state, print);
      context.commit(loaded);
      state.startup = context.startupStatusOf("ready");
      return { ...state.startup };
    },
  };
}
