//! The native application state behind every command.
//!
//! [`Core`] owns the journal connection, the startup outcome and the device-local backup state.
//! It knows nothing about Tauri or Keychain, so its behaviour is tested with temporary folders,
//! synthetic journals and an in-memory secret store. [`AppState`] guards it with one lock: a
//! command that needs the journal waits while a restore or a migration holds it, including the
//! backup that protects the journal first, and while a backup takes its snapshot.
//!
//! Other work that waits on something outside the app never holds that lock. A Keychain
//! operation can wait for the person to answer a macOS prompt, and the backup folder may be on a
//! slow drive or a share that stops answering: checking a chosen folder, publishing a backup in
//! it and counting or listing its backups run without the journal. Journal commands, saves
//! included, keep working meanwhile. Backups wait for each other on a separate lock instead.

mod backup;
mod restore;
#[cfg(test)]
mod tests;

pub use backup::BackupStatus;
pub use restore::{PickedBackup, RestoreOutcome, RestoreSource};

use crate::{
    diagnostics,
    error::CommandError,
    keychain::{KeychainError, SecretStore},
    paths::{self, DataPaths},
};
use chrono::{DateTime, Utc};
use journal_core::{
    BackupPlan, Entry, Error, Journal, Preferences, TrashItem, erase_journal_files, schema_version,
    validate_passphrase,
};
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError, TryLockError},
};
use zeroize::Zeroizing;

/// Text the person types to confirm erasing every application-managed file.
pub const ERASE_CONFIRMATION: &str = "ERASE";
/// Shown when the journal could not be opened for a reason other than its version or damage.
const OPEN_FAILED: &str = "The journal could not be opened. It has not been changed.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupState {
    Ready,
    NeedsMigration,
    Unsupported,
    Failed,
}

/// Whether the journal is open, as `StartupStatus` in `apps/desktop/src/api/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupStatus {
    pub state: StartupState,
    /// Schema version of an existing journal that needs a protected upgrade.
    pub from_version: Option<u32>,
    /// English explanation for the states that need one.
    pub message: Option<String>,
    /// Display-only path of the application data folder.
    pub data_location: String,
}

/// Waits for `lock`. A panic elsewhere never makes the journal unreachable.
fn recover<T: ?Sized>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The managed state: [`Core`] behind the lock every command takes, and the secret store.
///
/// Locks are taken in the order `launch`, `secrets`, `backup`, `core`, and a lock is never
/// requested while a later one in that order is held. Keychain is never used while `core` is
/// held, and the backup folder is never used while `core` is held.
pub struct AppState {
    /// Held by the launch while its startup outcome can still change, so the startup status is
    /// never reported before it is final.
    launch: Mutex<()>,
    /// Held through each change to the Keychain item and the session change that follows it,
    /// so they reach Keychain and the session in the same order, without holding the journal.
    /// The launch reads Keychain without it, so a prompt nobody answers holds up no change, and
    /// takes it only to use what it read: a change under way finishes first, and a read that a
    /// change overtook is then discarded (see [`Core::adopt_remembered`]).
    secrets: Mutex<()>,
    /// The Keychain store.
    keychain: Box<dyn SecretStore>,
    /// Held by every operation that publishes a backup, from its snapshot until its result is
    /// recorded, so two backups never write in a backup folder and its registry at once.
    backup: Mutex<()>,
    core: Mutex<Core>,
}

/// What the launch still has to do once the journal is open.
pub struct PendingLaunch<'a> {
    /// Held until the startup outcome is final.
    _unsettled: Option<MutexGuard<'a, ()>>,
    /// The passphrase generation seen at launch, when a remembered passphrase must be read.
    keychain_read: Option<u64>,
}

impl AppState {
    pub fn new(paths: DataPaths, keychain: Box<dyn SecretStore>) -> Self {
        Self {
            launch: Mutex::new(()),
            secrets: Mutex::new(()),
            keychain,
            backup: Mutex::new(()),
            core: Mutex::new(Core::new(paths)),
        }
    }

