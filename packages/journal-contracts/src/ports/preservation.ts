import type {
  BackupRecord,
  BackupStatus,
  PickedBackup,
  RestoreOutcome,
  RestoreSource,
  StartupStatus,
} from "../types";

/** Device-local preservation, migration and encrypted recovery. */
export interface PreservationPort {
  backupStatus(): Promise<BackupStatus>;
  chooseBackupFolder(): Promise<BackupStatus>;
  setBackupPassphrase(
    passphrase: string,
    remember: boolean,
  ): Promise<BackupStatus>;
  forgetBackupPassphrase(): Promise<BackupStatus>;
  backupNow(): Promise<BackupStatus>;
  runDailyBackup(): Promise<BackupStatus>;
  listBackups(): Promise<BackupRecord[]>;
  chooseRestoreFile(): Promise<PickedBackup | null>;
  restoreBackup(
    source: RestoreSource,
    passphrase: string,
    withoutSafetyBackup?: boolean,
  ): Promise<RestoreOutcome>;
  migrateJournal(
    passphrase: string | null,
    remember: boolean,
  ): Promise<StartupStatus>;
}
