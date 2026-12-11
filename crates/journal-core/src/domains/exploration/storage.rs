//! Transactional adapter for the tag aggregate; journal entries remain the source authority.
use super::tags::{TagChange, TagLibrary, TagTarget};
use crate::{
    Error, Journal,
    store::{next_revision, payload},
};
use rusqlite::{Connection, params};

pub(crate) fn read(connection: &Connection) -> Result<TagLibrary, Error> {
    Ok(payload(connection, "SELECT payload FROM tag_library WHERE id=1", [])?.unwrap_or_default())
}
pub(crate) fn write(connection: &Connection, library: &TagLibrary) -> Result<(), Error> {
    connection.execute("INSERT INTO tag_library(id,payload) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", [serde_json::to_string(library)?])?;
    Ok(())
}
impl Journal {
    pub fn tags(&self) -> Result<TagLibrary, Error> {
        read(&self.connection)
    }
    pub fn change_tags(&self, change: TagChange, revision: u32) -> Result<TagLibrary, Error> {
        let transaction = self.write_transaction()?;
        let mut library = read(&transaction)?;
        library.revision = next_revision(library.revision, revision)?;
        if let TagChange::Assign {
            target: TagTarget::Entry { id },
            ..
        }
        | TagChange::CreateAndAssign {
            target: TagTarget::Entry { id },
            ..
        } = &change
        {
            // A stale screen must not annotate a missing or trashed source.
            self.get(id)?;
        }
        library.apply(change)?;
        write(&transaction, &library)?;
        transaction.commit()?;
        Ok(library)
    }
    pub fn holds_tag_records(&self) -> Result<bool, Error> {
        let library = self.tags()?;
        Ok(!library.tags.is_empty() || !library.annotations.is_empty())
    }
}

/// Runs inside the journal deletion transaction. Date annotations are independent authored records.
pub(crate) fn scrub_missing_entries(connection: &Connection) -> Result<(), Error> {
    let mut library = read(connection)?;
    let mut retained = Vec::new();
    for annotation in &library.annotations {
        if let TagTarget::Entry { id } = &annotation.target {
            let exists: bool = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE id=?1)",
                [id],
                |r| r.get(0),
            )?;
            if !exists {
                continue;
            }
        }
        retained.push(annotation.clone());
    }
    if retained.len() != library.annotations.len() {
        library.revision = next_revision(library.revision, library.revision)?;
        library.annotations = retained;
        write(connection, &library)?;
    }
    Ok(())
}

pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut query = staged.prepare("SELECT id,payload FROM tag_library")?;
    for row in query.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (id, payload) = row?;
        let library: TagLibrary = serde_json::from_str(&payload)?;
        library.validate()?;
        if id != 1 || library.revision == 0 {
            return Err(Error::Restore);
        }
        for annotation in &library.annotations {
            if let TagTarget::Entry { id } = &annotation.target {
                let exists: bool = canonical.query_row(
                    "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE id=?1)",
                    [id],
                    |r| r.get(0),
                )?;
                if !exists {
                    return Err(Error::Restore);
                }
            }
        }
        canonical.execute(
            "INSERT INTO tag_library(id,payload) VALUES(?1,?2)",
            params![id, payload],
        )?;
    }
    Ok(())
}
