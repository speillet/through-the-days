//! An in-memory journal for tests: it checks revisions as journal-core does, keeps weekly
//! notes, counts reads and saves, and fails on request.

use crate::app::{Entries, Store};
use chrono::{Datelike, Days, NaiveDate};
use journal_core::{
    BackupInfo, CbtEvidence, DayObservations, Entry, Error, Measure, Observation, ReadingReport,
    Slot, WeeklyReview, document_text,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashSet, VecDeque},
    path::Path,
    sync::mpsc::{self, Receiver, Sender},
};
use zeroize::Zeroizing;

#[derive(Default)]
pub struct Fixture {
    pub entries: RefCell<Vec<Entry>>,
    /// The dates read, and the ranges read as `from..to`.
    pub reads: RefCell<Vec<String>>,
    pub saves: Cell<usize>,
    /// The error every save returns, while set.
    pub failure: Cell<Option<Error>>,
    /// Whether every read fails.
    pub unreadable: Cell<bool>,
    /// The notes of each week, by its Monday, with their revision.
    pub notes: RefCell<BTreeMap<String, (String, u32)>>,
    /// How each backup started ends, in order: `None` succeeds, as does a backup without one.
    pub backup_outcomes: RefCell<VecDeque<Option<Error>>>,
    /// The passphrase of each backup started.
    pub backup_passphrases: RefCell<Vec<String>>,
    /// While set, backups started never finish, as one still being made.
    pub backup_held: Cell<bool>,
    held: RefCell<Vec<Sender<Result<BackupInfo, Error>>>>,
}

impl Fixture {
    pub fn with(entries: Vec<Entry>) -> Self {
        Self {
            entries: RefCell::new(entries),
            ..Self::default()
        }
    }

    pub fn stored(&self, date: &str, slot: Slot) -> Option<Entry> {
        self.entries
            .borrow()
            .iter()
            .find(|entry| entry.date == date && entry.slot == slot)
            .cloned()
    }

    fn read(&self, what: String) -> Result<(), Error> {
        self.reads.borrow_mut().push(what);
        if self.unreadable.get() {
            Err(Error::Storage)
        } else {
            Ok(())
        }
    }

    /// The saved entries from `from` to `to`, oldest first and Morning before Evening.
    fn between(&self, from: &str, to: &str) -> Vec<Entry> {
        let mut entries: Vec<_> = self
            .entries
            .borrow()
            .iter()
            .filter(|entry| entry.date.as_str() >= from && entry.date.as_str() <= to)
            .cloned()
            .collect();
        entries.sort_by(|a, b| (&a.date, order(a.slot)).cmp(&(&b.date, order(b.slot))));
        entries
    }

    /// Every saved entry as journal-core lists them: newest date first, Morning before Evening.
    fn listed(&self) -> Vec<Entry> {
        let mut entries = self.between("0000-00-00", "9999-99-99");
        entries.sort_by(|a, b| b.date.cmp(&a.date).then(order(a.slot).cmp(&order(b.slot))));
        entries
    }
}

/// Morning before Evening.
fn order(slot: Slot) -> u8 {
    match slot {
        Slot::Morning => 0,
        Slot::Evening => 1,
    }
}

/// The Monday and the Sunday of the week holding `date`.
fn week_of(date: &str) -> Result<(NaiveDate, NaiveDate), Error> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| Error::Date)?;
    let monday = date
        .checked_sub_days(Days::new(u64::from(date.weekday().num_days_from_monday())))
        .ok_or(Error::Date)?;
    let sunday = monday.checked_add_days(Days::new(6)).ok_or(Error::Date)?;
    Ok((monday, sunday))
}

