import type { PreservationPort } from "../ports/preservation";
import type {
  BackupRecord,
  BackupStatus,
  PickedBackup,
  RestoreOutcome,
  RestoreSource,
  StartupStatus,
} from "../types";
import { call } from "./shared";

export function createPreservationAdapter(): PreservationPort {
  return {
    backupStatus: () => call<BackupStatus>("backup_status"),
    chooseBackupFolder: () => call<BackupStatus>("choose_backup_folder"),
    setBackupPassphrase: (passphrase, remember) =>
      call<BackupStatus>("set_backup_passphrase", { passphrase, remember }),
    forgetBackupPassphrase: () =>
      call<BackupStatus>("forget_backup_passphrase"),
    backupNow: () => call<BackupStatus>("backup_now"),
    runDailyBackup: () => call<BackupStatus>("run_daily_backup"),
    listBackups: () => call<BackupRecord[]>("list_backups"),
    chooseRestoreFile: () => call<PickedBackup | null>("choose_restore_file"),
    restoreBackup: (
      source: RestoreSource,
      passphrase,
      withoutSafetyBackup = false,
    ) =>
      call<RestoreOutcome>("restore_backup", {
        source,
        passphrase,
        withoutSafetyBackup,
      }),
    migrateJournal: (passphrase, remember) =>
      call<StartupStatus>("migrate_journal", { passphrase, remember }),
  };
}
