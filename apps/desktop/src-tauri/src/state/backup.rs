//! Backup settings, status and the explicit and daily backups (D-005 to D-007, D-009).
//!
//! The chosen folder, the Keychain choice and the last success live in the device-local backup
//! plan. The passphrase lives in memory for the session and, when remembered, in Keychain.
//!
//! The backup folder may be on a slow drive or a share that stops answering, so the journal is
//! never held while it is used. A backup holds the journal only to take its snapshot and to
//! record its result; it is encrypted, written, verified and registered in the folder without
//! it, while the backup lock keeps other backups waiting. Its result is recorded only if the
//! folder and the passphrase it used are still the session's. The backups counted in the status
//! and listed in settings are read after the journal is released.

use super::{AppState, Core};
use crate::{diagnostics, error::CommandError, keychain::KeychainError, paths};
use chrono::{DateTime, TimeDelta, Utc};
use journal_core::{
    BackupInfo, BackupRecord, BackupSnapshot, Error, list_backups, probe_backup_folder,
    validate_passphrase,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// How long automatic daily backups pause after one fails, unless the folder or the passphrase
/// changes. "Back up now" always tries.
const AUTOMATIC_RETRY_DELAY: TimeDelta = TimeDelta::minutes(60);

/// What the backup routine needs or reports, as `BackupState` in `api/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BackupState {
    SettingsUnreadable,
    NeedsFolder,
    NeedsPassphrase,
    Due,
    UpToDate,
    Failed,
}

/// Derives the backup state, checking in this order: the stored backup settings could be read,
/// a folder is chosen, today's backup succeeded, the passphrase is available, the last attempt
/// failed.
pub fn backup_state(
    settings_unreadable: bool,
    has_folder: bool,
    last_success_date: Option<&str>,
    today: Option<&str>,
    passphrase_available: bool,
    has_error: bool,
) -> BackupState {
    if settings_unreadable {
        BackupState::SettingsUnreadable
    } else if !has_folder {
        BackupState::NeedsFolder
    } else if last_success_date.is_some() && last_success_date == today {
        BackupState::UpToDate
    } else if !passphrase_available {
        BackupState::NeedsPassphrase
    } else if has_error {
        BackupState::Failed
    } else {
        BackupState::Due
    }
}

/// What Keychain did not do after a passphrase change, which still applies to the session, as
/// `KeychainWarning` in `api/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::enum_variant_names,
    reason = "each variant names what Keychain did not do, as the renderer's names do"
)]
pub enum KeychainWarning {
    /// The passphrase could not be stored, so it lasts for this session only.
    NotRemembered,
    /// The passphrase could not be stored in place of the one remembered before. It lasts for
    /// this session only, and the earlier one may remain in Keychain, where the app no longer
    /// reads it.
    NotReplaced,
    /// The remembered passphrase could not be removed. It may remain in Keychain, where the app
    /// no longer reads it.
    NotRemoved,
}

impl KeychainWarning {
    /// The warning after Keychain stored a new passphrase with the outcome `stored`. A refused
    /// store leaves a passphrase remembered before (`replacing`) where it was.
    fn after_store(stored: Result<(), KeychainError>, replacing: bool) -> Option<Self> {
        stored.err().map(|_| {
            if replacing {
                Self::NotReplaced
            } else {
                Self::NotRemembered
            }
        })
    }

    /// The warning after Keychain deleted the item with the outcome `deleted`.
    fn after_delete(deleted: Result<(), KeychainError>) -> Option<Self> {
        deleted.err().map(|_| Self::NotRemoved)
    }
}

