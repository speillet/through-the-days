//! One disposable FTS5 implementation for reading search and verified field excerpts.
use crate::Error;
use rusqlite::{Connection, params};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

pub(super) struct TextIndex {
    connection: Connection,
    originals: HashMap<String, String>,
}

pub(super) struct TextHit {
    pub id: String,
    pub bytes: Range<usize>,
}

impl TextIndex {
    pub fn new(documents: Vec<(String, String)>) -> Result<Self, Error> {
        let connection = Connection::open_in_memory()?;
        connection.execute_batch(&format!("PRAGMA temp_store=MEMORY; CREATE VIRTUAL TABLE source_text USING fts5(id UNINDEXED, text, tokenize='unicode61 remove_diacritics 2 tokenchars {THAI_MARKS}');"))?;
        {
            let mut insert =
                connection.prepare("INSERT INTO source_text(id,text) VALUES(?1,?2)")?;
            for (id, text) in &documents {
                insert.execute(params![id, separate_unspaced_characters(text)])?;
            }
        }
        Ok(Self {
            connection,
            originals: documents.into_iter().collect(),
        })
    }

    pub fn matching_ids(&self, text: &str) -> Result<HashSet<String>, Error> {
        let mut select = self
            .connection
            .prepare("SELECT id FROM source_text WHERE source_text MATCH ?1")?;
        Ok(select
            .query_map([literal_query(text)], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    }

    pub fn excerpt_hits(&self, text: &str, limit: usize) -> Result<(usize, Vec<TextHit>), Error> {
        let query = literal_query(text);
        let count = self.connection.query_row(
            "SELECT count(*) FROM source_text WHERE source_text MATCH ?1",
            [&query],
            |r| r.get::<_, i64>(0),
        )?;
        let nonce = uuid::Uuid::new_v4();
        let open = format!("<ttd-{nonce}-open>");
        let close = format!("<ttd-{nonce}-close>");
        if self
            .originals
            .values()
            .any(|text| text.contains(&open) || text.contains(&close))
        {
            return Err(Error::Memory);
        }
        let mut select = self.connection.prepare(
            "SELECT id, highlight(source_text,1,?2,?3) FROM source_text WHERE source_text MATCH ?1 ORDER BY rowid LIMIT ?4"
        )?;
        let limit = i64::try_from(limit).map_err(|_| Error::Memory)?;
        let rows = select.query_map(params![query, open, close, limit], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut hits = Vec::new();
        for row in rows {
            let (id, marked) = row?;
            let original = self.originals.get(&id).ok_or(Error::Memory)?;
            // Markup is internal data, never HTML, and must reproduce the exact indexed text.
            if marked.replace(&open, "").replace(&close, "")
                != separate_unspaced_characters(original)
            {
                return Err(Error::Memory);
            }
            let start = marked.find(&open).ok_or(Error::Memory)?;
            let length = marked[start + open.len()..]
                .find(&close)
                .ok_or(Error::Memory)?;
            let bytes = original_range(original, start..start + length)?;
            hits.push(TextHit { id, bytes });
        }
        Ok((usize::try_from(count).map_err(|_| Error::Memory)?, hits))
    }
}

fn literal_query(text: &str) -> String {
    // User input never supplies MATCH operators, prefixes, stemming or SQL.
    text.split_whitespace()
        .map(|word| {
            let phrase = separate_unspaced_characters(word);
            format!("\"{}\"", phrase.replace('"', "\"\""))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn original_range(text: &str, indexed: Range<usize>) -> Result<Range<usize>, Error> {
    let mut position = 0;
    let mut after_unspaced = false;
    let mut start = None;
    for (offset, character) in text.char_indices() {
        if !THAI_MARKS.contains(character) {
            let unspaced = is_unspaced(character);
            if unspaced || after_unspaced {
                position += 1;
            }
            after_unspaced = unspaced;
        }
        if position == indexed.start {
            start = Some(offset);
        }
        position += character.len_utf8();
        if position == indexed.end {
            return Ok(start.ok_or(Error::Memory)?..offset + character.len_utf8());
        }
        if position > indexed.end {
            break;
        }
    }
    Err(Error::Memory)
}

/// Thai vowel and tone marks written above or below a letter. unicode61 treats these combining
/// marks as separators, which would drop them from Thai words; the index declares them token
/// characters, and `separate_unspaced_characters` keeps each one with the letter before it.
/// `apps/desktop/src/api/reading-preview.ts` mirrors this list.
const THAI_MARKS: &str = "\u{0E31}\u{0E34}\u{0E35}\u{0E36}\u{0E37}\u{0E38}\u{0E39}\u{0E3A}\
                          \u{0E47}\u{0E48}\u{0E49}\u{0E4A}\u{0E4B}\u{0E4C}\u{0E4D}\u{0E4E}";

/// Characters of the scripts written without spaces between words: Thai letters and Han, kana and
/// Hangul blocks. The ranges also hold punctuation, such as `・`, and Japanese combining sound
/// marks, which the tokenizer ignores anyway. `apps/desktop/src/api/reading-preview.ts` mirrors
/// these ranges.
fn is_unspaced(character: char) -> bool {
    matches!(character,
        // Thai letters and the vowels written beside them; digits keep their number words.
        '\u{0E01}'..='\u{0E30}' | '\u{0E32}'..='\u{0E33}' | '\u{0E40}'..='\u{0E46}'
        // Hangul Jamo, then the ideographic iteration and number marks such as 々, 〆 and 〇.
        | '\u{1100}'..='\u{11FF}'
        | '\u{3005}'..='\u{3007}' | '\u{3021}'..='\u{3029}' | '\u{3038}'..='\u{303B}'
        // Hiragana, Katakana with ー, Hangul compatibility jamo and Katakana extensions.
        | '\u{3041}'..='\u{30FF}' | '\u{3131}'..='\u{318E}' | '\u{31F0}'..='\u{31FF}'
        // CJK Unified Ideographs and Extension A.
        | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'
        // Hangul Jamo Extended-A, Hangul syllables and Jamo Extended-B.
        | '\u{A960}'..='\u{A97F}' | '\u{AC00}'..='\u{D7FF}'
        // CJK Compatibility Ideographs, then halfwidth Katakana and Hangul.
        | '\u{F900}'..='\u{FAFF}' | '\u{FF66}'..='\u{FFDC}'
        // Historic kana, then the ideograph extensions in planes 2 and 3.
        | '\u{1AFF0}'..='\u{1B16F}' | '\u{20000}'..='\u{3FFFF}'
    )
}

/// Puts a space before each Han, kana, Hangul or Thai character and after it, past the Thai marks
/// that follow it, so that unicode61 makes each one a word of its own. These scripts do not
/// separate words with spaces, so a whole run would otherwise be one word, and a word inside it
/// could never be found. Search applies this to the indexed text and inside each quoted query
/// part alike: `散歩` becomes the phrase `"散 歩"`, which still needs both characters consecutive.
/// Hangul is split by syllable too, so `학교` finds `학교에`, and also `대학교`. Other text is
/// unchanged.
fn separate_unspaced_characters(text: &str) -> String {
    let mut separated = String::with_capacity(text.len());
    let mut after_unspaced = false;
    for character in text.chars() {
        if THAI_MARKS.contains(character) {
            separated.push(character);
            continue;
        }
        let unspaced = is_unspaced(character);
        if unspaced || after_unspaced {
            separated.push(' ');
        }
        separated.push(character);
        after_unspaced = unspaced;
    }
    separated
}