    /// Waits for the journal and the session state.
    pub fn lock(&self) -> MutexGuard<'_, Core> {
        recover(&self.core)
    }

    /// Waits for any other change to the Keychain item and the session passphrase.
    fn secrets(&self) -> MutexGuard<'_, ()> {
        recover(&self.secrets)
    }

    /// Waits until no other backup is being published.
    fn backup(&self) -> MutexGuard<'_, ()> {
        recover(&self.backup)
    }

    /// Prepares the session: [`Self::open_at_launch`], then [`Self::finish_launch`].
    #[cfg(test)]
    pub fn launch(&self, now: DateTime<Utc>) {
        let pending = self.open_at_launch(now, || {});
        self.finish_launch(pending, now);
    }

    /// Loads the backup plan and opens the journal, holding the state from before `locked` runs
    /// until the journal is open, so no command sees a half-open journal.
    ///
    /// Keychain is not read yet: an older journal that a remembered passphrase could upgrade
    /// waits for [`Self::finish_launch`] before its startup status is reported.
    pub fn open_at_launch(&self, now: DateTime<Utc>, locked: impl FnOnce()) -> PendingLaunch<'_> {
        let launch = recover(&self.launch);
        let mut core = self.lock();
        locked();
        core.open_journal(now);
        let keychain_read = core.plan.remember.then_some(core.secret_generation);
        core.launch_read = keychain_read;
        let unsettled =
            keychain_read.is_some() && core.startup.state == StartupState::NeedsMigration;
        PendingLaunch {
            _unsettled: unsettled.then_some(launch),
            keychain_read,
        }
    }

    /// Reads a remembered passphrase from Keychain without holding the journal, so writing goes
    /// on while a Keychain prompt waits for an answer. Then an older journal can be upgraded
    /// with it, if its encrypted pre-migration backup can be made.
    ///
    /// The read does not wait for `secrets` either, so entering or forgetting a passphrase
    /// meanwhile never waits for that prompt. Using what it read does: a change still under way,
    /// such as a protected upgrade storing a new passphrase, finishes first, and the newer
    /// choice then wins over the read. So the launch never upgrades the journal with a
    /// passphrase that such a change replaced.
    pub fn finish_launch(&self, pending: PendingLaunch<'_>, now: DateTime<Utc>) {
        if let Some(generation) = pending.keychain_read {
            let remembered = self.keychain.read();
            let _changing = self.secrets();
            // Only a journal that is not open can be upgraded with what was read, after a
            // backup that waits for any other one. An open journal takes the passphrase without
            // waiting for a backup being published, which its drive may hold up.
            let unopened = self.lock().journal.is_none();
            let _publishing = unopened.then(|| self.backup());
            self.lock().adopt_remembered(generation, remembered, now);
        }
    }

    /// The startup outcome, once the launch has decided it.
    pub fn startup_status(&self) -> StartupStatus {
        let _launch = recover(&self.launch);
        self.lock().startup_status()
    }

    /// Opens the journal again after a failed or unsupported start; the cause, such as another
    /// process holding the file, may have gone. Otherwise the status is returned unchanged.
    pub fn retry_startup(&self, now: DateTime<Utc>) -> StartupStatus {
        let pending = {
            let launch = recover(&self.launch);
            // Opening again can find an older journal, which is upgraded after its backup.
            let _publishing = self.backup();
            let mut core = self.lock();
            if !matches!(
                core.startup.state,
                StartupState::Failed | StartupState::Unsupported
            ) {
                return core.startup_status();
            }
            core.open_journal(now);
            // A denied owner has only now loaded its plan. Rejoin normal credential adoption,
            // but leave an earlier launch read in charge when its prompt is still unanswered.
            let keychain_read =
                (core.plan.remember && core.passphrase.is_none() && core.launch_read.is_none())
                    .then_some(core.secret_generation);
            if keychain_read.is_some() {
                core.launch_read = keychain_read;
            }
            let unsettled =
                keychain_read.is_some() && core.startup.state == StartupState::NeedsMigration;
            PendingLaunch {
                _unsettled: unsettled.then_some(launch),
                keychain_read,
            }
        };
        // Neither the journal nor backup-publication lock is held during a Keychain prompt.
        self.finish_launch(pending, now);
        self.startup_status()
    }

    /// Replaces the journal with a validated backup ([`Core::restore_backup`]) once no other
    /// backup is being published, since a safety backup may be published first. The time is
    /// read from `clock` then, so the safety backup and the trash purge use the time the
    /// restore starts.
    pub fn restore_backup(
        &self,
        source: RestoreSource,
        passphrase: &str,
        without_safety_backup: bool,
        clock: impl FnOnce() -> DateTime<Utc>,
    ) -> Result<RestoreOutcome, CommandError> {
        let _publishing = self.backup();
        let now = clock();
        self.lock()
            .restore_backup(source, passphrase, without_safety_backup, now)
    }

    /// Upgrades an older journal after its encrypted pre-migration backup (D-005, D-006).
    ///
    /// Needs a chosen backup folder and a passphrase: a new one, which is validated, kept for
    /// the session and remembered in Keychain when asked, or `None` for the passphrase already
    /// in the session. Using the session passphrase never removes a remembered one; it is
    /// remembered when asked. Any failure leaves the journal at its earlier version.
    pub fn migrate_journal(
        &self,
        passphrase: Option<Zeroizing<String>>,
        remember: bool,
        now: DateTime<Utc>,
    ) -> Result<StartupStatus, CommandError> {
        self.lock().require_data_owner()?;
        let _changing = self.secrets();
        let session_to_remember = {
            let core = self.lock();
            if core.startup.state != StartupState::NeedsMigration {
                return Ok(core.startup_status());
            }
            if core.plan.folder.is_none() {
                return Err(CommandError::needs_folder());
            }
            match &passphrase {
                Some(new) => {
                    validate_passphrase(new)?;
                    None
                }
                None => {
                    let session = core
                        .passphrase
                        .clone()
                        .ok_or_else(CommandError::needs_passphrase)?;
                    (remember && !core.plan.remember).then_some(session)
                }
            }
        };
        // Keychain changes happen without holding the journal.
        let keychain = match (&passphrase, &session_to_remember) {
            (Some(new), _) if remember => self.keychain.store(new),
            (Some(_), _) => self.keychain.delete(),
            (None, Some(session)) => self.keychain.store(session),
            (None, None) => Ok(()),
        };
        // The pre-migration backup waits for any other backup being published.
        let _publishing = self.backup();
        let mut core = self.lock();
        // A Keychain failure is recorded and shown by the backup status, and backup settings
        // that cannot be stored are recorded in diagnostics. Neither blocks the upgrade, which
        // uses the passphrase the session now holds.
        let _ = match passphrase {
            Some(new) => core.adopt_passphrase(new, remember, keychain),
            None if session_to_remember.is_some() => core.remember_session_passphrase(keychain),
            None => Ok(()),
        };
        core.migrate(now)
    }

    /// Erases every application-managed file and secret, then opens a fresh journal.
    ///
    /// Removes the journal and its SQLite companions, journals kept aside by a restore and the
    /// marker of an interrupted one, the backup plan, leftover temporary files and the Keychain
    /// item, and forgets the session passphrase. Backups in the chosen folder are never touched.
    /// When a step fails, the others still run, and the first failure, in the order journal
    /// files, backup plan, Keychain, is reported after the journal is reopened: a Keychain error
    /// therefore means the journal and the backup settings were erased.
    pub fn erase_app_data(
        &self,
        confirmation: &str,
        now: DateTime<Utc>,
    ) -> Result<StartupStatus, CommandError> {
        if confirmation != ERASE_CONFIRMATION {
            return Err(CommandError::confirmation());
        }
        self.lock().require_data_owner()?;
        let _changing = self.secrets();
        let keychain = self.keychain.delete();
        self.lock().erase(keychain, now)
    }

    /// Closes the journal at exit unless an operation still holds it.
    pub fn close_if_idle(&self) {
        let mut core = match self.core.try_lock() {
            Ok(core) => core,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        core.journal = None;
    }
}