/// The backup routine's state for the renderer, as `BackupStatus` in `api/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    pub state: BackupState,
    /// Display-only; the renderer never sends it back.
    pub folder_name: Option<String>,
    pub folder_path: Option<String>,
    pub passphrase_available: bool,
    pub remembered: bool,
    /// The launch is still reading the remembered passphrase from Keychain, for example while
    /// a macOS prompt waits for an answer, and no passphrase change has replaced it since.
    pub keychain_pending: bool,
    /// Set only in the reply to a passphrase change that Keychain did not follow.
    pub keychain_warning: Option<KeychainWarning>,
    /// Set only in the reply to a passphrase change whose backup settings could not be stored.
    /// The change still applies to this session, but the next launch follows the Keychain choice
    /// stored before.
    pub settings_not_saved: bool,
    pub last_success_date: Option<String>,
    pub last_success_at: Option<i64>,
    pub last_error: Option<CommandError>,
    pub retention_warning: bool,
    pub backup_count: usize,
}

impl AppState {
    /// Uses `folder` for future backups once it is known to be outside the application data
    /// folder and able to receive backups.
    ///
    /// The check writes, publishes and removes a small file, as a backup would, without holding
    /// the journal, and the backups in the folder are counted without it. A refused folder
    /// leaves the backup settings unchanged.
    pub fn choose_backup_folder(
        &self,
        folder: PathBuf,
        now: DateTime<Utc>,
    ) -> Result<BackupStatus, CommandError> {
        let data_dir = {
            let core = self.lock();
            core.require_data_owner()?;
            core.paths.data_dir.clone()
        };
        if paths::is_within(&folder, &data_dir) {
            return Err(CommandError::data_folder_chosen());
        }
        if let Err(error) = probe_backup_folder(&folder) {
            diagnostics::record("check backup folder", error.code());
            return Err(error.into());
        }
        let status = self.lock().set_backup_folder(folder, now)?;
        Ok(status.counted())
    }

    /// Keeps a new passphrase for this session and remembers it in Keychain only when asked.
    /// Existing backups keep the passphrase they were created with.
    ///
    /// Keychain is used without holding the journal. When it fails, the passphrase still works
    /// for this session and is recorded as not remembered, and the status returned says what
    /// Keychain did not do, including a passphrase remembered before that it may still hold.
    /// Backup settings that cannot be stored never undo the change either: the status returned
    /// says they were not saved. The backups in the folder are counted once the journal is
    /// released.
    pub fn set_backup_passphrase(
        &self,
        passphrase: Zeroizing<String>,
        remember: bool,
        now: DateTime<Utc>,
    ) -> Result<BackupStatus, CommandError> {
        self.lock().require_data_owner()?;
        validate_passphrase(&passphrase)?;
        let (keychain_warning, settings_not_saved, status) = {
            let _changing = self.secrets();
            let keychain = if remember {
                self.keychain.store(&passphrase)
            } else {
                self.keychain.delete()
            };
            let mut core = self.lock();
            // Holding `secrets` kept the Keychain choice as it was before the operation.
            let keychain_warning = if remember {
                KeychainWarning::after_store(keychain, core.plan.remember)
            } else {
                KeychainWarning::after_delete(keychain)
            };
            let settings_not_saved = core
                .adopt_passphrase(passphrase, remember, keychain)
                .is_err();
            (
                keychain_warning,
                settings_not_saved,
                core.uncounted_status(now),
            )
        };
        Ok(BackupStatus {
            keychain_warning,
            settings_not_saved,
            ..status.counted()
        })
    }

    /// Forgets the session passphrase and removes the Keychain item. When Keychain cannot
    /// remove it, the passphrase is forgotten all the same and no longer read at launch, and the
    /// status returned says it may remain in Keychain. When the backup settings cannot be stored,
    /// the passphrase is forgotten for this session, and the status returned says they were not
    /// saved, so a later launch may still read the item.
    pub fn forget_backup_passphrase(
        &self,
        now: DateTime<Utc>,
    ) -> Result<BackupStatus, CommandError> {
        self.lock().require_data_owner()?;
        let (keychain_warning, settings_not_saved, status) = {
            let _changing = self.secrets();
            let deleted = self.keychain.delete();
            let mut core = self.lock();
            let settings_not_saved = core.forget_passphrase(deleted).is_err();
            (
                KeychainWarning::after_delete(deleted),
                settings_not_saved,
                core.uncounted_status(now),
            )
        };
        Ok(BackupStatus {
            keychain_warning,
            settings_not_saved,
            ..status.counted()
        })
    }

