//! Pure, versioned calculations on supplied journal sources. No cached source text survives edits.
use super::keywords::*;
use crate::{Entry, Error, Slot, document_text};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use unicode_segmentation::UnicodeSegmentation;

fn unspaced(c: char) -> bool {
    matches!(c, '\u{0e01}'..='\u{0e30}' | '\u{0e32}'..='\u{0e33}' | '\u{0e40}'..='\u{0e46}'
        | '\u{1100}'..='\u{11ff}' | '\u{3005}'..='\u{3007}' | '\u{3021}'..='\u{3029}'
        | '\u{3038}'..='\u{303b}' | '\u{3041}'..='\u{30ff}' | '\u{3131}'..='\u{318e}'
        | '\u{31f0}'..='\u{31ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7ff}' | '\u{f900}'..='\u{faff}'
        | '\u{ff66}'..='\u{ffdc}' | '\u{1aff0}'..='\u{1b16f}' | '\u{20000}'..='\u{3ffff}')
}
fn root(unit: &str) -> Option<char> {
    unit.chars().next().filter(|c| c.is_alphanumeric())
}

/// Counted words retain their original byte ranges; foreign-script units are documented approximations.
fn words(text: &str) -> Vec<(usize, usize)> {
    let units: Vec<_> = text.grapheme_indices(true).collect();
    let mut spans = Vec::new();
    let mut pending = None;
    for (i, &(start, unit)) in units.iter().enumerate() {
        let end = start + unit.len();
        match root(unit) {
            Some(c) if unspaced(c) => {
                if let Some(span) = pending.take() {
                    spans.push(span);
                }
                spans.push((start, end));
            }
            Some(_) => match &mut pending {
                Some((_, stop)) => *stop = end,
                None => pending = Some((start, end)),
            },
            None if matches!(unit, "'" | "’")
                && pending.is_some()
                && units
                    .get(i + 1)
                    .and_then(|(_, next)| root(next))
                    .is_some_and(|c| !unspaced(c)) =>
            {
                if let Some((_, stop)) = &mut pending {
                    *stop = end;
                }
            }
            None => {
                if let Some(span) = pending.take() {
                    spans.push(span);
                }
            }
        }
    }
    if let Some(span) = pending {
        spans.push(span);
    }
    spans
}
fn boundary(spans: &[(usize, usize)], point: usize) -> bool {
    let index = spans.partition_point(|(start, _)| *start < point);
    index == 0 || spans[index - 1].1 <= point
}
struct Folded {
    value: char,
    start: usize,
    end: usize,
}
fn folded(text: &str, sensitive: bool) -> Vec<Folded> {
    text.char_indices()
        .flat_map(|(start, c)| {
            let lower: Vec<_> = if sensitive {
                vec![c]
            } else {
                c.to_lowercase().collect()
            };
            lower.into_iter().map(move |value| Folded {
                value,
                start,
                end: start + c.len_utf8(),
            })
        })
        .collect()
}
fn occurrences(
    text: &str,
    spans: &[(usize, usize)],
    terms: &[String],
    sensitive: bool,
) -> Vec<(usize, usize, String)> {
    let source = folded(text, sensitive);
    let mut candidates = Vec::new();
    for term in terms {
        let sought: Vec<_> = normalize(term, sensitive).chars().collect();
        for (index, window) in source.windows(sought.len()).enumerate() {
            if !window.iter().zip(&sought).all(|(a, b)| a.value == *b) {
                continue;
            }
            let start = window[0].start;
            let end = window[window.len() - 1].end;
            if (index > 0 && source[index - 1].start == start)
                || source
                    .get(index + window.len())
                    .is_some_and(|next| next.start == window[window.len() - 1].start)
                || !boundary(spans, start)
                || !boundary(spans, end)
            {
                continue;
            }
            candidates.push((start, end, term.clone()));
        }
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    let mut end = 0;
    candidates
        .into_iter()
        .filter(|(start, stop, _)| {
            if *start < end {
                false
            } else {
                end = *stop;
                true
            }
        })
        .collect()
}

/// Field IDs are stable source identities, while labels are first-party English copy.
pub(crate) fn fields(entry: &Entry) -> Vec<(String, String, String)> {
    let r = &entry.reflection;
    let mut fields: Vec<_> = [
        ("title", "Title", entry.title.clone()),
        ("writing", "Writing", document_text(&entry.document)),
        ("intention", "Today's intention", r.intention.clone()),
        ("proudOf", "What I'm proud of", r.proud_of.clone()),
        ("difficulty", "Main difficulty", r.difficulty.clone()),
        ("nextStep", "Next small step", r.next_step.clone()),
        ("helped", "What helped", r.helped.clone()),
        ("learned", "What I learned", r.learned.clone()),
        (
            "anotherEmotion",
            "Your emotion word",
            entry.another_emotion.clone(),
        ),
    ]
    .into_iter()
    .map(|(id, label, text)| (id.into(), label.into(), text))
    .collect();
    fields.extend(entry.actions.iter().map(|a| {
        (
            format!("action:{}", a.id),
            "Reported action".into(),
            a.text.clone(),
        )
    }));
    fields.extend(
        entry
            .wins
            .iter()
            .filter(|w| w.include_in_insights)
            .map(|w| (format!("win:{}", w.id), "Small win".into(), w.text.clone())),
    );
    fields
}
fn passage(
    entry: &Entry,
    field: &str,
    label: &str,
    text: &str,
    start: usize,
    end: usize,
    term: String,
) -> KeywordMatch {
    let before = text[..start]
        .char_indices()
        .rev()
        .take(64)
        .last()
        .map_or(start, |(i, _)| i);
    let after = text[end..]
        .char_indices()
        .take(64)
        .last()
        .map_or(end, |(i, c)| end + i + c.len_utf8());
    KeywordMatch {
        entry_id: entry.id.clone(),
        entry_revision: entry.revision,
        date: entry.date.clone(),
        slot: entry.slot,
        field: field.into(),
        label: label.into(),
        start_offset: text[..start].encode_utf16().count(),
        end_offset: text[..end].encode_utf16().count(),
        quote: text[start..end].into(),
        excerpt: text[before..after].into(),
        excerpt_start_offset: text[..before].encode_utf16().count(),
        term,
    }
}

pub(crate) fn calculate(
    entries: Vec<Entry>,
    request: &KeywordRequest,
    keyword: &Keyword,
    method: KeywordMethod,
) -> Result<KeywordReport, Error> {
    keyword.validate()?;
    let calendar_days = request.calendar_days()?;
    let terms = keyword.terms(method);
    let mut eligible: Vec<_> = entries
        .into_iter()
        .filter(|e| e.include_in_insights && e.date >= request.from && e.date <= request.to)
        .collect();
    eligible.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then((a.slot == Slot::Evening).cmp(&(b.slot == Slot::Evening)))
    });
    let mut days = BTreeMap::<String, KeywordDay>::new();
    let mut matches = Vec::new();
    let mut source = Vec::new();
    for entry in &eligible {
        let day = days
            .entry(entry.date.clone())
            .or_insert_with(|| KeywordDay {
                date: entry.date.clone(),
                occurrences: 0,
                words: 0,
                entries: 0,
            });
        day.entries += 1;
        for (field, label, text) in fields(entry) {
            let spans = words(&text);
            day.words += spans.len();
            for (start, end, term) in occurrences(&text, &spans, &terms, keyword.case_sensitive) {
                matches.push(passage(entry, &field, &label, &text, start, end, term));
                day.occurrences += 1;
            }
            source.push((entry.id.clone(), entry.revision, field, text));
        }
    }
    let words = days.values().map(|d| d.words).sum::<usize>();
    let counts = KeywordCounts {
        occurrences: matches.len(),
        matching_entries: matches
            .iter()
            .map(|m| &m.entry_id)
            .collect::<HashSet<_>>()
            .len(),
        matching_days: matches
            .iter()
            .map(|m| &m.date)
            .collect::<HashSet<_>>()
            .len(),
        words,
        entries: eligible.len(),
        recorded_days: days.len(),
        calendar_days,
        per_thousand: (words > 0).then(|| matches.len() as f64 * 1000.0 / words as f64),
    };
    let mut source_revisions: Vec<_> = eligible
        .iter()
        .map(|e| KeywordSourceRevision {
            entry_id: e.id.clone(),
            revision: e.revision,
        })
        .collect();
    source_revisions.sort();
    Ok(KeywordReport {
        from: request.from.clone(),
        to: request.to.clone(),
        method,
        algorithm: KEYWORD_ALGORITHM.into(),
        tokenization: KEYWORD_TOKENIZATION.into(),
        normalization: normalization(keyword.case_sensitive).into(),
        offsets: KEYWORD_OFFSETS.into(),
        source: "journal".into(),
        source_fingerprint: format!("{:x}", Sha256::digest(serde_json::to_vec(&source)?)),
        source_revisions,
        counts,
        days: days.into_values().collect(),
        matches,
        suggestions: Vec::new(),
        run: None,
    })
}

pub(crate) fn count_words(text: &str) -> usize {
    words(text).len()
}