/// The journal, its startup outcome and the backup state of this Mac.
pub struct Core {
    paths: DataPaths,
    journal: Option<Journal>,
    // Dropped after the journal connection, and retained across restore/erase.
    data_owner: Option<File>,
    startup: StartupStatus,
    /// Device-local backup settings, stored in `backup-plan.json`.
    plan: BackupPlan,
    /// `backup-plan.json` exists but could not be read. The file is kept, and the plan is not
    /// stored, until the person chooses a backup folder again.
    plan_unreadable: bool,
    /// The backup passphrase for this session, typed or read from Keychain.
    passphrase: Option<Zeroizing<String>>,
    /// Changes whenever the session passphrase or the Keychain choice changes, so a Keychain
    /// read that started earlier never replaces a newer choice, and the result of a backup made
    /// with an earlier passphrase is not recorded as the current one's.
    secret_generation: u64,
    /// The generation of the remembered passphrase's read started at launch, until it returns.
    launch_read: Option<u64>,
    /// The last failed backup attempt since the last success.
    last_error: Option<CommandError>,
    /// When the last automatic daily backup failed; automatic attempts pause after it.
    automatic_failure_at: Option<DateTime<Utc>>,
    /// The backup file chosen in the native open dialog. The renderer never sends paths.
    picked: Option<PathBuf>,
}