    /// The backup routine's state, with the backups in the folder counted once the journal is
    /// released.
    pub fn backup_status(&self, now: DateTime<Utc>) -> BackupStatus {
        let status = self.lock().uncounted_status(now);
        status.counted()
    }

    /// Backs up now, whatever the daily schedule says.
    ///
    /// The journal is held only to take the snapshot and to record the result: the backup is
    /// published without it, while other backups wait. The time is read from `clock` once no
    /// other backup is being published, so a backup that waited for another one is dated, and
    /// counts for the journal date, when it starts.
    pub fn backup_now(
        &self,
        clock: impl FnOnce() -> DateTime<Utc>,
    ) -> Result<BackupStatus, CommandError> {
        let status = {
            let _publishing = self.backup();
            let now = clock();
            let pending = self.lock().start_backup(now)?;
            let published = pending.publish(now);
            self.lock().finish_backup(pending, published, now)?
        };
        Ok(status.counted())
    }

    /// Runs the daily backup when none succeeded today (D-007), holding the journal only as
    /// [`Self::backup_now`] does. A missing folder or passphrase and a failed attempt are
    /// reported in the status, not as errors. While the stored display preferences cannot be
    /// read, today's date follows the defaults (D-016).
    ///
    /// After a failed attempt, the next automatic attempts wait [`AUTOMATIC_RETRY_DELAY`]
    /// unless the folder or the passphrase changes, so a folder that keeps failing does not cost
    /// a snapshot and two key derivations each time the app is focused. The status stays
    /// `failed` with the last error meanwhile.
    pub fn run_daily_backup(
        &self,
        clock: impl FnOnce() -> DateTime<Utc>,
    ) -> Result<BackupStatus, CommandError> {
        let status = {
            let _publishing = self.backup();
            let now = clock();
            let pending = self.lock().start_daily_backup(now)?;
            match pending {
                Some(pending) => {
                    let published = pending.publish(now);
                    self.lock().finish_daily_backup(pending, published, now)
                }
                None => self.lock().uncounted_status(now),
            }
        };
        Ok(status.counted())
    }

    /// Validated backups registered in the chosen folder, newest first, read without holding
    /// the journal.
    pub fn list_backups(&self) -> Result<Vec<BackupRecord>, CommandError> {
        let folder = self.lock().backup_folder();
        listed(folder.as_deref())
    }
}

/// A backup status whose backups are still to be counted ([`Self::counted`]), which reads the
/// backup folder, so the caller releases the journal first.
pub(super) struct UncountedStatus {
    status: BackupStatus,
    folder: Option<PathBuf>,
}

impl UncountedStatus {
    /// Counts the validated backups in the folder. A folder that cannot be listed counts none.
    fn counted(mut self) -> BackupStatus {
        self.status.backup_count = listed(self.folder.as_deref()).map_or(0, |all| all.len());
        self.status
    }
}

/// The validated backups of `folder`, newest first; none without a folder. The folder may be on
/// a drive that is slow to answer, so callers hold no lock.
fn listed(folder: Option<&Path>) -> Result<Vec<BackupRecord>, CommandError> {
    let Some(folder) = folder else {
        return Ok(Vec::new());
    };
    reach_backup_folder();
    Ok(list_backups(folder)?)
}

/// A backup whose snapshot was taken while holding the journal, to be published without it.
struct PendingBackup {
    snapshot: BackupSnapshot,
    folder: PathBuf,
    passphrase: Zeroizing<String>,
    /// The journal date the backup counts for.
    date: String,
    /// [`Core::secret_generation`] when the snapshot was taken.
    generation: u64,
}

impl PendingBackup {
    /// Encrypts, writes, verifies and registers the snapshot in the folder. Callers hold only
    /// the backup lock, since the folder may be slow to answer.
    fn publish(&self, now: DateTime<Utc>) -> Result<BackupInfo, Error> {
        reach_backup_folder();
        self.snapshot
            .publish(&self.folder, &self.passphrase, now.timestamp())
    }

