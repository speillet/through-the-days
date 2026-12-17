//! Versioned journal schema: read-only detection, creation and the shared upgrade steps.

use crate::Error;
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior};
use std::{fs, io, path::Path};

/// Version this build writes to `PRAGMA user_version`.
pub(crate) const SCHEMA_VERSION: u32 = 14;
/// Oldest schema this build can upgrade, after an encrypted pre-migration backup.
pub(crate) const OLDEST_SUPPORTED_VERSION: u32 = 1;

const CREATE_CURRENT_SCHEMA: &str = "
    CREATE TABLE journal_entries (
        id TEXT PRIMARY KEY,
        entry_date TEXT NOT NULL,
        slot TEXT NOT NULL CHECK(slot IN ('morning','evening')),
        revision INTEGER NOT NULL CHECK(revision > 0),
        payload TEXT NOT NULL CHECK(json_valid(payload)),
        trashed_at INTEGER NULL
    );
    CREATE UNIQUE INDEX active_slot ON journal_entries(entry_date, slot) WHERE trashed_at IS NULL;
    CREATE TABLE preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE weekly_reviews (week_start TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE timeline_milestones (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE cbt_sessions (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_session_history (session_id TEXT NOT NULL REFERENCES cbt_sessions(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(session_id,revision));
    CREATE TABLE cbt_action_plans (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_plan_history (plan_id TEXT NOT NULL REFERENCES cbt_action_plans(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(plan_id,revision));

    CREATE TABLE cbt_practice_creation_ids (operation_id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercise_ids (id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercises (id TEXT PRIMARY KEY REFERENCES guided_exercise_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE guided_exercise_history (exercise_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(exercise_id,revision));
    CREATE TABLE guided_plan_operations (operation_id TEXT PRIMARY KEY, guided_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, plan_id TEXT NOT NULL UNIQUE, guided_revision INTEGER NOT NULL CHECK(guided_revision>0), request_fingerprint TEXT NOT NULL);

    CREATE TABLE cbt_practice_paths (id TEXT PRIMARY KEY, operation_id TEXT NOT NULL UNIQUE, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_practice_history (practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(practice_id,revision));
    CREATE TABLE cbt_practice_operations (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, record_id TEXT NOT NULL, exercise TEXT NOT NULL CHECK(exercise IN ('thoughtRecord','smallAction','problemSolving','actDefusion','actPresentMoment','actAcceptance','actValuesAction','copingEstimate','positiveEvidence')), attempt_date TEXT NOT NULL);
    CREATE TABLE cbt_practice_links (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, session_id TEXT UNIQUE REFERENCES cbt_sessions(id) ON DELETE CASCADE, plan_id TEXT UNIQUE REFERENCES cbt_action_plans(id) ON DELETE CASCADE, guided_id TEXT UNIQUE REFERENCES guided_exercises(id) ON DELETE CASCADE, CHECK((session_id IS NOT NULL)+(plan_id IS NOT NULL)+(guided_id IS NOT NULL)=1));
    CREATE TABLE tag_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE keyword_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE goal_ids (id TEXT PRIMARY KEY);
    CREATE TABLE goals (id TEXT PRIMARY KEY REFERENCES goal_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE semantic_ids (id TEXT PRIMARY KEY);
    CREATE TABLE semantic_runs (id TEXT PRIMARY KEY REFERENCES semantic_ids(id), keyword_id TEXT NOT NULL, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE memory_ids (id TEXT PRIMARY KEY, creation_hash TEXT NOT NULL);
    CREATE TABLE memory_cards (id TEXT PRIMARY KEY REFERENCES memory_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE question_ids (id TEXT PRIMARY KEY, creation_hash TEXT NOT NULL);
    CREATE TABLE question_answers (id TEXT PRIMARY KEY REFERENCES question_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=14;";

/// Version 1 kept trashed entries out of the schema and had no perceived-progress answer.
const UPGRADE_1_TO_2: &str = "
    ALTER TABLE journal_entries ADD COLUMN trashed_at INTEGER NULL;
    DROP INDEX active_slot;
    CREATE UNIQUE INDEX active_slot ON journal_entries(entry_date,slot) WHERE trashed_at IS NULL;
    UPDATE journal_entries SET payload=json_set(payload,'$.progress',NULL);
    PRAGMA user_version=2;";

const UPGRADE_2_TO_3: &str = "
    CREATE TABLE weekly_reviews (week_start TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE timeline_milestones (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=3;";

const UPGRADE_3_TO_4: &str = "
    CREATE TABLE cbt_sessions (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_session_history (session_id TEXT NOT NULL REFERENCES cbt_sessions(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(session_id,revision));
    CREATE TABLE cbt_action_plans (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_plan_history (plan_id TEXT NOT NULL REFERENCES cbt_action_plans(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(plan_id,revision));
    PRAGMA user_version=4;";

const UPGRADE_4_TO_5: &str = "
    CREATE TABLE cbt_practice_paths (id TEXT PRIMARY KEY, operation_id TEXT NOT NULL UNIQUE, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_practice_history (practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(practice_id,revision));
    CREATE TABLE cbt_practice_operations (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, record_id TEXT NOT NULL, exercise TEXT NOT NULL CHECK(exercise IN ('thoughtRecord','smallAction','problemSolving')), attempt_date TEXT NOT NULL);
    CREATE TABLE cbt_practice_links (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, session_id TEXT UNIQUE REFERENCES cbt_sessions(id) ON DELETE CASCADE, plan_id TEXT UNIQUE REFERENCES cbt_action_plans(id) ON DELETE CASCADE, CHECK((session_id IS NULL) != (plan_id IS NULL)));
    PRAGMA user_version=5;";

/// No columns change: the marker prevents readers without vocabulary v2 from opening new IDs.
const UPGRADE_5_TO_6: &str = "PRAGMA user_version=6;";

/// Separate versioned guided records and exactly-one typed attempts preserve old record meanings.
const UPGRADE_6_TO_7: &str = "
    CREATE TABLE cbt_practice_creation_ids (operation_id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercise_ids (id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercises (id TEXT PRIMARY KEY REFERENCES guided_exercise_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE guided_exercise_history (exercise_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(exercise_id,revision));
    CREATE TABLE guided_plan_operations (operation_id TEXT PRIMARY KEY, guided_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, plan_id TEXT NOT NULL UNIQUE, guided_revision INTEGER NOT NULL CHECK(guided_revision>0), request_fingerprint TEXT NOT NULL);
    INSERT INTO cbt_practice_creation_ids(operation_id) SELECT operation_id FROM cbt_practice_paths;
    ALTER TABLE cbt_practice_links RENAME TO old_cbt_practice_links;
    ALTER TABLE cbt_practice_operations RENAME TO old_cbt_practice_operations;
    CREATE TABLE cbt_practice_operations (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, record_id TEXT NOT NULL, exercise TEXT NOT NULL CHECK(exercise IN ('thoughtRecord','smallAction','problemSolving','actDefusion','actPresentMoment','actAcceptance','actValuesAction')), attempt_date TEXT NOT NULL);
    CREATE TABLE cbt_practice_links (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, session_id TEXT UNIQUE REFERENCES cbt_sessions(id) ON DELETE CASCADE, plan_id TEXT UNIQUE REFERENCES cbt_action_plans(id) ON DELETE CASCADE, guided_id TEXT UNIQUE REFERENCES guided_exercises(id) ON DELETE CASCADE, CHECK((session_id IS NOT NULL)+(plan_id IS NOT NULL)+(guided_id IS NOT NULL)=1));
    INSERT INTO cbt_practice_operations SELECT * FROM old_cbt_practice_operations;
    INSERT INTO cbt_practice_links(operation_id,practice_id,session_id,plan_id) SELECT * FROM old_cbt_practice_links;
    DROP TABLE old_cbt_practice_links;
    DROP TABLE old_cbt_practice_operations;
    PRAGMA user_version=7;";

const UPGRADE_7_TO_8: &str = "
    CREATE TABLE tag_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=8;";

const UPGRADE_8_TO_9: &str = "
    CREATE TABLE keyword_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=9;";

const UPGRADE_9_TO_10: &str = "
    CREATE TABLE goal_ids (id TEXT PRIMARY KEY);
    CREATE TABLE goals (id TEXT PRIMARY KEY REFERENCES goal_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=10;";

/// New guided CBT meanings require a minimum-reader barrier, even without new columns.
const UPGRADE_13_TO_14: &str = "
    ALTER TABLE cbt_practice_operations RENAME TO old_cbt_practice_operations;
    CREATE TABLE cbt_practice_operations (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, record_id TEXT NOT NULL, exercise TEXT NOT NULL CHECK(exercise IN ('thoughtRecord','smallAction','problemSolving','actDefusion','actPresentMoment','actAcceptance','actValuesAction','copingEstimate','positiveEvidence')), attempt_date TEXT NOT NULL);
    INSERT INTO cbt_practice_operations SELECT * FROM old_cbt_practice_operations;
    DROP TABLE old_cbt_practice_operations;
    PRAGMA user_version=14;";

/// What a journal path holds, determined without changing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stored {
    /// No file, an empty file, or an SQLite database without any schema: safe to initialise.
    Nothing,
    /// An SQLite database with this `user_version`; `journal` when it has the journal tables.
    Database { version: u32, journal: bool },
}

impl Stored {
    /// Why this database cannot be opened as the current journal, if it cannot.
    pub(crate) fn refusal(self) -> Option<Error> {
        match self {
            Self::Nothing
            | Self::Database {
                version: SCHEMA_VERSION,
                journal: true,
            } => None,
            Self::Database {
                version,
                journal: true,
            } if is_upgradable(version) => Some(Error::MigrationRequired),
            Self::Database { .. } => Some(Error::Unsupported),
        }
    }
}

/// Whether this build can upgrade a journal from `version` to [`SCHEMA_VERSION`].
pub(crate) fn is_upgradable(version: u32) -> bool {
    (OLDEST_SUPPORTED_VERSION..SCHEMA_VERSION).contains(&version)
}

/// Reads the schema version of the journal database at `path` without modifying it.
///
/// Returns `None` when there is nothing to migrate: the file does not exist, is empty, or is an
/// SQLite database without any schema. Any other database reports its `user_version`, including
/// `Some(0)` for a database that is not a journal. A file whose header or schema SQLite cannot
/// read is [`Error::Damaged`]; a negative version is [`Error::Unsupported`].
pub fn schema_version(path: &Path) -> Result<Option<u32>, Error> {
    Ok(match inspect(path)? {
        Stored::Nothing => None,
        Stored::Database { version, .. } => Some(version),
    })
}

/// Classifies `path` through a read-only connection, so damaged or unsupported files are never
/// changed.
pub(crate) fn inspect(path: &Path) -> Result<Stored, Error> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => return Err(Error::Unsupported),
        Ok(metadata) if metadata.len() == 0 => return Ok(Stored::Nothing),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Stored::Nothing),
        Err(_) => return Err(Error::Storage),
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(path, flags)?;
    classify(&connection)
}

/// Creates the current schema in an empty database, or confirms an existing current journal.
///
/// The check is repeated inside an immediate transaction so a concurrent creator cannot race it.
pub(crate) fn initialise(connection: &Connection) -> Result<(), Error> {
    let transaction = Transaction::new_unchecked(connection, TransactionBehavior::Immediate)?;
    match classify(&transaction)? {
        Stored::Nothing => create_current(&transaction)?,
        stored => {
            if let Some(error) = stored.refusal() {
                return Err(error);
            }
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Creates the current schema, with every constraint, in an empty database.
///
/// The caller owns the transaction. A restore also uses it, so the restored journal always has
/// this build's definitions rather than the ones stored in the backup.
pub(crate) fn create_current(connection: &Connection) -> Result<(), Error> {
    connection.execute_batch(CREATE_CURRENT_SCHEMA)?;
    Ok(())
}

/// Applies every versioned step from `from` up to [`SCHEMA_VERSION`].
///
/// The caller owns the transaction. The same steps upgrade a live journal after its
/// pre-migration backup and a staged copy of an older backup before it is validated.
pub(crate) fn upgrade(connection: &Connection, from: u32) -> Result<(), Error> {
    if from != SCHEMA_VERSION && !is_upgradable(from) {
        return Err(Error::Unsupported);
    }
    for version in from..SCHEMA_VERSION {
        let step = match version {
            1 => UPGRADE_1_TO_2,
            2 => UPGRADE_2_TO_3,
            3 => UPGRADE_3_TO_4,
            4 => UPGRADE_4_TO_5,
            5 => UPGRADE_5_TO_6,
            6 => UPGRADE_6_TO_7,
            7 => UPGRADE_7_TO_8,
            8 => UPGRADE_8_TO_9,
            9 => UPGRADE_9_TO_10,
            10 => UPGRADE_10_TO_11,
            11 => UPGRADE_11_TO_12,
            12 => UPGRADE_12_TO_13,
            13 => UPGRADE_13_TO_14,
            _ => return Err(Error::Unsupported),
        };
        connection.execute_batch(step)?;
    }
    Ok(())
}

/// Reads `PRAGMA user_version`, rejecting values that no journal uses.
pub(crate) fn user_version(connection: &Connection) -> Result<u32, Error> {
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    u32::try_from(version).map_err(|_| Error::Unsupported)
}

fn classify(connection: &Connection) -> Result<Stored, Error> {
    let version = user_version(connection)?;
    let count =
        |sql: &str| -> Result<i64, Error> { Ok(connection.query_row(sql, [], |row| row.get(0))?) };
    if version == 0 && count("SELECT count(*) FROM sqlite_master")? == 0 {
        return Ok(Stored::Nothing);
    }
    let journal_tables = count(
        "SELECT count(*) FROM sqlite_master
         WHERE type='table' AND name IN ('journal_entries','preferences')",
    )?;
    Ok(Stored::Database {
        version,
        journal: journal_tables == 2
            && (version < 3
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('weekly_reviews','timeline_milestones')",
                )? == 2)
            && (version < 4
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('cbt_sessions','cbt_session_history','cbt_action_plans','cbt_plan_history')",
                )? == 4)
            && (version < 5
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('cbt_practice_paths','cbt_practice_history','cbt_practice_operations','cbt_practice_links')",
                )? == 4)
            && (version < 7
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('cbt_practice_creation_ids','guided_exercise_ids','guided_exercises','guided_exercise_history','guided_plan_operations')",
                )? == 5)
            && (version < 8
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='tag_library'",
                )? == 1)
            && (version < 9
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='keyword_library'",
                )? == 1)
            && (version < 11
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('semantic_ids','semantic_runs')",
                )? == 2)
            && (version < 13
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('question_ids','question_answers')",
                )? == 2)
            && (version < 12
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('memory_ids','memory_cards')",
                )? == 2)
            && (version < 10
                || count(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('goal_ids','goals')",
                )? == 2),
    })
}

const UPGRADE_10_TO_11: &str = "
    CREATE TABLE semantic_ids (id TEXT PRIMARY KEY);
    CREATE TABLE semantic_runs (id TEXT PRIMARY KEY REFERENCES semantic_ids(id), keyword_id TEXT NOT NULL, payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=11;";

const UPGRADE_11_TO_12: &str = "
    CREATE TABLE memory_ids (id TEXT PRIMARY KEY, creation_hash TEXT NOT NULL);
    CREATE TABLE memory_cards (id TEXT PRIMARY KEY REFERENCES memory_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=12;";

const UPGRADE_12_TO_13: &str = "
    CREATE TABLE question_ids (id TEXT PRIMARY KEY, creation_hash TEXT NOT NULL);
    CREATE TABLE question_answers (id TEXT PRIMARY KEY REFERENCES question_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=13;";