impl Core {
    pub fn new(paths: DataPaths) -> Self {
        let startup = open_failed(&paths);
        Self {
            paths,
            journal: None,
            data_owner: None,
            startup,
            plan: BackupPlan::default(),
            plan_unreadable: false,
            passphrase: None,
            secret_generation: 0,
            launch_read: None,
            last_error: None,
            automatic_failure_at: None,
            picked: None,
        }
    }

    pub fn startup_status(&self) -> StartupStatus {
        self.startup.clone()
    }

    /// The current civil date in the journal's time zone. While the stored display preferences
    /// cannot be read, it follows the default time zone, as the interface does (D-016).
    pub fn today(&self, now: DateTime<Utc>) -> Result<String, CommandError> {
        Ok(self
            .journal()?
            .preferences()
            .unwrap_or_default()
            .journal_date(now)?)
    }

    pub fn preferences(&self) -> Result<Preferences, CommandError> {
        Ok(self.journal()?.preferences()?)
    }

    /// Validates and stores the preferences sent by the renderer, returning what was stored.
    pub fn set_preferences(&self, value: Value) -> Result<Preferences, CommandError> {
        let journal = self.journal()?;
        let preferences: Preferences =
            serde_json::from_value(value).map_err(|_| Error::Document)?;
        journal.set_preferences(&preferences)?;
        Ok(journal.preferences()?)
    }

    pub fn entries_on(&self, date: &str) -> Result<Vec<Entry>, CommandError> {
        Ok(self.journal()?.entries_on(date)?)
    }

    pub fn list_entries(&self) -> Result<Vec<Entry>, CommandError> {
        Ok(self.journal()?.list()?)
    }

    /// Saves the whole aggregate and returns it at its acknowledged revision.
    pub fn save_entry(&self, value: Value) -> Result<Entry, CommandError> {
        let journal = self.journal()?;
        Ok(journal.save(parse_entry(value)?)?)
    }

    pub fn trash_entry(
        &self,
        id: &str,
        revision: u32,
        now: DateTime<Utc>,
    ) -> Result<(), CommandError> {
        Ok(self.journal()?.trash(id, revision, now.timestamp())?)
    }

    pub fn list_trash(&self) -> Result<Vec<TrashItem>, CommandError> {
        Ok(self.journal()?.trash_items()?)
    }

    /// Returns a trashed entry to its slot. Trash whose 30 days have passed at `now` is gone,
    /// even before a purge removes it (D-003).
    pub fn restore_entry(&self, id: &str, now: DateTime<Utc>) -> Result<Entry, CommandError> {
        Ok(self.journal()?.restore(id, now.timestamp())?)
    }

    pub fn delete_entry_permanently(&self, id: &str) -> Result<(), CommandError> {
        Ok(self.journal()?.permanently_delete(id)?)
    }

    pub fn purge_expired_trash(&self, now: DateTime<Utc>) -> Result<(), CommandError> {
        Ok(self.journal()?.purge_expired(now.timestamp())?)
    }

    /// Reads the backup plan. An unreadable file is kept until the person chooses a backup
    /// folder again, and is reported rather than silently replaced by an empty plan.
    fn load_plan(&mut self) {
        match BackupPlan::load(&self.paths.plan) {
            Ok(plan) => {
                self.plan = plan;
                self.plan_unreadable = false;
            }
            Err(error) => {
                diagnostics::record("load backup plan", error.code());
                self.plan = BackupPlan::default();
                self.plan_unreadable = true;
            }
        }
    }