    /// Whether the session still uses the folder and the passphrase of this backup, so its
    /// result describes the current settings.
    fn is_current(&self, core: &Core) -> bool {
        core.plan.folder.as_ref() == Some(&self.folder) && core.secret_generation == self.generation
    }
}

/// Marks an access to the backup folder made without holding the journal, where a slow or
/// unresponsive drive can keep the caller waiting. Tests pause there; otherwise this does
/// nothing.
fn reach_backup_folder() {
    #[cfg(test)]
    drive::reached();
}

/// Lets a test hold the backup folder accesses of an operation on its thread, as a stalled drive
/// would.
#[cfg(test)]
pub(super) mod drive {
    use std::cell::RefCell;

    thread_local! {
        static OBSERVER: RefCell<Option<Box<dyn FnMut()>>> = const { RefCell::new(None) };
    }

    /// Runs `operation` on this thread, calling `observer` before each access to the backup
    /// folder that it makes without holding the journal.
    pub fn observe<T>(observer: impl FnMut() + 'static, operation: impl FnOnce() -> T) -> T {
        OBSERVER.with_borrow_mut(|current| *current = Some(Box::new(observer)));
        let result = operation();
        OBSERVER.with_borrow_mut(|current| *current = None);
        result
    }

    pub(super) fn reached() {
        OBSERVER.with_borrow_mut(|observer| {
            if let Some(observer) = observer {
                observer();
            }
        });
    }
}

impl Core {
    /// The backup status, except the backups in the folder, which [`UncountedStatus::counted`]
    /// counts once the journal is released.
    pub(super) fn uncounted_status(&self, now: DateTime<Utc>) -> UncountedStatus {
        let folder = self.plan.folder.as_deref();
        let today = self.journal_today(now);
        let status = BackupStatus {
            state: backup_state(
                self.plan_unreadable,
                folder.is_some(),
                self.plan.last_success_date.as_deref(),
                today.as_deref(),
                self.passphrase.is_some(),
                self.last_error.is_some(),
            ),
            folder_name: folder.map(display_name),
            folder_path: folder.map(|folder| folder.display().to_string()),
            passphrase_available: self.passphrase.is_some(),
            remembered: self.plan.remember,
            keychain_pending: self.launch_read == Some(self.secret_generation),
            keychain_warning: None,
            settings_not_saved: false,
            last_success_date: self.plan.last_success_date.clone(),
            last_success_at: self.plan.last_success_at,
            last_error: self.last_error.clone(),
            retention_warning: self.plan.retention_warning,
            backup_count: 0,
        };
        UncountedStatus {
            status,
            folder: self.plan.folder.clone(),
        }
    }

    /// The chosen backup folder, where the restore dialog starts and whose backups are listed.
    pub fn backup_folder(&self) -> Option<PathBuf> {
        self.plan.folder.clone()
    }

    /// Uses `folder` for future backups. Choosing another folder forgets the results that
    /// described the previous one, so the new folder receives its own backup today. Choosing a
    /// folder also replaces stored backup settings that could not be read.
    pub(super) fn set_backup_folder(
        &mut self,
        folder: PathBuf,
        now: DateTime<Utc>,
    ) -> Result<UncountedStatus, CommandError> {
        if self.plan_unreadable || self.plan.folder.as_ref() != Some(&folder) {
            let previous = self.plan.clone();
            self.plan.folder = Some(folder);
            self.plan.last_success_date = None;
            self.plan.last_success_at = None;
            self.plan.retention_warning = false;
            let unreadable = std::mem::replace(&mut self.plan_unreadable, false);
            if let Err(error) = self.persist_plan() {
                self.plan = previous;
                self.plan_unreadable = unreadable;
                return Err(error);
            }
            self.last_error = None;
            self.automatic_failure_at = None;
        }
        Ok(self.uncounted_status(now))
    }

