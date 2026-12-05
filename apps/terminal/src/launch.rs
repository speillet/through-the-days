//! Opening the journal for the terminal: ownership first, and refusal instead of repair.
//!
//! The terminal opens only an existing journal that it can read at the current schema. It never
//! creates a data folder or a journal, upgrades or restores one, or removes leftovers: the
//! desktop app does that. The checks that need no ownership come first and only look at the
//! data folder, so a refusal for a missing journal or an unfinished restore creates nothing,
//! not even the ownership lock file. Everything that reads the journal happens after the
//! folder's exclusive ownership is claimed (desktop-shell, One running copy).

use journal_core::{BackupPlan, Error, Journal, Preferences, schema_version};
use journal_host::{ownership::lock_data_folder, paths::DataPaths};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

/// Why `diary` did not open the journal. A refusal changes nothing in the data folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No interactive terminal to draw on.
    NotInteractive,
    /// The data folder could not be determined or does not exist.
    NoDataFolder,
    /// There is no journal in the data folder yet.
    NoJournal,
    /// A restore from a backup stopped before it finished.
    UnfinishedRestore,
    /// Through the Days or another `diary` holds the data folder.
    AlreadyOpen,
    /// The journal uses an older schema that only the desktop app upgrades, after a backup.
    NeedsUpgrade,
    /// The journal was written by a newer reader, or is not a journal.
    Unsupported,
    /// The journal file cannot be read as a database.
    Damaged,
    /// The data folder or the journal could not be read.
    Unreadable,
}

impl Refusal {
    /// The English explanation shown in place of the journal.
    pub fn message(self) -> &'static str {
        match self {
            Self::NotInteractive => {
                "diary needs an interactive terminal window. Run it directly in Terminal or another terminal app."
            }
            Self::NoDataFolder | Self::NoJournal => {
                "No journal was found. Open Through the Days first to create your journal, then run diary again."
            }
            Self::UnfinishedRestore => {
                "A restore from a backup did not finish. Open Through the Days to complete or undo it, then run diary again."
            }
            Self::AlreadyOpen => {
                "Your journal is already open in Through the Days or diary. Quit the other program, then run diary again."
            }
            Self::NeedsUpgrade => {
                "Your journal needs an upgrade that Through the Days makes after a backup. Open Through the Days first, then run diary again."
            }
            Self::Unsupported => {
                "This journal was saved by a newer version of Through the Days, or is not a Through the Days journal. Use a diary built with your version of the app."
            }
            Self::Damaged => {
                "Your journal cannot be read. Open Through the Days, which can restore it from a backup."
            }
            Self::Unreadable => {
                "Your journal could not be read. Check that the startup disk is available, then try again."
            }
        }
    }
}

/// The open journal, its display preferences, the backup plan and the data folder's
/// ownership. Dropping it closes the journal first, then releases the folder.
pub struct Session {
    journal: Journal,
    preferences: Preferences,
    preferences_unreadable: bool,
    /// The backup plan this Mac shares with Through the Days, or `None` when it could not be
    /// read: then diary makes no backup and never writes the plan.
    backup_plan: Option<BackupPlan>,
    plan_path: PathBuf,
    /// Declared last, so it is dropped after the journal.
    _owner: File,
}

impl Session {
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// The stored display preferences, or the defaults when they cannot be read (D-016).
    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    /// The stored display preferences could not be read; they are never rewritten here.
    pub fn preferences_unreadable(&self) -> bool {
        self.preferences_unreadable
    }

    /// The backup plan as read at launch, or `None` when it could not be read. A missing plan
    /// is the default plan, with no backup folder.
    pub fn backup_plan(&self) -> Option<&BackupPlan> {
        self.backup_plan.as_ref()
    }

    /// Where the backup plan is stored.
    pub fn plan_path(&self) -> &Path {
        &self.plan_path
    }
}

/// Opens the journal in `paths`, or explains why it cannot be opened here.
pub fn open(paths: &DataPaths) -> Result<Session, Refusal> {
    if !fs::metadata(&paths.data_dir).is_ok_and(|metadata| metadata.is_dir()) {
        return Err(Refusal::NoDataFolder);
    }
    if restore_unfinished(paths) {
        return Err(Refusal::UnfinishedRestore);
    }
    match fs::metadata(&paths.journal) {
        Ok(metadata) if metadata.is_dir() => return Err(Refusal::Unsupported),
        Ok(metadata) if metadata.len() == 0 => return Err(Refusal::NoJournal),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(Refusal::NoJournal),
        Err(_) => return Err(Refusal::Unreadable),
    }
    let owner = lock_data_folder(&paths.data_dir).map_err(|error| {
        if error.kind() == io::ErrorKind::WouldBlock {
            Refusal::AlreadyOpen
        } else {
            Refusal::Unreadable
        }
    })?;
    // The folder's owner may have started a restore before it was released.
    if restore_unfinished(paths) {
        return Err(Refusal::UnfinishedRestore);
    }
    // A file that holds no journal would be initialised by `Journal::open`; the terminal never
    // creates a journal.
    if schema_version(&paths.journal)
        .map_err(refusal_for)?
        .is_none()
    {
        return Err(Refusal::NoJournal);
    }
    // Older, newer and damaged journals are detected read-only and refused unchanged.
    let journal = Journal::open(&paths.journal).map_err(refusal_for)?;
    let (preferences, preferences_unreadable) = match journal.preferences() {
        Ok(preferences) => (preferences, false),
        Err(_) => (Preferences::default(), true),
    };
    // Read once the folder is owned, as Through the Days may have been writing it.
    let backup_plan = BackupPlan::load(&paths.plan).ok();
    Ok(Session {
        journal,
        preferences,
        preferences_unreadable,
        backup_plan,
        plan_path: paths.plan.clone(),
        _owner: owner,
    })
}

fn restore_unfinished(paths: &DataPaths) -> bool {
    fs::symlink_metadata(&paths.restore_marker).is_ok()
}

fn refusal_for(error: Error) -> Refusal {
    match error {
        Error::MigrationRequired => Refusal::NeedsUpgrade,
        Error::Unsupported => Refusal::Unsupported,
        Error::Damaged => Refusal::Damaged,
        _ => Refusal::Unreadable,
    }
}
