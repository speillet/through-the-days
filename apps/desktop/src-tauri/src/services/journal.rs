use crate::{error::CommandError, state::Core};
use chrono::{DateTime, Utc};
use journal_core::{Entry, Preferences, TrashItem};
use serde_json::Value;

pub(crate) struct JournalService;

impl JournalService {
    pub(crate) fn preferences(core: &mut Core) -> Result<Preferences, CommandError> {
        core.preferences()
    }

    pub(crate) fn set_preferences(
        core: &mut Core,
        preferences: Value,
    ) -> Result<Preferences, CommandError> {
        core.set_preferences(preferences)
    }

    pub(crate) fn entries_on(core: &mut Core, date: &str) -> Result<Vec<Entry>, CommandError> {
        core.entries_on(date)
    }

    pub(crate) fn list_entries(core: &mut Core) -> Result<Vec<Entry>, CommandError> {
        core.list_entries()
    }

    pub(crate) fn save_entry(core: &mut Core, entry: Value) -> Result<Entry, CommandError> {
        core.save_entry(entry)
    }

    pub(crate) fn trash_entry(
        core: &mut Core,
        id: &str,
        revision: u32,
        now: DateTime<Utc>,
    ) -> Result<(), CommandError> {
        core.trash_entry(id, revision, now)
    }

    pub(crate) fn list_trash(core: &mut Core) -> Result<Vec<TrashItem>, CommandError> {
        core.list_trash()
    }

    pub(crate) fn restore_entry(
        core: &mut Core,
        id: &str,
        now: DateTime<Utc>,
    ) -> Result<Entry, CommandError> {
        core.restore_entry(id, now)
    }

    pub(crate) fn delete_entry(core: &mut Core, id: &str) -> Result<(), CommandError> {
        core.delete_entry_permanently(id)
    }

    pub(crate) fn purge_expired(core: &mut Core, now: DateTime<Utc>) -> Result<(), CommandError> {
        core.purge_expired_trash(now)
    }
}