    /// Takes the snapshot of an explicit backup into the chosen folder, with the session
    /// passphrase. A snapshot that cannot be taken is the backup's failure.
    fn start_backup(&mut self, now: DateTime<Utc>) -> Result<PendingBackup, CommandError> {
        let journal = self.journal()?;
        let (folder, passphrase) = self.backup_target()?;
        let folder = folder.to_path_buf();
        let passphrase = Zeroizing::new(passphrase.to_owned());
        // Display preferences that cannot be read never stop a backup (D-016): the journal date
        // follows the defaults that the interface shows meanwhile.
        let date = journal
            .preferences()
            .unwrap_or_default()
            .journal_date(now)?;
        match journal.backup_snapshot() {
            Ok(snapshot) => Ok(PendingBackup {
                snapshot,
                folder,
                passphrase,
                date,
                generation: self.secret_generation,
            }),
            Err(error) => Err(self.backup_failed(error)),
        }
    }

    /// Records the outcome of an explicit backup and returns it. A backup whose folder or
    /// passphrase changed while it was published describes settings no longer in use: its
    /// outcome is returned without being recorded.
    fn finish_backup(
        &mut self,
        pending: PendingBackup,
        published: Result<BackupInfo, Error>,
        now: DateTime<Utc>,
    ) -> Result<UncountedStatus, CommandError> {
        let current = pending.is_current(self);
        match published {
            Ok(saved) => {
                if current {
                    self.record_success(pending.date, saved.created_at, saved.retention_warning);
                }
                Ok(self.uncounted_status(now))
            }
            Err(error) if current => Err(self.backup_failed(error)),
            Err(error) => Err(error.into()),
        }
    }

    /// The backup folder and the session passphrase, or the error that asks for the first one
    /// missing.
    pub(super) fn backup_target(&self) -> Result<(&Path, &str), CommandError> {
        let folder = self
            .plan
            .folder
            .as_deref()
            .ok_or_else(CommandError::needs_folder)?;
        let passphrase = self
            .passphrase
            .as_deref()
            .ok_or_else(CommandError::needs_passphrase)?;
        Ok((folder, passphrase))
    }

    /// Keeps the error of a failed backup for the status, and returns it.
    pub(super) fn backup_failed(&mut self, error: Error) -> CommandError {
        let error = CommandError::from(error);
        self.last_error = Some(error.clone());
        error
    }

