//! Intentional local pins retain source pointers, never a copy of journal excerpts.
use super::memory::{
    MEMORY_BYTES, MEMORY_EXCERPT, MEMORY_OFFSETS, MemoryExcerpt, MemorySourceRef, valid_memory_date,
};
use crate::{
    Entry, Error, Journal, Slot,
    domains::journal::source_fields::fields,
    store::{next_revision, payload, payloads},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MEMORY_CARD_METHOD: &str = "source-linked-memory-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MemoryCard {
    pub id: String,
    pub revision: u32,
    pub created_at: i64,
    pub title: String,
    pub hidden: bool,
    pub source: MemorySourceRef,
    pub date: String,
    pub slot: Slot,
    pub method: String,
    pub offsets: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryCardView {
    pub card: MemoryCard,
    pub current: bool,
    pub excerpt: Option<MemoryExcerpt>,
}
fn uuid(id: &str) -> Result<(), Error> {
    uuid::Uuid::parse_str(id)
        .map(|_| ())
        .map_err(|_| Error::Memory)
}
fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|c| c.is_ascii_hexdigit())
}
fn title(value: &str) -> Result<(), Error> {
    if value.trim().is_empty() || value.chars().count() > 120 || value.chars().any(char::is_control)
    {
        return Err(Error::Memory);
    }
    Ok(())
}
impl MemorySourceRef {
    pub(super) fn validate(&self) -> Result<(), Error> {
        uuid(&self.entry_id)?;
        if self.entry_revision == 0
            || !digest(&self.fingerprint)
            || self.field.is_empty()
            || self.field.len() > 80
            || self.field.chars().any(char::is_control)
            || self.start_offset >= self.end_offset
            || self.end_offset > MEMORY_BYTES * 2
            || self.end_offset - self.start_offset > MEMORY_EXCERPT * 2
        {
            return Err(Error::Memory);
        }
        Ok(())
    }
}
impl MemoryCard {
    fn validate(&self) -> Result<(), Error> {
        uuid(&self.id)?;
        title(&self.title)?;
        self.source.validate()?;
        valid_memory_date(&self.date)?;
        if self.revision == 0 || self.method != MEMORY_CARD_METHOD || self.offsets != MEMORY_OFFSETS
        {
            return Err(Error::Memory);
        }
        Ok(())
    }
}
fn utf16_byte(text: &str, position: usize) -> Option<usize> {
    let mut units = 0;
    for (offset, c) in text.char_indices() {
        if units == position {
            return Some(offset);
        }
        units += c.len_utf16();
        if units > position {
            return None;
        }
    }
    (units == position).then_some(text.len())
}
pub(super) fn resolve(
    entry: Option<Entry>,
    source: &MemorySourceRef,
) -> Result<Option<MemoryExcerpt>, Error> {
    source.validate()?;
    let Some(entry) =
        entry.filter(|e| e.include_in_insights && e.revision == source.entry_revision)
    else {
        return Ok(None);
    };
    let Some((_, label, text)) = fields(&entry)
        .into_iter()
        .find(|(field, _, _)| field == &source.field)
    else {
        return Ok(None);
    };
    if format!("{:x}", Sha256::digest(text.as_bytes())) != source.fingerprint {
        return Ok(None);
    }
    let start = utf16_byte(&text, source.start_offset).ok_or(Error::Memory)?;
    let end = utf16_byte(&text, source.end_offset).ok_or(Error::Memory)?;
    let quote = &text[start..end];
    if quote.chars().count() > MEMORY_EXCERPT || quote.trim().is_empty() {
        return Err(Error::Memory);
    }
    Ok(Some(MemoryExcerpt {
        source: source.clone(),
        date: entry.date,
        slot: entry.slot,
        label,
        quote: quote.into(),
    }))
}
fn read(connection: &Connection, id: &str) -> Result<Option<MemoryCard>, Error> {
    payload(
        connection,
        "SELECT payload FROM memory_cards WHERE id=?1",
        [id],
    )
}
fn write(connection: &Connection, card: &MemoryCard) -> Result<(), Error> {
    card.validate()?;
    connection.execute("INSERT INTO memory_cards(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",
        params![card.id, serde_json::to_string(card)?])?;
    Ok(())
}
impl Journal {
    pub(crate) fn memory_excerpt(
        &self,
        source: &MemorySourceRef,
    ) -> Result<Option<MemoryExcerpt>, Error> {
        let entry = match self.get(&source.entry_id) {
            Ok(entry) => Some(entry),
            Err(Error::NotFound) => None,
            Err(error) => return Err(error),
        };
        resolve(entry, source)
    }
    fn memory_card_view(&self, card: MemoryCard) -> Result<MemoryCardView, Error> {
        card.validate()?;
        let excerpt = self.memory_excerpt(&card.source)?;
        if excerpt
            .as_ref()
            .is_some_and(|e| e.date != card.date || e.slot != card.slot)
        {
            return Err(Error::Memory);
        }
        let current = excerpt.is_some();
        let excerpt = if card.hidden { None } else { excerpt };
        Ok(MemoryCardView {
            card,
            current,
            excerpt,
        })
    }
    pub fn pin_memory(
        &self,
        id: &str,
        heading: &str,
        source: &MemorySourceRef,
        now: i64,
    ) -> Result<MemoryCardView, Error> {
        uuid(id)?;
        title(heading)?;
        source.validate()?;
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(heading, source))?)
        );
        let transaction = self.write_transaction()?;
        let existing: Option<String> = transaction
            .query_row(
                "SELECT creation_hash FROM memory_ids WHERE id=?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(existing) = existing {
            if existing != fingerprint {
                return Err(Error::Conflict);
            }
            let card = read(&transaction, id)?.ok_or(Error::NotFound)?;
            transaction.commit()?;
            return self.memory_card_view(card);
        }
        let excerpt = self.memory_excerpt(source)?.ok_or(Error::Conflict)?;
        let card = MemoryCard {
            id: id.into(),
            revision: 1,
            created_at: now,
            title: heading.into(),
            hidden: false,
            source: source.clone(),
            date: excerpt.date,
            slot: excerpt.slot,
            method: MEMORY_CARD_METHOD.into(),
            offsets: MEMORY_OFFSETS.into(),
        };
        transaction.execute(
            "INSERT INTO memory_ids(id,creation_hash) VALUES(?1,?2)",
            params![id, fingerprint],
        )?;
        write(&transaction, &card)?;
        transaction.commit()?;
        self.memory_card_view(card)
    }
    pub fn memory_cards(&self, include_hidden: bool) -> Result<Vec<MemoryCardView>, Error> {
        let mut cards: Vec<MemoryCard> = payloads(
            &self.connection,
            "SELECT payload FROM memory_cards ORDER BY id",
            [],
        )?;
        cards.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(a.id.cmp(&b.id)));
        cards
            .into_iter()
            .filter(|c| include_hidden || !c.hidden)
            .map(|c| self.memory_card_view(c))
            .collect()
    }
    pub fn update_memory_card(
        &self,
        id: &str,
        revision: u32,
        heading: &str,
        hidden: bool,
    ) -> Result<MemoryCardView, Error> {
        title(heading)?;
        let transaction = self.write_transaction()?;
        let mut card = read(&transaction, id)?.ok_or(Error::NotFound)?;
        card.revision = next_revision(card.revision, revision)?;
        card.title = heading.into();
        card.hidden = hidden;
        write(&transaction, &card)?;
        transaction.commit()?;
        self.memory_card_view(card)
    }
    pub fn delete_memory_card(&self, id: &str, revision: u32) -> Result<(), Error> {
        let transaction = self.write_transaction()?;
        if let Some(card) = read(&transaction, id)? {
            if card.revision != revision {
                return Err(Error::Conflict);
            }
            transaction.execute("DELETE FROM memory_cards WHERE id=?1", [id])?;
        }
        transaction.commit()?;
        self.checkpoint();
        Ok(())
    }
    pub fn holds_memory_records(&self) -> Result<bool, Error> {
        Ok(self
            .connection
            .query_row("SELECT EXISTS(SELECT 1 FROM memory_ids)", [], |r| r.get(0))?)
    }
}
pub(crate) fn copy_records(staged: &Connection, canonical: &Connection) -> Result<(), Error> {
    let mut select = staged.prepare("SELECT id,creation_hash FROM memory_ids")?;
    for row in select.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, hash) = row?;
        uuid(&id)?;
        if !digest(&hash) {
            return Err(Error::Restore);
        }
        canonical.execute(
            "INSERT INTO memory_ids(id,creation_hash) VALUES(?1,?2)",
            params![id, hash],
        )?;
    }
    let mut select = staged.prepare("SELECT id,payload FROM memory_cards")?;
    for row in select.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, text) = row?;
        let card: MemoryCard = serde_json::from_str(&text)?;
        card.validate()?;
        let registered: bool = canonical.query_row(
            "SELECT EXISTS(SELECT 1 FROM memory_ids WHERE id=?1)",
            [&id],
            |r| r.get(0),
        )?;
        if card.id != id || !registered {
            return Err(Error::Restore);
        }
        let entry = payload(
            canonical,
            "SELECT payload FROM journal_entries WHERE id=?1 AND trashed_at IS NULL",
            [&card.source.entry_id],
        )?;
        if resolve(entry, &card.source)?.is_some_and(|e| e.date != card.date || e.slot != card.slot)
        {
            return Err(Error::Restore);
        }
        write(canonical, &card)?;
    }
    Ok(())
}