impl Entries for Fixture {
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
        self.read(date.to_owned())?;
        Ok(self.between(date, date))
    }

    fn entries_between(&self, from: &str, to: &str) -> Result<Vec<Entry>, Error> {
        self.read(format!("{from}..{to}"))?;
        Ok(self.between(from, to))
    }

    /// The latest entries in the order journal-core lists: newest date first, Morning before
    /// Evening.
    fn recent(&self, limit: usize) -> Result<Vec<Entry>, Error> {
        self.read("recent".to_owned())?;
        let mut entries = self.listed();
        entries.truncate(limit);
        Ok(entries)
    }

    /// Every word of `text` somewhere in the entry's saved text, ignoring case; blank words
    /// find every entry, as in journal-core.
    fn search(&self, text: &str) -> Result<Vec<Entry>, Error> {
        self.read(format!("search {text}"))?;
        let words: Vec<String> = text
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect();
        if words.is_empty() {
            return Ok(self.listed());
        }
        let found: Vec<_> = self
            .listed()
            .into_iter()
            .filter(|entry| {
                let reflection = &entry.reflection;
                let mut haystack = vec![
                    entry.title.clone(),
                    document_text(&entry.document),
                    reflection.intention.clone(),
                    reflection.proud_of.clone(),
                    reflection.difficulty.clone(),
                    reflection.next_step.clone(),
                    reflection.helped.clone(),
                    reflection.learned.clone(),
                    entry.another_emotion.clone(),
                ];
                haystack.extend(entry.actions.iter().map(|action| action.text.clone()));
                haystack.extend(entry.wins.iter().map(|win| win.text.clone()));
                let haystack = haystack.join("\n").to_lowercase();
                words.iter().all(|word| haystack.contains(word.as_str()))
            })
            .collect();
        Ok(found)
    }

    fn weekly_review(&self, date: &str) -> Result<WeeklyReview, Error> {
        self.read(format!("week {date}"))?;
        let (monday, sunday) = week_of(date)?;
        let (from, to) = (monday.to_string(), sunday.to_string());
        let (notes, revision) = self.notes.borrow().get(&from).cloned().unwrap_or_default();
        let entries: Vec<_> = self
            .between(&from, &to)
            .into_iter()
            .filter(|entry| entry.include_in_insights)
            .collect();
        let measure = |value: fn(&Entry) -> Option<i32>| {
            let scores: Vec<_> = entries.iter().filter_map(value).collect();
            Measure {
                observations: scores.len(),
                recorded_days: entries
                    .iter()
                    .filter(|entry| value(entry).is_some())
                    .map(|entry| &entry.date)
                    .collect::<HashSet<_>>()
                    .len(),
                mean: (!scores.is_empty())
                    .then(|| f64::from(scores.iter().sum::<i32>()) / scores.len() as f64),
            }
        };
        let days = (0..7)
            .filter_map(|offset| monday.checked_add_days(Days::new(offset)))
            .map(|day| DayObservations {
                date: day.to_string(),
                observations: entries
                    .iter()
                    .filter(|entry| entry.date == day.to_string())
                    .map(|entry| Observation {
                        id: entry.id.clone(),
                        slot: entry.slot,
                        mood: entry.mood,
                        energy: entry.energy,
                        pride: entry.pride,
                        progress: entry.progress,
                        activity_count: (!entry.actions.is_empty()).then_some(entry.actions.len()),
                    })
                    .collect(),
            })
            .collect();
        let report = ReadingReport {
            from: from.clone(),
            to: to.clone(),
            calendar_days: 7,
            recorded_days: entries
                .iter()
                .map(|entry| &entry.date)
                .collect::<HashSet<_>>()
                .len(),
            entries: entries.len(),
            wins: entries
                .iter()
                .flat_map(|entry| &entry.wins)
                .filter(|win| win.include_in_insights)
                .count(),
            actions: entries.iter().map(|entry| entry.actions.len()).sum(),
            mood: measure(|entry| entry.mood),
            energy: measure(|entry| entry.energy),
            pride: measure(|entry| entry.pride),
            progress: measure(|entry| entry.progress),
            days,
        };
        Ok(WeeklyReview {
            week_start: from,
            week_end: to,
            notes,
            revision,
            summary: None,
            stale: false,
            report,
            cbt: CbtEvidence::default(),
        })
    }
}

impl Store for Fixture {
    fn save(&self, mut entry: Entry) -> Result<Entry, Error> {
        if let Some(error) = self.failure.get() {
            return Err(error);
        }
        let mut entries = self.entries.borrow_mut();
        let position = entries.iter().position(|saved| saved.id == entry.id);
        match position {
            Some(index) if entries[index].revision != entry.revision => {
                return Err(Error::Conflict);
            }
            None if entry.revision != 0 => return Err(Error::NotFound),
            None if entries
                .iter()
                .any(|saved| saved.date == entry.date && saved.slot == entry.slot) =>
            {
                return Err(Error::Occupied);
            }
            _ => {}
        }
        entry.revision += 1;
        match position {
            Some(index) => entries[index] = entry.clone(),
            None => entries.push(entry.clone()),
        }
        self.saves.set(self.saves.get() + 1);
        Ok(entry)
    }

    fn save_weekly_notes(
        &self,
        date: &str,
        notes: &str,
        revision: u32,
    ) -> Result<WeeklyReview, Error> {
        if let Some(error) = self.failure.get() {
            return Err(error);
        }
        // As in journal-core, the reply is read before the commit: nothing is stored when the
        // week cannot be read.
        if self.unreadable.get() {
            return Err(Error::Storage);
        }
        let (monday, _) = week_of(date)?;
        let key = monday.to_string();
        {
            let mut weeks = self.notes.borrow_mut();
            let stored = weeks.get(&key).map_or(0, |(_, revision)| *revision);
            if stored != revision {
                return Err(Error::Conflict);
            }
            weeks.insert(key, (notes.to_owned(), stored + 1));
        }
        self.saves.set(self.saves.get() + 1);
        self.weekly_review(date)
    }

    /// Answers at once with the next outcome, unless backups are held.
    fn start_backup(
        &self,
        folder: &Path,
        passphrase: Zeroizing<String>,
        now: i64,
    ) -> Result<Receiver<Result<BackupInfo, Error>>, Error> {
        self.backup_passphrases
            .borrow_mut()
            .push(passphrase.as_str().to_owned());
        let (sender, receiver) = mpsc::channel();
        if self.backup_held.get() {
            self.held.borrow_mut().push(sender);
            return Ok(receiver);
        }
        let outcome = match self.backup_outcomes.borrow_mut().pop_front().flatten() {
            Some(error) => Err(error),
            None => Ok(BackupInfo {
                path: folder.join(format!("backup-{now}.ttdbackup")),
                created_at: now,
                retention_warning: false,
            }),
        };
        let _ = sender.send(outcome);
        Ok(receiver)
    }
}