    /// Takes the snapshot of the daily backup when one is due and can be made: none succeeded on
    /// today's journal date, automatic attempts are not paused, and a folder and the passphrase
    /// are available. Otherwise there is nothing to publish.
    fn start_daily_backup(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<Option<PendingBackup>, CommandError> {
        let journal = self.journal()?;
        let preferences = journal.preferences().unwrap_or_default();
        if self.automatic_retry_paused(now) {
            return Ok(None);
        }
        let date = match preferences.journal_date(now) {
            Ok(date) => date,
            Err(error) => {
                self.daily_backup_failed(error, now);
                return Ok(None);
            }
        };
        if self.plan.last_success_date.as_ref() == Some(&date) {
            return Ok(None);
        }
        let (Some(folder), Some(passphrase)) = (self.plan.folder.clone(), self.passphrase.clone())
        else {
            return Ok(None);
        };
        match self.journal()?.backup_snapshot() {
            Ok(snapshot) => Ok(Some(PendingBackup {
                snapshot,
                folder,
                passphrase,
                date,
                generation: self.secret_generation,
            })),
            Err(error) => {
                self.daily_backup_failed(error, now);
                Ok(None)
            }
        }
    }

    /// Records the outcome of a daily backup, unless its folder or passphrase changed while it
    /// was published.
    fn finish_daily_backup(
        &mut self,
        pending: PendingBackup,
        published: Result<BackupInfo, Error>,
        now: DateTime<Utc>,
    ) -> UncountedStatus {
        let current = pending.is_current(self);
        match published {
            Ok(saved) if current => {
                self.record_success(pending.date, saved.created_at, saved.retention_warning);
            }
            Ok(_) => {}
            Err(error) if current => self.daily_backup_failed(error, now),
            Err(error) => diagnostics::record("daily backup", error.code()),
        }
        self.uncounted_status(now)
    }

    /// A daily backup failed: the status shows the error, and automatic attempts pause.
    fn daily_backup_failed(&mut self, error: Error, now: DateTime<Utc>) {
        diagnostics::record("daily backup", error.code());
        self.last_error = Some(error.into());
        self.automatic_failure_at = Some(now);
    }

    /// Keeps `passphrase` for the session after Keychain stored or deleted the item with the
    /// outcome `keychain`.
    ///
    /// After a Keychain failure the passphrase still works for this session and is recorded as
    /// not remembered, so the next launch never reads an outdated item. The error is a backup
    /// plan that could not be stored: the session keeps the change all the same, and the next
    /// launch follows the plan stored before.
    pub(super) fn adopt_passphrase(
        &mut self,
        passphrase: Zeroizing<String>,
        remember: bool,
        keychain: Result<(), KeychainError>,
    ) -> Result<(), CommandError> {
        if keychain.is_err() {
            diagnostics::record(
                if remember {
                    "remember passphrase"
                } else {
                    "forget passphrase"
                },
                "keychain",
            );
        }
        self.passphrase = Some(passphrase);
        self.last_error = None;
        self.plan.remember = remember && keychain.is_ok();
        self.secrets_changed();
        self.persist_plan()
    }

    /// Records that Keychain now remembers the session passphrase, when `stored` succeeded. The
    /// error is a backup plan that could not be stored; the session keeps the change all the same.
    pub(super) fn remember_session_passphrase(
        &mut self,
        stored: Result<(), KeychainError>,
    ) -> Result<(), CommandError> {
        if stored.is_err() {
            diagnostics::record("remember passphrase", "keychain");
            return Ok(());
        }
        self.plan.remember = true;
        self.secrets_changed();
        self.persist_plan()
    }

    /// Forgets the session passphrase after Keychain deleted the item with the outcome `deleted`.
    /// The error is a backup plan that could not be stored; the session forgets it all the same.
    fn forget_passphrase(
        &mut self,
        deleted: Result<(), KeychainError>,
    ) -> Result<(), CommandError> {
        self.passphrase = None;
        if deleted.is_err() {
            diagnostics::record("forget passphrase", "keychain");
        }
        self.plan.remember = false;
        self.secrets_changed();
        self.persist_plan()
    }

    /// The passphrase or the Keychain choice changed: an earlier Keychain read is outdated, and
    /// automatic backups may try again at once.
    fn secrets_changed(&mut self) {
        self.secret_generation = self.secret_generation.wrapping_add(1);
        self.automatic_failure_at = None;
    }

    /// Whether automatic attempts still wait after the last failed daily backup. A clock set
    /// back before that failure does not extend the wait.
    fn automatic_retry_paused(&self, now: DateTime<Utc>) -> bool {
        self.last_error.is_some()
            && self.automatic_failure_at.is_some_and(|failed| {
                failed <= now
                    && failed
                        .checked_add_signed(AUTOMATIC_RETRY_DELAY)
                        .is_some_and(|until| now < until)
            })
    }

    fn record_success(&mut self, date: String, created_at: i64, retention_warning: bool) {
        self.plan.last_success_date = Some(date);
        self.plan.last_success_at = Some(created_at);
        self.plan.retention_warning = retention_warning;
        self.succeeded();
    }

    /// A backup recorded in the plan succeeded: the last failure is over, and the plan is stored.
    fn succeeded(&mut self) {
        self.last_error = None;
        self.automatic_failure_at = None;
        // The backup is complete; if the plan cannot be stored, the next launch backs up again.
        let _ = self.persist_plan();
    }

    /// Today's journal date, from the stored preferences when the journal is open and they can
    /// be read, otherwise from the defaults.
    fn journal_today(&self, now: DateTime<Utc>) -> Option<String> {
        self.journal
            .as_ref()
            .and_then(|journal| journal.preferences().ok())
            .unwrap_or_default()
            .journal_date(now)
            .ok()
    }
}

/// The last part of `path` as the interface shows it, or the whole path when it has none.
pub(super) fn display_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::{BackupState, KeychainWarning, backup_state};