    /// Uses the passphrase read from Keychain at launch, unless the passphrase or the Keychain
    /// choice changed since `generation`, then upgrades an older journal that waited for it.
    fn adopt_remembered(
        &mut self,
        generation: u64,
        remembered: Result<Option<Zeroizing<String>>, KeychainError>,
        now: DateTime<Utc>,
    ) {
        self.launch_read = None;
        if generation == self.secret_generation {
            match remembered {
                Ok(Some(passphrase)) => {
                    self.passphrase = Some(passphrase);
                    self.automatic_failure_at = None;
                }
                // Nothing is stored any more, for example after removal in Keychain Access.
                Ok(None) => self.plan.remember = false,
                // The passphrase is simply unavailable: backups wait for it, writing does not.
                Err(_) => diagnostics::record("read keychain", "keychain"),
            }
        }
        if self.startup.state == StartupState::NeedsMigration && self.journal.is_none() {
            self.startup = self.migrate_at_launch(now);
            self.purge_after_opening(now);
        }
    }

    /// Runs the protected upgrade with the folder and passphrase of this session.
    fn migrate(&mut self, now: DateTime<Utc>) -> Result<StartupStatus, CommandError> {
        self.require_data_owner()?;
        let (folder, passphrase) = self.backup_target()?;
        let journal =
            Journal::migrate_with_backup(&self.paths.journal, folder, passphrase, now.timestamp())?;
        self.journal = Some(journal);
        self.startup = self.status(StartupState::Ready, None, None);
        self.purge_after_opening(now);
        Ok(self.startup.clone())
    }

    /// The erasure itself, after the Keychain item was deleted with the outcome `keychain`.
    fn erase(
        &mut self,
        keychain: Result<(), KeychainError>,
        now: DateTime<Utc>,
    ) -> Result<StartupStatus, CommandError> {
        self.require_data_owner()?;
        // The connection must be closed before its files are removed.
        self.journal = None;
        let mut failure = None;
        // The marker of an interrupted restore goes first: it would otherwise move a journal
        // kept aside back into place at the next launch.
        if remove_if_present(&self.paths.restore_marker).is_err() {
            diagnostics::record("erase restore marker", Error::Storage.code());
            failure.get_or_insert(CommandError::from(Error::Storage));
        }
        if let Err(error) = erase_journal_files(&self.paths.journal) {
            diagnostics::record("erase journal", error.code());
            failure.get_or_insert(CommandError::from(error));
        }
        if paths::remove_set_aside_journals(&self.paths.journal).is_err() {
            diagnostics::record("erase set-aside journal", Error::Storage.code());
            failure.get_or_insert(CommandError::from(Error::Storage));
        }
        if remove_if_present(&self.paths.plan).is_err() {
            diagnostics::record("erase backup plan", Error::Storage.code());
            failure.get_or_insert(CommandError::from(Error::Storage));
        }
        if keychain.is_err() {
            diagnostics::record("erase keychain item", "keychain");
            failure.get_or_insert(CommandError::keychain());
        }
        self.plan = BackupPlan::default();
        self.plan_unreadable = false;
        self.passphrase = None;
        self.secret_generation = self.secret_generation.wrapping_add(1);
        self.last_error = None;
        self.automatic_failure_at = None;
        self.picked = None;
        self.open_journal(now);
        match failure {
            Some(error) => Err(error),
            None => Ok(self.startup.clone()),
        }
    }

    pub(crate) fn journal(&self) -> Result<&Journal, CommandError> {
        self.journal.as_ref().ok_or_else(CommandError::not_ready)
    }

    /// Operations on startup recovery and device-local settings also need ownership:
    /// a failed second launch must not bypass the missing journal connection.
    pub(crate) fn require_data_owner(&self) -> Result<(), CommandError> {
        self.data_owner
            .as_ref()
            .map(|_| ())
            .ok_or_else(CommandError::not_ready)
    }

