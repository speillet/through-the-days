//! One owner per data folder.
//!
//! Two programs on one data folder would race on the journal, the backup folder and the backup
//! plan: a launch removes temporary and staging files that the other may still be writing, a
//! backup removes the other's backup in progress, the last one to store the backup plan wins,
//! and after a restore in one the other keeps saving to the journal that was moved aside.
//!
//! An exclusive file lock therefore guards each data folder. A program claims it synchronously
//! before any journal opening, cleanup or recovery, and holds it until it has closed the
//! journal. It works per data folder and per macOS account, whatever program holds it.

use std::{
    fs::{File, OpenOptions},
    io,
    path::Path,
};

/// Kept outside cleanup prefixes and never removed by erasure. Removing a held lock file would
/// let a second process lock a different inode at the same path.
pub const DATA_LOCK_FILE: &str = "journal-owner.lock";

/// Claims one data folder until the returned handle is dropped. A folder another process holds
/// is refused at once, with `ErrorKind::WouldBlock`.
pub fn lock_data_folder(folder: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(folder.join(DATA_LOCK_FILE))?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    file.try_lock()?;
    Ok(file)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{DATA_LOCK_FILE, lock_data_folder};
    use std::{env, fs, io, process::Command};

    const CHILD_FOLDER: &str = "TTD_TEST_OWNERSHIP_CHILD_FOLDER";
    const CHILD_EXPECTS_OWNERSHIP: &str = "TTD_TEST_OWNERSHIP_CHILD_EXPECTS";
    const TEST: &str =
        "ownership::tests::another_process_is_refused_until_the_owner_releases_the_folder";

    /// desktop-shell — One running copy, for any program built on this crate.
    #[test]
    fn another_process_is_refused_until_the_owner_releases_the_folder() {
        if let Some(folder) = env::var_os(CHILD_FOLDER) {
            let claimed = lock_data_folder(folder.as_ref());
            if env::var_os(CHILD_EXPECTS_OWNERSHIP).is_some() {
                assert!(claimed.is_ok(), "{claimed:?}");
            } else {
                assert_eq!(
                    claimed.map(drop).unwrap_err().kind(),
                    io::ErrorKind::WouldBlock
                );
            }
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let mut owner = Some(lock_data_folder(folder.path()).unwrap());
        for released in [false, true] {
            if released {
                drop(owner.take());
            }
            let mut child = Command::new(env::current_exe().unwrap());
            child
                .args(["--exact", TEST, "--test-threads=1"])
                .env(CHILD_FOLDER, folder.path())
                .env_remove(CHILD_EXPECTS_OWNERSHIP);
            if released {
                child.env(CHILD_EXPECTS_OWNERSHIP, "1");
            }
            let result = child.output().unwrap();
            assert!(result.status.success(), "{result:?}");
        }
        // The lock file stays, so a later owner locks the same file.
        assert!(folder.path().join(DATA_LOCK_FILE).is_file());
    }

    #[test]
    fn a_lock_file_that_is_not_a_regular_file_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir(folder.path().join(DATA_LOCK_FILE)).unwrap();
        assert!(lock_data_folder(folder.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_is_never_followed_to_another_file() {
        let folder = tempfile::tempdir().unwrap();
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, "Synthetic file outside the lock.").unwrap();
        std::os::unix::fs::symlink(&elsewhere, folder.path().join(DATA_LOCK_FILE)).unwrap();
        assert!(lock_data_folder(folder.path()).is_err());
        assert_eq!(
            fs::read_to_string(&elsewhere).unwrap(),
            "Synthetic file outside the lock."
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_lock_file_is_private_to_the_account() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let _owner = lock_data_folder(folder.path()).unwrap();
        let mode = fs::metadata(folder.path().join(DATA_LOCK_FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