    const TODAY: Option<&str> = Some("2026-11-22");
    const YESTERDAY: Option<&str> = Some("2026-11-21");

    #[test]
    fn unreadable_settings_come_first() {
        assert_eq!(
            backup_state(true, true, TODAY, TODAY, true, true),
            BackupState::SettingsUnreadable
        );
        assert_eq!(
            backup_state(true, false, None, TODAY, false, false),
            BackupState::SettingsUnreadable
        );
    }

    #[test]
    fn a_missing_folder_comes_next() {
        assert_eq!(
            backup_state(false, false, TODAY, TODAY, true, true),
            BackupState::NeedsFolder
        );
    }

    #[test]
    fn todays_success_outranks_a_missing_passphrase_or_an_old_error() {
        assert_eq!(
            backup_state(false, true, TODAY, TODAY, false, true),
            BackupState::UpToDate
        );
    }

    #[test]
    fn a_due_backup_asks_for_the_passphrase_before_reporting_a_failure() {
        assert_eq!(
            backup_state(false, true, YESTERDAY, TODAY, false, true),
            BackupState::NeedsPassphrase
        );
        assert_eq!(
            backup_state(false, true, YESTERDAY, TODAY, true, true),
            BackupState::Failed
        );
        assert_eq!(
            backup_state(false, true, None, TODAY, true, false),
            BackupState::Due
        );
    }

    #[test]
    fn an_unknown_today_is_never_up_to_date() {
        assert_eq!(
            backup_state(false, true, None, None, true, false),
            BackupState::Due
        );
        assert_eq!(
            backup_state(false, true, TODAY, None, true, false),
            BackupState::Due
        );
    }

    #[test]
    fn states_serialise_with_the_renderer_names() {
        let names: Vec<_> = [
            BackupState::SettingsUnreadable,
            BackupState::NeedsFolder,
            BackupState::NeedsPassphrase,
            BackupState::Due,
            BackupState::UpToDate,
            BackupState::Failed,
        ]
        .iter()
        .map(|state| serde_json::to_value(state).ok())
        .collect();
        let expected: Vec<_> = [
            "settingsUnreadable",
            "needsFolder",
            "needsPassphrase",
            "due",
            "upToDate",
            "failed",
        ]
        .iter()
        .map(|name| Some(serde_json::Value::from(*name)))
        .collect();
        assert_eq!(names, expected);
        // Every state is one the renderer's BackupState union knows.
        let types = include_str!("../../../../../packages/journal-contracts/src/types.ts");
        let state_union = types
            .split("export type BackupState")
            .nth(1)
            .and_then(|declaration| declaration.split(';').next())
            .unwrap_or_default();
        for name in expected.iter().flatten().filter_map(|name| name.as_str()) {
            assert!(state_union.contains(&format!("'{name}'")), "{name}");
        }
    }

    #[test]
    fn keychain_warnings_serialise_with_the_renderer_names() {
        let types = include_str!("../../../../../packages/journal-contracts/src/types.ts");
        let warning_union = types
            .split("export type KeychainWarning")
            .nth(1)
            .and_then(|declaration| declaration.split(';').next())
            .unwrap_or_default();
        for (warning, name) in [
            (KeychainWarning::NotRemembered, "notRemembered"),
            (KeychainWarning::NotReplaced, "notReplaced"),
            (KeychainWarning::NotRemoved, "notRemoved"),
        ] {
            assert_eq!(
                serde_json::to_value(warning).ok(),
                Some(serde_json::Value::from(name))
            );
            assert!(warning_union.contains(&format!("'{name}'")), "{name}");
        }
    }
}