    fn open_journal(&mut self, now: DateTime<Utc>) {
        self.journal = None;
        if paths::create_private_dir(&self.paths.data_dir).is_err() {
            diagnostics::record("create data folder", Error::Storage.code());
            self.startup = open_failed(&self.paths);
            return;
        }
        if self.data_owner.is_none() {
            match crate::single_instance::lock_data_folder(&self.paths.data_dir) {
                Ok(owner) => {
                    self.data_owner = Some(owner);
                    self.load_plan();
                }
                Err(error) => {
                    diagnostics::record("lock data folder", Error::Storage.code());
                    self.startup = if error.kind() == io::ErrorKind::WouldBlock {
                        self.status(StartupState::Failed, None, Some(
                            "This journal is already open in another copy of Through the Days. Close that copy, then try again.".into()
                        ))
                    } else {
                        open_failed(&self.paths)
                    };
                    return;
                }
            }
        }
        // A restore from the startup screen that stopped while it replaced the journal file is
        // completed or undone first, while the staging file it names is still there. Until that
        // succeeds, no journal is opened, so none is created where one was set aside.
        if paths::settle_replacement(&self.paths).is_err() {
            diagnostics::record("settle interrupted restore", Error::Storage.code());
            self.startup = open_failed(&self.paths);
            return;
        }
        paths::remove_stale_temporaries(&self.paths.data_dir);
        self.startup = match Journal::open(&self.paths.journal) {
            Ok(journal) => {
                self.journal = Some(journal);
                self.status(StartupState::Ready, None, None)
            }
            Err(Error::MigrationRequired) => self.migrate_at_launch(now),
            Err(Error::Unsupported) => self.status(
                StartupState::Unsupported,
                None,
                Some(Error::Unsupported.to_string()),
            ),
            // A damaged header or schema: the file is left as it is, and a backup can replace it.
            Err(Error::Damaged) => {
                diagnostics::record("open journal", Error::Damaged.code());
                self.status(StartupState::Failed, None, Some(Error::Damaged.to_string()))
            }
            Err(error) => {
                diagnostics::record("open journal", error.code());
                open_failed(&self.paths)
            }
        };
        self.purge_after_opening(now);
    }

    /// Upgrades at launch when the folder and passphrase are already known.
    fn migrate_at_launch(&mut self, now: DateTime<Utc>) -> StartupStatus {
        let from_version = schema_version(&self.paths.journal).ok().flatten();
        let (Some(folder), Some(passphrase)) = (&self.plan.folder, &self.passphrase) else {
            return self.status(StartupState::NeedsMigration, from_version, None);
        };
        match Journal::migrate_with_backup(&self.paths.journal, folder, passphrase, now.timestamp())
        {
            Ok(journal) => {
                self.journal = Some(journal);
                self.status(StartupState::Ready, None, None)
            }
            Err(error) => {
                diagnostics::record("migrate journal", error.code());
                self.status(
                    StartupState::NeedsMigration,
                    from_version,
                    Some(error.to_string()),
                )
            }
        }
    }

    /// Removes trash whose 30 days have passed, as soon as the journal opens (D-003).
    fn purge_after_opening(&self, now: DateTime<Utc>) {
        if let Some(journal) = &self.journal
            && let Err(error) = journal.purge_expired(now.timestamp())
        {
            diagnostics::record("purge expired trash", error.code());
        }
    }

    fn status(
        &self,
        state: StartupState,
        from_version: Option<u32>,
        message: Option<String>,
    ) -> StartupStatus {
        StartupStatus {
            state,
            from_version,
            message,
            data_location: self.paths.data_dir.display().to_string(),
        }
    }

    /// Stores the backup plan, reporting a failure to the caller as `storage`: the plan lives
    /// in the data folder on the startup disk, not in the backup folder. While the stored file
    /// is unreadable it is kept as it is: choosing a backup folder writes the plan again.
    fn persist_plan(&self) -> Result<(), CommandError> {
        self.require_data_owner()?;
        if self.plan_unreadable {
            return Ok(());
        }
        self.plan.store(&self.paths.plan).map_err(|error| {
            diagnostics::record("store backup plan", error.code());
            CommandError::from(error)
        })
    }
}

/// Reads an entry sent by the renderer.
///
/// A score that is not a whole number is a score error, like an out-of-range one, rather than a
/// generic argument failure; any other malformed entry is a document error.
fn parse_entry(value: Value) -> Result<Entry, CommandError> {
    const SCORES: [&str; 4] = ["mood", "energy", "pride", "progress"];
    let malformed_score = SCORES.iter().any(|key| match value.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::Number(number)) => number
            .as_i64()
            .is_none_or(|score| i32::try_from(score).is_err()),
        Some(_) => true,
    });
    if malformed_score {
        return Err(Error::Score.into());
    }
    serde_json::from_value(value).map_err(|_| Error::Document.into())
}

/// A start that could not open the journal, which was left unchanged.
fn open_failed(paths: &DataPaths) -> StartupStatus {
    StartupStatus {
        state: StartupState::Failed,
        from_version: None,
        message: Some(OPEN_FAILED.to_owned()),
        data_location: paths.data_dir.display().to_string(),
    }
}

/// Removes the file at `path`; a file that is already gone is not a failure.
fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}
