//! What the terminal shows, and how keys move through it.
//!
//! The view follows today's journal date in the preference time zone until the person moves to
//! another date; it opens on Morning, as the desktop's Today does. At midnight an entry open,
//! saved or being typed, stays on its date, while a view with no entry open moves on to the new
//! date. Dates stay between 1 January 0001 and 31 December 9999, the range a journal date can
//! take.
//!
//! Enter opens the slot's writing in the editor and i its check-in (`checkin`). The draft is
//! created by the first input, edits are saved after a quiet moment, and Escape saves and returns
//! to reading. Writing that the light Markdown dialect cannot reproduce exactly stays read-only,
//! and the entry's check-in and other fields can still be changed: a save then carries its
//! document unchanged.

use crate::{
    autosave::SaveFailure,
    backup::{BackupNote, Backups, Step},
    checkin::{CheckIn, Request},
    editor::is_hidden_control,
    markdown::{self, MarkdownError},
    reading::{self, Reading, Tab},
    rules::{self, Visibility},
    writing::Writing,
};
use chrono::{DateTime, Days, NaiveDate, Utc};
use journal_core::{
    BackupInfo, Depth, Entry, Error, Journal, Preferences, SearchRequest, Slot, WeeklyReview,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::{
    path::Path,
    sync::mpsc::{self, Receiver},
    thread,
};
use zeroize::Zeroizing;

/// Rows moved by Page Up and Page Down.
const PAGE: u16 = 10;

/// Where entries come from: the journal, or a fixture in tests. Trashed entries are never
/// included.
pub trait Entries {
    /// The saved entries of `date` (`YYYY-MM-DD`), Morning before Evening.
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error>;
    /// The saved entries from `from` to `to`, both inclusive, oldest first.
    fn entries_between(&self, from: &str, to: &str) -> Result<Vec<Entry>, Error>;
    /// At most `limit` saved entries, the latest first.
    fn recent(&self, limit: usize) -> Result<Vec<Entry>, Error>;
    /// The saved entries holding every word of `text` anywhere in their saved text (D-017),
    /// newest first.
    fn search(&self, text: &str) -> Result<Vec<Entry>, Error>;
    /// The review of the week holding `date`: its notes and their revision, and its counts.
    fn weekly_review(&self, date: &str) -> Result<WeeklyReview, Error>;
}

impl Entries for Journal {
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
        Journal::entries_on(self, date)
    }

    fn entries_between(&self, from: &str, to: &str) -> Result<Vec<Entry>, Error> {
        Journal::entries_between(self, from, to)
    }

    fn recent(&self, limit: usize) -> Result<Vec<Entry>, Error> {
        Journal::recent(self, limit)
    }

    fn search(&self, text: &str) -> Result<Vec<Entry>, Error> {
        Journal::search(
            self,
            &SearchRequest {
                text: text.to_owned(),
                ..SearchRequest::default()
            },
        )
    }

    fn weekly_review(&self, date: &str) -> Result<WeeklyReview, Error> {
        Journal::weekly_review(self, date)
    }
}

/// Where entries are saved: the journal, or a fixture in tests.
pub trait Store: Entries {
    /// Saves `entry` as its next acknowledged revision and returns the entry as stored.
    fn save(&self, entry: Entry) -> Result<Entry, Error>;
    /// Saves the notes of the week holding `date` as the revision after `revision`, and
    /// returns the week as stored.
    fn save_weekly_notes(
        &self,
        date: &str,
        notes: &str,
        revision: u32,
    ) -> Result<WeeklyReview, Error>;
    /// Takes the journal's snapshot for a backup, then encrypts, verifies, publishes and
    /// registers it in `folder` on a worker thread, without the journal. The receiver yields
    /// the backup, or why it could not be made; a snapshot that cannot be taken is the error.
    fn start_backup(
        &self,
        folder: &Path,
        passphrase: Zeroizing<String>,
        now: i64,
    ) -> Result<Receiver<Result<BackupInfo, Error>>, Error>;
}

impl Store for Journal {
    fn save(&self, entry: Entry) -> Result<Entry, Error> {
        Journal::save(self, entry)
    }

    fn save_weekly_notes(
        &self,
        date: &str,
        notes: &str,
        revision: u32,
    ) -> Result<WeeklyReview, Error> {
        Journal::save_weekly_notes(self, date, notes, revision)
    }

    fn start_backup(
        &self,
        folder: &Path,
        passphrase: Zeroizing<String>,
        now: i64,
    ) -> Result<Receiver<Result<BackupInfo, Error>>, Error> {
        let snapshot = self.backup_snapshot()?;
        let folder = folder.to_path_buf();
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("backup".into())
            .spawn(move || {
                let _ = sender.send(snapshot.publish(&folder, &passphrase, now));
            })
            .map_err(|_| Error::Backup)?;
        Ok(receiver)
    }
}

/// Whether the session goes on after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Continue,
    /// Control-L: draw the whole screen again, for example after the terminal measured a glyph
    /// differently from diary.
    Redraw,
    Quit,
}

/// A message about the slot shown, until the next key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// What completion still needs.
    Completion(String),
    /// A change of depth or completion could not be saved. After a conflict the saved version is
    /// read again, since nothing typed is at stake.
    ChangeNotSaved { reloaded: bool },
    /// The writing or the check-in could not be saved when the person asked to quit.
    QuitUnsaved,
    /// Quick Check-in asks only for scores, which are hidden.
    NoCheckIn,
    /// What Back up now made, or why it cannot be made here.
    Backup(String),
}

impl Notice {
    pub fn message(&self) -> &str {
        match self {
            Self::Completion(explanation) => explanation,
            Self::ChangeNotSaved { reloaded: true } => {
                "This entry changed since diary read it, so the change was not saved. The saved version is shown now; try again."
            }
            Self::ChangeNotSaved { reloaded: false } => {
                "The change could not be saved. Check the available disk space, then try again."
            }
            Self::QuitUnsaved => {
                "Your changes could not be saved. Press Control-Q again to quit without them, or any other key to stay."
            }
            Self::NoCheckIn => {
                "Quick Check-in asks only for scores, and scores are hidden. Press d to choose another writing depth."
            }
            Self::Backup(text) => text,
        }
    }

    /// Whether the notice reports a failure rather than explaining.
    pub fn is_failure(&self) -> bool {
        !matches!(
            self,
            Self::Completion(_) | Self::NoCheckIn | Self::Backup(_)
        )
    }
}

/// The state of the terminal view.
pub struct App {
    today: NaiveDate,
    date: NaiveDate,
    slot: Slot,
    /// The date shown was reached as today's, not chosen; at midnight a view with no entry
    /// open then moves on to the new date.
    follow_today: bool,
    entries: Vec<Entry>,
    /// Slots of the date shown whose writing the terminal cannot reproduce exactly.
    read_only: Vec<Slot>,
    read_failed: bool,
    scroll: u16,
    max_scroll: u16,
    help: bool,
    visibility: Visibility,
    preferences_unreadable: bool,
    /// The time zone recorded by a new draft.
    time_zone: String,
    default_depth: Depth,
    /// The measures the person chose to see in timelines, in the desktop's order.
    timeline_metrics: Vec<String>,
    /// The depth chosen before the slot's first input; it becomes the new draft's depth.
    pending_depth: Option<Depth>,
    /// The editor, while the person writes.
    writing: Option<Writing>,
    /// The check-in, while the person answers it.
    check_in: Option<CheckIn>,
    /// The reading views: recent entries, the calendar, search and the week. Their state
    /// stays while the day view is shown.
    reading: Reading,
    /// Whether the reading views are shown.
    browsing: bool,
    notice: Option<Notice>,
    /// Today's backup when diary quits, and Back up now.
    backups: Backups,
    /// What to say about backups once diary has closed, set when the person quits.
    closing: Option<BackupNote>,
    /// After a failed save on quit, the next Control-Q quits without saving.
    quit_armed: bool,
}

impl App {
    pub fn new(
        preferences: &Preferences,
        preferences_unreadable: bool,
        now: DateTime<Utc>,
    ) -> Self {
        let today = journal_date(preferences, now);
        let time_zone = if preferences.journal_date(now).is_ok() {
            preferences.time_zone.clone()
        } else {
            Preferences::default().time_zone
        };
        Self {
            today,
            date: today,
            slot: Slot::Morning,
            follow_today: true,
            entries: Vec::new(),
            read_only: Vec::new(),
            read_failed: false,
            scroll: 0,
            max_scroll: 0,
            help: false,
            visibility: rules::visibility(preferences),
            preferences_unreadable,
            time_zone,
            default_depth: preferences.default_depth,
            timeline_metrics: preferences.timeline_metrics.clone(),
            pending_depth: None,
            writing: None,
            check_in: None,
            reading: Reading::new(today, today),
            browsing: false,
            notice: None,
            backups: Backups::default(),
            closing: None,
            quit_armed: false,
        }
    }

    /// The session's backup settings: the backup plan, where it is stored and the Keychain
    /// store. Without them, no backup folder is chosen.
    pub fn with_backups(mut self, backups: Backups) -> Self {
        self.backups = backups;
        self
    }

    /// Reads the entries of the date shown.
    pub fn load(&mut self, source: &impl Entries) {
        match source.entries_on(&self.date_key()) {
            Ok(entries) => {
                self.entries = entries;
                self.read_failed = false;
            }
            Err(_) => {
                self.entries.clear();
                self.read_failed = true;
            }
        }
        self.refresh_read_only();
        self.scroll = 0;
    }

    /// Applies one key.
    pub fn handle(&mut self, key: KeyEvent, now: DateTime<Utc>, store: &impl Store) -> Control {
        if key.kind == KeyEventKind::Release {
            return Control::Continue;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if control && matches!(key.code, KeyCode::Char('c' | 'q')) {
            return self.quit(now, store);
        }
        if control && key.code == KeyCode::Char('l') {
            return Control::Redraw;
        }
        self.quit_armed = false;
        self.notice = None;
        // A backup under way is drawn over everything and takes every key.
        if self.backups.flow().is_some() {
            return self.handle_backup(key, now, store);
        }
        if self.writing.is_some() {
            self.handle_writing(key, now, store);
            return Control::Continue;
        }
        if self.check_in.is_some() {
            self.handle_check_in(key, now, store);
            return Control::Continue;
        }
        if self.browsing {
            return self.handle_reading(key, now, store);
        }
        // Day view keys are plain keys. Control and Option combinations, which arrive from
        // other habits such as Control-D or Option-arrows, do nothing rather than change the
        // entry.
        if key.kind != KeyEventKind::Press
            || key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return Control::Continue;
        }
        match key.code {
            KeyCode::Char('q') => return self.quit(now, store),
            KeyCode::Esc if self.help => self.help = false,
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Enter => self.start_writing(),
            KeyCode::Char('i') => self.open_check_in(),
            KeyCode::Char('b') => self.back_up_now(now, store),
            KeyCode::Char('r') => self.open_reading(None, store),
            KeyCode::Char('/') => self.open_reading(Some(Tab::Search), store),
            KeyCode::Char('d') => self.change_depth(store),
            KeyCode::Char('c') => self.toggle_completion(store),
            KeyCode::Left | KeyCode::Char('h') => self.move_by(-1, store),
            KeyCode::Right | KeyCode::Char('l') => self.move_by(1, store),
            KeyCode::Char('t') => self.go_today(store),
            KeyCode::Tab | KeyCode::BackTab => self.choose(self.other_slot(), store),
            KeyCode::Char('m') => self.choose(Slot::Morning, store),
            KeyCode::Char('e') => self.choose(Slot::Evening, store),
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.scroll_to(self.scroll.saturating_add(1)),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(PAGE),
            KeyCode::PageDown => self.scroll_to(self.scroll.saturating_add(PAGE)),
            KeyCode::Home | KeyCode::Char('g') => self.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => self.scroll = self.max_scroll,
            _ => {}
        }
        Control::Continue
    }

    /// Inserts pasted text in the editor, the check-in's focused field, the search words or the
    /// weekly notes. Like a typed key, a paste ends a pending request to quit without saving.
    pub fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        if self.backups.flow().is_some() {
            self.backups.paste(text);
        } else if let Some(writing) = self.writing.as_mut() {
            writing.paste(text, now);
        } else if let Some(check_in) = self.check_in.as_mut() {
            check_in.paste(text, now);
        } else if self.browsing {
            self.reading.paste(text, now);
        } else {
            return;
        }
        self.quit_armed = false;
        self.notice = None;
    }

    /// Follows a backup under way, saves writing and answers whose quiet moment has passed,
    /// and follows the journal date across midnight in the preference time zone, as the
    /// desktop's Today view does: an entry open, saved or being typed, stays on its date, and a
    /// view with no entry open moves on to the new date with the same slot, keeping an empty
    /// editor or check-in open. Returns [`Control::Quit`] once the backup made as diary quits
    /// is done.
    pub fn tick(
        &mut self,
        now: DateTime<Utc>,
        preferences: &Preferences,
        store: &impl Store,
    ) -> Control {
        match self.backups.poll(store, now) {
            Step::Continue => {}
            Step::Back(text) => self.notice = text.map(Notice::Backup),
            Step::Quit(note) => {
                self.closing = Some(note);
                return Control::Quit;
            }
        }
        if self
            .writing
            .as_ref()
            .is_some_and(|writing| writing.due(now))
        {
            self.save_writing(store);
        }
        if self
            .check_in
            .as_ref()
            .is_some_and(|check_in| check_in.due(now))
        {
            self.save_check_in(store);
        }
        if self.reading.due(now) {
            self.reading.save(store);
        }
        if self.browsing && self.reading.search_due(now) {
            self.reading.run_search(store);
        }
        self.today = journal_date(preferences, now);
        if self.browsing {
            self.reading.follow(self.today, store);
        }
        let typed = self.writing.as_ref().is_some_and(Writing::is_dirty)
            || self.check_in.as_ref().is_some_and(CheckIn::is_dirty);
        if self.stale() && self.entry().is_none() && !typed {
            let writing = self.writing.take().is_some();
            let check_in = self.check_in.take().is_some();
            self.date = self.today;
            self.leave_slot();
            self.load(store);
            if writing {
                self.start_writing();
            }
            if check_in {
                self.open_check_in();
            }
        }
        Control::Continue
    }

    /// Saves writing, answers and weekly notes not saved yet; returns whether everything typed
    /// is saved.
    pub fn flush(&mut self, store: &impl Store) -> bool {
        let writing = self.save_writing(store);
        let check_in = self.save_check_in(store);
        self.reading.save(store) && check_in && writing
    }

    /// Records how far the drawn content can scroll, keeping the position within it.
    pub fn set_max_scroll(&mut self, max_scroll: u16) {
        self.max_scroll = max_scroll;
        self.scroll = self.scroll.min(max_scroll);
    }

    pub fn today(&self) -> NaiveDate {
        self.today
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn slot(&self) -> Slot {
        self.slot
    }

    /// The entry of the slot shown, if one is saved.
    pub fn entry(&self) -> Option<&Entry> {
        self.entry_in(self.slot)
    }

    /// The saved entry of `slot` on the date shown.
    pub fn entry_in(&self, slot: Slot) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.slot == slot)
    }

    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    pub fn scroll(&self) -> u16 {
        self.scroll
    }

    pub fn help(&self) -> bool {
        self.help
    }

    /// What the preferences show; Gentle view hides scores, durations and completion.
    pub fn visibility(&self) -> Visibility {
        self.visibility
    }

    /// Scores stay hidden in Gentle view and when the person turned scores off.
    pub fn scores_hidden(&self) -> bool {
        !self.visibility.scores
    }

    pub fn preferences_unreadable(&self) -> bool {
        self.preferences_unreadable
    }

    /// The measures shown in the weekly review, as the person chose for timelines.
    pub fn timeline_metrics(&self) -> &[String] {
        &self.timeline_metrics
    }

    /// The editor, while the person writes.
    pub fn writing(&self) -> Option<&Writing> {
        self.writing.as_ref()
    }

    /// The check-in, while the person answers it.
    pub fn check_in(&self) -> Option<&CheckIn> {
        self.check_in.as_ref()
    }

    /// The session's backups and the backup under way.
    pub fn backups(&self) -> &Backups {
        &self.backups
    }

    /// What to say about backups once diary has closed, after the person quit.
    pub fn closing(&self) -> Option<&BackupNote> {
        self.closing.as_ref()
    }

    /// The reading views.
    pub fn reading(&self) -> &Reading {
        &self.reading
    }

    /// Whether the reading views are shown.
    pub fn browsing(&self) -> bool {
        self.browsing
    }

    /// Why the writing, the answers or the notes on screen could not be saved, until a save
    /// succeeds.
    pub fn save_failure(&self) -> Option<SaveFailure> {
        self.writing
            .as_ref()
            .and_then(Writing::failure)
            .or_else(|| self.check_in.as_ref().and_then(CheckIn::failure))
            .or_else(|| self.reading.failure())
    }

    /// The save failure's explanation, for the writing, the answers or the notes.
    pub fn save_failure_message(&self) -> Option<&'static str> {
        if let Some(failure) = self.writing.as_ref().and_then(Writing::failure) {
            return Some(failure.message());
        }
        if let Some(failure) = self.check_in.as_ref().and_then(CheckIn::failure) {
            return Some(failure.answers_message());
        }
        self.reading.failure().map(SaveFailure::notes_message)
    }

    /// Whether the slot's writing is read-only here.
    pub fn read_only(&self) -> bool {
        self.read_only.contains(&self.slot)
    }

    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    /// The depth of the slot's entry, or the one its draft will take.
    pub fn depth(&self) -> Depth {
        self.entry().map_or_else(
            || self.pending_depth.unwrap_or(self.default_depth),
            |entry| entry.depth,
        )
    }

    /// The desktop's save state: Couldn't save from a failed save until one succeeds, Saving…
    /// while typed text waits, Saved for a saved entry, and nothing before the first input.
    /// In the reading views, it is the weekly notes'.
    pub fn save_state(&self) -> &'static str {
        if self.browsing {
            return self.reading.save_state();
        }
        let typed = self.writing.as_ref().is_some_and(Writing::is_dirty)
            || self.check_in.as_ref().is_some_and(CheckIn::is_dirty);
        if self.save_failure().is_some() {
            "Couldn't save"
        } else if typed {
            "Saving…"
        } else if self.entry().is_some() {
            "Saved"
        } else {
            ""
        }
    }

    /// Today moved on, at midnight or with a new time zone, while the date shown was today's.
    fn stale(&self) -> bool {
        self.follow_today && self.date != self.today
    }

    fn date_key(&self) -> String {
        self.date.format("%Y-%m-%d").to_string()
    }

    fn other_slot(&self) -> Slot {
        match self.slot {
            Slot::Morning => Slot::Evening,
            Slot::Evening => Slot::Morning,
        }
    }

    /// Shows `slot`. On a date left over from before midnight, an empty slot would hold a new
    /// entry, and a new entry belongs to today, so the view moves on to today.
    fn choose(&mut self, slot: Slot, source: &impl Entries) {
        if slot == self.slot {
            return;
        }
        self.slot = slot;
        self.scroll = 0;
        self.leave_slot();
        if self.stale() && self.entry().is_none() {
            self.date = self.today;
            self.load(source);
        }
    }

    /// Forgets what belonged to the slot that was shown.
    fn leave_slot(&mut self) {
        self.pending_depth = None;
    }

    fn scroll_to(&mut self, scroll: u16) {
        self.scroll = scroll.min(self.max_scroll);
    }

    fn move_by(&mut self, days: i64, source: &impl Entries) {
        let moved = if days < 0 {
            self.date.checked_sub_days(Days::new(days.unsigned_abs()))
        } else {
            self.date.checked_add_days(Days::new(days.unsigned_abs()))
        };
        let Some(date) = moved.filter(|date| (first_date()..=last_date()).contains(date)) else {
            return;
        };
        self.date = date;
        self.follow_today = date == self.today;
        self.leave_slot();
        self.load(source);
    }

    fn go_today(&mut self, source: &impl Entries) {
        self.follow_today = true;
        if self.date != self.today {
            self.date = self.today;
            self.leave_slot();
            self.load(source);
        }
    }

    fn refresh_read_only(&mut self) {
        self.read_only = self
            .entries
            .iter()
            .filter(|entry| editable_text(entry).is_none())
            .map(|entry| entry.slot)
            .collect();
    }

    /// Opens the editor on the slot's writing, unless it is read-only here.
    fn start_writing(&mut self) {
        if self.read_failed || self.read_only() {
            return;
        }
        let text = self.entry().and_then(editable_text).unwrap_or_default();
        self.writing = Some(Writing::new(&text));
        self.help = false;
    }

    /// Opens the check-in of the slot shown, its saved answers or a draft that the first answer
    /// creates.
    fn open_check_in(&mut self) {
        if self.read_failed {
            return;
        }
        let blank = Entry::draft_in(&self.date_key(), self.slot, &self.time_zone, self.depth());
        match CheckIn::new(self.entry().cloned(), blank, self.visibility.scores) {
            Some(check_in) => {
                self.check_in = Some(check_in);
                self.help = false;
            }
            None => self.notice = Some(Notice::NoCheckIn),
        }
    }

    /// Opens the reading views on `tab`, or on the one shown last.
    fn open_reading(&mut self, tab: Option<Tab>, source: &impl Entries) {
        self.reading.open(tab, self.date, self.today, source);
        self.browsing = true;
        self.help = false;
    }

    /// Keys in the reading views. Quitting and the keys list stay as in the day view while
    /// nothing is typed, and Enter on an entry or a day shows it in the day view.
    fn handle_reading(&mut self, key: KeyEvent, now: DateTime<Utc>, store: &impl Store) -> Control {
        let plain = !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        if plain && !self.reading.typing() {
            match key.code {
                KeyCode::Char('q') => return self.quit(now, store),
                KeyCode::Char('?') => {
                    self.help = !self.help;
                    return Control::Continue;
                }
                KeyCode::Esc if self.help => {
                    self.help = false;
                    return Control::Continue;
                }
                _ => {}
            }
        }
        match self.reading.input(key, now, self.today, store) {
            reading::Request::Nothing => {}
            reading::Request::Close => {
                self.browsing = false;
                self.reading.left_on(self.date);
            }
            reading::Request::Open(date, slot) => {
                self.browsing = false;
                self.show(date, slot, store);
                self.reading.left_on(date);
            }
        }
        // The keys list never covers a field being typed in, nor follows to the day view.
        if !self.browsing || self.reading.typing() {
            self.help = false;
        }
        Control::Continue
    }

    /// Shows `date` and `slot` in the day view.
    fn show(&mut self, date: NaiveDate, slot: Slot, source: &impl Entries) {
        self.date = date;
        self.slot = slot;
        self.follow_today = date == self.today;
        self.leave_slot();
        self.load(source);
    }

    fn handle_check_in(&mut self, key: KeyEvent, now: DateTime<Utc>, store: &impl Store) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => {
                if self.save_check_in(store) {
                    self.check_in = None;
                }
            }
            KeyCode::Char('s') if control => {
                self.save_check_in(store);
            }
            KeyCode::Char('r') if control => self.reload_check_in(store),
            _ => {
                let request = self
                    .check_in
                    .as_mut()
                    .map_or(Request::Nothing, |check_in| check_in.input(key, now));
                if request == Request::Write && self.save_check_in(store) {
                    self.check_in = None;
                    self.start_writing();
                }
            }
        }
    }

    /// After a conflict, replaces the answers on screen with the saved ones.
    fn reload_check_in(&mut self, source: &impl Entries) {
        let conflict = self
            .check_in
            .as_ref()
            .is_some_and(|check_in| check_in.failure() == Some(SaveFailure::Conflict));
        if !conflict {
            return;
        }
        self.load(source);
        let saved = self.entry().cloned();
        if let Some(check_in) = self.check_in.as_mut() {
            check_in.reload(saved);
        }
    }

    /// Saves the answers when they changed; returns whether they are saved. A failure keeps
    /// them on screen.
    fn save_check_in(&mut self, store: &impl Store) -> bool {
        let Some(check_in) = self
            .check_in
            .as_mut()
            .filter(|check_in| check_in.is_dirty())
        else {
            return true;
        };
        let Some(entry) = check_in.unsaved() else {
            // Changed back to what is saved.
            check_in.mark_saved(None);
            return true;
        };
        let outcome = self.store(entry, store);
        let stored = self.entry().cloned();
        let Some(check_in) = self.check_in.as_mut() else {
            return true;
        };
        match outcome {
            Ok(()) => {
                check_in.mark_saved(stored);
                true
            }
            Err(failure) => {
                check_in.mark_failed(failure);
                false
            }
        }
    }

    fn handle_writing(&mut self, key: KeyEvent, now: DateTime<Utc>, store: &impl Store) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => {
                if self.save_writing(store) {
                    self.writing = None;
                }
            }
            KeyCode::Char('s') if control => {
                self.save_writing(store);
            }
            KeyCode::Char('r') if control => self.reload(store),
            _ => {
                if let Some(writing) = self.writing.as_mut() {
                    writing.input(key, now);
                }
            }
        }
    }

    /// After a conflict, replaces the typed text with the saved version.
    fn reload(&mut self, source: &impl Entries) {
        let conflict = self
            .writing
            .as_ref()
            .is_some_and(|writing| writing.failure() == Some(SaveFailure::Conflict));
        if conflict {
            self.writing = None;
            self.load(source);
            self.start_writing();
        }
    }

    /// Quits once writing, answers and notes are saved, or after a second Control-Q leaves
    /// them, making today's backup first when it is due (D-037). Quitting while a backup is
    /// under way leaves it unmade, with the plan unchanged.
    fn quit(&mut self, now: DateTime<Utc>, store: &impl Store) -> Control {
        let today = self.backup_date(now);
        if let Some(note) = self.backups.abandon(&today) {
            self.closing = Some(note);
            return Control::Quit;
        }
        if !(self.quit_armed || self.flush(store)) {
            self.quit_armed = true;
            self.notice = Some(Notice::QuitUnsaved);
            return Control::Continue;
        }
        match self.backups.at_quit(&today, store, now) {
            Step::Quit(note) => {
                self.closing = Some(note);
                Control::Quit
            }
            // The backup is drawn over the journal, which stays as it was: Escape returns to
            // it, unsaved text included.
            Step::Continue => {
                self.quit_armed = false;
                self.notice = None;
                self.help = false;
                Control::Continue
            }
            Step::Back(text) => {
                self.notice = text.map(Notice::Backup);
                Control::Continue
            }
        }
    }

    /// Back up now, from the day view, whatever the daily schedule says.
    fn back_up_now(&mut self, now: DateTime<Utc>, store: &impl Store) {
        let today = self.backup_date(now);
        match self.backups.now(&today, store, now) {
            Step::Back(text) => self.notice = text.map(Notice::Backup),
            Step::Continue | Step::Quit(_) => self.help = false,
        }
    }

    /// Keys while a backup is under way.
    fn handle_backup(&mut self, key: KeyEvent, now: DateTime<Utc>, store: &impl Store) -> Control {
        match self.backups.input(key, store, now) {
            Step::Continue => {}
            Step::Back(text) => self.notice = text.map(Notice::Backup),
            Step::Quit(note) => {
                self.closing = Some(note);
                return Control::Quit;
            }
        }
        Control::Continue
    }

    /// The journal date a backup made now counts for, in the preference time zone, as the
    /// desktop's due rule reads it.
    fn backup_date(&self, now: DateTime<Utc>) -> String {
        let preferences = Preferences {
            time_zone: self.time_zone.clone(),
            ..Preferences::default()
        };
        journal_date(&preferences, now)
            .format("%Y-%m-%d")
            .to_string()
    }

    /// Saves the editor's text when it changed; returns whether it is saved. Text that did not
    /// change is never written again, so opening and closing the editor leaves the entry as it
    /// was. A failure keeps the text.
    fn save_writing(&mut self, store: &impl Store) -> bool {
        let Some(text) = self
            .writing
            .as_ref()
            .filter(|writing| writing.is_dirty())
            .map(Writing::text)
        else {
            return true;
        };
        let outcome = self.save_text(&text, store);
        let Some(writing) = self.writing.as_mut() else {
            return true;
        };
        match outcome {
            Ok(()) => {
                writing.mark_saved(text);
                true
            }
            Err(failure) => {
                writing.mark_failed(failure);
                false
            }
        }
    }

    fn save_text(&mut self, text: &str, store: &impl Store) -> Result<(), SaveFailure> {
        let document = markdown::parse(text).map_err(|error| match error {
            MarkdownError::TooDeep => SaveFailure::TooDeep,
        })?;
        let entry = match self.entry() {
            Some(entry) if entry.document == document => return Ok(()),
            Some(entry) => Entry {
                document,
                ..entry.clone()
            },
            // Nothing typed yet: no draft.
            None if text.is_empty() => return Ok(()),
            None => Entry {
                document,
                ..Entry::draft_in(&self.date_key(), self.slot, &self.time_zone, self.depth())
            },
        };
        self.store(entry, store)
    }

    /// Cycles the writing depth; a saved entry is saved with its new depth.
    fn change_depth(&mut self, store: &impl Store) {
        if self.read_failed {
            return;
        }
        let depth = rules::next_depth(self.depth());
        match self.entry().cloned() {
            Some(entry) => self.save_change(Entry { depth, ..entry }, store),
            None => self.pending_depth = Some(depth),
        }
    }

    /// Marks the entry complete, or back to draft. Completion is never automatic, and an entry
    /// without what completion needs stays a draft with an explanation.
    fn toggle_completion(&mut self, store: &impl Store) {
        if !self.visibility.completion_prompts || self.read_failed {
            return;
        }
        match self.entry().cloned() {
            Some(entry) if entry.complete || entry.can_complete() => {
                let complete = !entry.complete;
                self.save_change(Entry { complete, ..entry }, store);
            }
            entry => {
                self.notice = Some(Notice::Completion(rules::completion_explanation(
                    entry.as_ref(),
                    self.visibility.scores,
                    rules::TERMINAL_HIDDEN_SCORES,
                )));
            }
        }
    }

    fn save_change(&mut self, entry: Entry, store: &impl Store) {
        if let Err(failure) = self.store(entry, store) {
            let reloaded = failure == SaveFailure::Conflict && {
                self.load(store);
                !self.read_failed
            };
            self.notice = Some(Notice::ChangeNotSaved { reloaded });
        }
    }

    /// Saves `entry` and keeps the stored revision.
    fn store(&mut self, entry: Entry, store: &impl Store) -> Result<(), SaveFailure> {
        let saved = store.save(entry).map_err(|error| match error {
            Error::Conflict | Error::NotFound | Error::Occupied => SaveFailure::Conflict,
            _ => SaveFailure::Storage,
        })?;
        self.entries.retain(|entry| entry.slot != saved.slot);
        self.entries.push(saved);
        self.refresh_read_only();
        self.pending_depth = None;
        Ok(())
    }
}

/// The entry's writing as light Markdown, when the terminal reproduces it exactly and can show
/// every character of it.
pub fn editable_text(entry: &Entry) -> Option<String> {
    markdown::editable_text(&entry.document).filter(|text| !text.chars().any(is_hidden_control))
}

/// The first journal date: 1 January 0001.
pub fn first_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(1, 1, 1).unwrap_or(NaiveDate::MIN)
}

/// The last journal date: 31 December 9999.
pub fn last_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(9999, 12, 31).unwrap_or(NaiveDate::MAX)
}

/// Today's journal date in the preference time zone, falling back to the default time zone and
/// then to UTC when a stored zone cannot be used.
fn journal_date(preferences: &Preferences, now: DateTime<Utc>) -> NaiveDate {
    preferences
        .journal_date(now)
        .or_else(|_| Preferences::default().journal_date(now))
        .ok()
        .and_then(|date| NaiveDate::parse_from_str(&date, "%Y-%m-%d").ok())
        .unwrap_or_else(|| now.date_naive())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{App, Control, Notice};
    use crate::{
        backup::{BackupNote, Backups, NOT_SET_UP, SETTINGS_UNREADABLE},
        fixture::Fixture,
        reading::{SEARCH_DELAY, Tab},
        writing::{AUTOSAVE_DELAY, SaveFailure},
    };
    use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
    use journal_core::{Depth, Entry, Error, Preferences, Slot};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use serde_json::{Value, json};

    fn at(instant: &str) -> DateTime<Utc> {
        instant.parse().unwrap()
    }

    fn now() -> DateTime<Utc> {
        at("2026-12-03T09:00:00Z")
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn control(character: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
    }

    fn type_text(app: &mut App, text: &str, fixture: &Fixture) {
        for character in text.chars() {
            let code = if character == '\n' {
                KeyCode::Enter
            } else {
                KeyCode::Char(character)
            };
            app.handle(key(code), now(), fixture);
        }
    }

    fn auckland() -> Preferences {
        Preferences {
            time_zone: "Pacific/Auckland".into(),
            ..Preferences::default()
        }
    }

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn paragraph(text: &str) -> Value {
        json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [{"type": "text", "text": text}]}
        ]})
    }

    fn saved(date: &str, slot: Slot, text: &str) -> Entry {
        let mut entry = Entry::draft(date, slot);
        entry.document = paragraph(text);
        entry.revision = 1;
        entry
    }

    fn app(fixture: &Fixture) -> App {
        let mut app = App::new(&Preferences::default(), false, now());
        app.load(fixture);
        app
    }

    #[test]
    fn the_view_opens_on_today_in_the_preference_time_zone_and_on_morning() {
        // 23:30 in Paris on 2 December, already 3 December in Auckland.
        let now = at("2026-12-02T22:30:00Z");
        let app = App::new(&auckland(), false, now);
        assert_eq!(app.today(), date("2026-12-03"));
        assert_eq!(app.date(), date("2026-12-03"));
        assert_eq!(app.slot(), Slot::Morning);
    }

    #[test]
    fn keys_move_between_days_and_slots_and_back_to_today() {
        let fixture = Fixture::with(vec![Entry::draft("2026-12-02", Slot::Evening)]);
        let mut app = app(&fixture);
        assert!(app.entry().is_none());
        app.handle(key(KeyCode::Left), now(), &fixture);
        assert_eq!(app.date(), date("2026-12-02"));
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert_eq!(app.slot(), Slot::Evening);
        assert_eq!(app.entry().unwrap().date, "2026-12-02");
        app.handle(key(KeyCode::Char('m')), now(), &fixture);
        assert_eq!(app.slot(), Slot::Morning);
        app.handle(key(KeyCode::Right), now(), &fixture);
        app.handle(key(KeyCode::Right), now(), &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        app.handle(key(KeyCode::Char('t')), now(), &fixture);
        assert_eq!(app.date(), date("2026-12-03"));
        assert_eq!(
            *fixture.reads.borrow(),
            [
                "2026-12-03",
                "2026-12-02",
                "2026-12-03",
                "2026-12-04",
                "2026-12-03"
            ]
        );
    }

    #[test]
    fn dates_stop_at_the_first_and_last_journal_dates() {
        let fixture = Fixture::default();
        let first = at("0001-01-01T12:00:00Z");
        let mut app = App::new(&Preferences::default(), false, first);
        app.handle(key(KeyCode::Left), first, &fixture);
        assert_eq!(app.date(), date("0001-01-01"));
        let last = at("9999-12-31T12:00:00Z");
        let mut app = App::new(&Preferences::default(), false, last);
        app.handle(key(KeyCode::Right), last, &fixture);
        assert_eq!(app.date(), date("9999-12-31"));
    }

    /// terminal-journal — Writing first in the terminal / Entry open across midnight.
    #[test]
    fn the_view_follows_today_across_midnight_until_another_date_is_chosen() {
        let fixture = Fixture::default();
        let preferences = auckland();
        let mut app = App::new(&preferences, false, at("2026-12-03T10:59:00Z"));
        app.tick(at("2026-12-03T11:00:00Z"), &preferences, &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        app.handle(key(KeyCode::Left), now(), &fixture);
        app.tick(at("2026-12-04T11:00:00Z"), &preferences, &fixture);
        assert_eq!(app.today(), date("2026-12-05"));
        assert_eq!(app.date(), date("2026-12-03"));
    }

    /// terminal-journal — Writing first in the terminal / Entry open across midnight.
    #[test]
    fn an_entry_open_across_midnight_stays_on_its_date() {
        let fixture = Fixture::default();
        let preferences = auckland();
        let before = at("2026-12-03T10:59:00Z");
        let mut app = App::new(&preferences, false, before);
        app.load(&fixture);
        app.handle(key(KeyCode::Enter), before, &fixture);
        app.handle(key(KeyCode::Char('a')), before, &fixture);
        app.tick(at("2026-12-03T11:00:00Z"), &preferences, &fixture);
        assert_eq!(app.today(), date("2026-12-04"));
        assert_eq!(app.date(), date("2026-12-03"));
        assert!(fixture.stored("2026-12-03", Slot::Morning).is_some());
        app.handle(key(KeyCode::Esc), before, &fixture);
        assert_eq!(app.date(), date("2026-12-03"));
        assert!(fixture.stored("2026-12-04", Slot::Morning).is_none());
    }

    /// terminal-journal — Writing first in the terminal / Entry open across midnight. An editor
    /// opened just before midnight with nothing typed holds no entry yet, so it moves on with
    /// the view, as on the desktop: the first words belong to the new date.
    #[test]
    fn an_empty_editor_moves_on_to_the_new_date_at_midnight() {
        let fixture = Fixture::default();
        let preferences = auckland();
        let before = at("2026-12-03T10:59:30Z");
        let mut app = App::new(&preferences, false, before);
        app.load(&fixture);
        app.handle(key(KeyCode::Enter), before, &fixture);
        app.tick(at("2026-12-03T11:00:30Z"), &preferences, &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        assert!(app.writing().is_some());
        app.handle(key(KeyCode::Char('a')), now(), &fixture);
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(fixture.stored("2026-12-04", Slot::Morning).is_some());
        assert!(fixture.stored("2026-12-03", Slot::Morning).is_none());
    }

    /// terminal-journal — Writing first in the terminal / Entry open across midnight. After
    /// writing across midnight, the entry stays on its date, and an empty slot chosen there
    /// opens on today, where a new entry belongs.
    #[test]
    fn an_empty_slot_chosen_on_a_day_left_from_before_midnight_opens_on_today() {
        let fixture = Fixture::default();
        let preferences = auckland();
        let before = at("2026-12-03T10:59:00Z");
        let mut app = App::new(&preferences, false, before);
        app.load(&fixture);
        app.handle(key(KeyCode::Tab), before, &fixture);
        app.handle(key(KeyCode::Enter), before, &fixture);
        app.handle(key(KeyCode::Char('a')), before, &fixture);
        app.tick(at("2026-12-03T11:00:00Z"), &preferences, &fixture);
        app.handle(key(KeyCode::Esc), before, &fixture);
        assert_eq!(app.date(), date("2026-12-03"));
        assert!(fixture.stored("2026-12-03", Slot::Evening).is_some());
        app.handle(key(KeyCode::Char('m')), before, &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        assert_eq!(app.slot(), Slot::Morning);
        // A slot with an entry on the day shown stays on it.
        app.handle(key(KeyCode::Left), before, &fixture);
        app.handle(key(KeyCode::Char('t')), before, &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
    }

    /// terminal-journal — Writing first in the terminal / Entry open across midnight. A saved
    /// entry on screen is open, as on the desktop, so it stays on its date.
    #[test]
    fn a_saved_entry_on_screen_stays_on_its_date_at_midnight() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Coffee.")]);
        let preferences = auckland();
        let mut app = App::new(&preferences, false, at("2026-12-03T10:59:00Z"));
        app.load(&fixture);
        app.tick(at("2026-12-03T11:00:00Z"), &preferences, &fixture);
        assert_eq!(app.today(), date("2026-12-04"));
        assert_eq!(app.date(), date("2026-12-03"));
        assert_eq!(app.save_state(), "Saved");
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        assert_eq!(app.slot(), Slot::Evening);
    }

    /// The terminal has no settings of its own, so the hidden-scores note points to Through the
    /// Days.
    #[test]
    fn hidden_scores_are_shown_again_in_through_the_days() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Coffee.")]);
        let preferences = Preferences {
            show_scores: false,
            ..Preferences::default()
        };
        let mut app = App::new(&preferences, false, now());
        app.load(&fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert!(app.notice().unwrap().message().ends_with(
            "Scores are hidden at the moment; you can show them in Through the Days, in Settings, under Writing."
        ));
    }

    #[test]
    fn scrolling_stays_within_the_drawn_content() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.set_max_scroll(3);
        for _ in 0..5 {
            app.handle(key(KeyCode::Down), now(), &fixture);
        }
        assert_eq!(app.scroll(), 3);
        app.handle(key(KeyCode::Home), now(), &fixture);
        assert_eq!(app.scroll(), 0);
        app.handle(key(KeyCode::End), now(), &fixture);
        assert_eq!(app.scroll(), 3);
        app.set_max_scroll(1);
        assert_eq!(app.scroll(), 1);
    }

    #[test]
    fn q_and_control_keys_quit_and_help_toggles() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        assert_eq!(
            app.handle(key(KeyCode::Char('?')), now(), &fixture),
            Control::Continue
        );
        assert!(app.help());
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(!app.help());
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Quit
        );
        assert_eq!(app.handle(control('c'), now(), &fixture), Control::Quit);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
    }

    #[test]
    fn gentle_view_and_the_scores_preference_hide_scores() {
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let hidden = Preferences {
            show_scores: false,
            ..Preferences::default()
        };
        assert!(App::new(&gentle, false, now()).scores_hidden());
        assert!(App::new(&hidden, false, now()).scores_hidden());
        assert!(!App::new(&Preferences::default(), false, now()).scores_hidden());
    }

    /// terminal-journal — Writing first in the terminal / First input creates the draft.
    #[test]
    fn the_first_input_creates_one_draft_in_the_preference_time_zone() {
        let fixture = Fixture::default();
        let preferences = auckland();
        // 23:30 in Paris on 2 December, already 3 December in Auckland.
        let typed = at("2026-12-02T22:30:00Z");
        let mut app = App::new(&preferences, false, typed);
        app.load(&fixture);
        app.handle(key(KeyCode::Char('e')), typed, &fixture);
        app.handle(key(KeyCode::Enter), typed, &fixture);
        assert_eq!(app.save_state(), "");
        app.handle(key(KeyCode::Char('A')), typed, &fixture);
        assert_eq!(app.save_state(), "Saving…");
        app.tick(typed + TimeDelta::milliseconds(699), &preferences, &fixture);
        assert_eq!(fixture.saves.get(), 0);
        app.tick(typed + AUTOSAVE_DELAY, &preferences, &fixture);
        assert_eq!(app.save_state(), "Saved");
        let entry = fixture.stored("2026-12-03", Slot::Evening).unwrap();
        assert_eq!(entry.created_time_zone, "Pacific/Auckland");
        assert_eq!(entry.depth, Depth::Daily);
        assert_eq!(entry.document, paragraph("A"));
        assert_eq!(fixture.entries.borrow().len(), 1);
        // Later edits update the same entry as its next revision.
        app.handle(key(KeyCode::Char('h')), typed, &fixture);
        app.handle(key(KeyCode::Esc), typed, &fixture);
        assert!(app.writing().is_none());
        let entry = fixture.stored("2026-12-03", Slot::Evening).unwrap();
        assert_eq!((entry.revision, entry.document), (2, paragraph("Ah")));
        assert_eq!(fixture.entries.borrow().len(), 1);
    }

    /// terminal-journal — Writing first in the terminal / Opening without typing.
    #[test]
    fn opening_and_moving_without_typing_creates_nothing() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        for code in [
            KeyCode::Enter,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Esc,
            KeyCode::Left,
            KeyCode::Tab,
            KeyCode::Char('d'),
            KeyCode::Char('t'),
            KeyCode::Enter,
        ] {
            app.handle(key(code), now(), &fixture);
            app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        }
        // A character typed and erased before the quiet moment leaves nothing to save.
        app.handle(key(KeyCode::Char('x')), now(), &fixture);
        app.handle(key(KeyCode::Backspace), now(), &fixture);
        app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        assert_eq!(fixture.saves.get(), 0);
        assert!(fixture.entries.borrow().is_empty());
    }

    /// terminal-journal — Writing first in the terminal / Save failure keeps the text.
    #[test]
    fn a_failed_save_keeps_the_text_and_quitting_asks_twice() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "Full disk", &fixture);
        fixture.failure.set(Some(Error::Storage));
        app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        let writing = app.writing().unwrap();
        assert_eq!(writing.text(), "Full disk");
        assert_eq!(writing.failure(), Some(SaveFailure::Storage));
        assert_eq!(app.save_state(), "Couldn't save");
        // Escape keeps the editor open while the text is unsaved.
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(app.writing().is_some());
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
        assert_eq!(app.writing().unwrap().text(), "Full disk");
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        // Another key in between asks again; a retry that works saves the text.
        let mut app = App::new(&Preferences::default(), false, now());
        app.load(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "Kept", &fixture);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        app.handle(key(KeyCode::Char('!')), now(), &fixture);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        fixture.failure.set(None);
        app.handle(control('s'), now(), &fixture);
        assert_eq!(app.save_state(), "Saved");
        assert_eq!(
            fixture
                .stored("2026-12-03", Slot::Morning)
                .unwrap()
                .document,
            paragraph("Kept!")
        );
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
    }

    /// terminal-journal — Writing first in the terminal / Save failure keeps the text: a
    /// conflict offers the saved version.
    #[test]
    fn a_conflict_keeps_the_text_until_the_saved_version_is_reloaded() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Saved")]);
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert_eq!(app.writing().unwrap().text(), "Saved");
        // The saved entry changes behind the editor.
        fixture.entries.borrow_mut()[0] = Entry {
            revision: 2,
            document: paragraph("Changed elsewhere"),
            ..saved("2026-12-03", Slot::Morning, "")
        };
        fixture.entries.borrow_mut()[0].id = app.entry().unwrap().id.clone();
        type_text(&mut app, " and typed", &fixture);
        app.handle(control('s'), now(), &fixture);
        assert_eq!(
            app.writing().unwrap().failure(),
            Some(SaveFailure::Conflict)
        );
        // Typing on keeps the conflict and its reload offer, without saving again.
        type_text(&mut app, "!", &fixture);
        app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        assert_eq!(
            app.writing().unwrap().failure(),
            Some(SaveFailure::Conflict)
        );
        assert_eq!(app.save_state(), "Couldn't save");
        assert_eq!(app.writing().unwrap().text(), "Saved and typed!");
        app.handle(control('r'), now(), &fixture);
        assert_eq!(app.writing().unwrap().text(), "Changed elsewhere");
        assert_eq!(app.writing().unwrap().failure(), None);
    }

    /// terminal-journal — Light Markdown writing / Nesting beyond the limit.
    #[test]
    fn nesting_beyond_the_limit_is_not_saved_and_the_text_stays() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        let deep = "> ".repeat(40) + "too deep";
        app.paste(&deep, now());
        app.handle(control('s'), now(), &fixture);
        assert_eq!(app.writing().unwrap().failure(), Some(SaveFailure::TooDeep));
        assert_eq!(app.writing().unwrap().text(), deep);
        assert_eq!(fixture.saves.get(), 0);
    }

    /// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce.
    #[test]
    fn writing_the_terminal_cannot_reproduce_is_read_only_and_kept_on_other_saves() {
        // Bold that starts with a space: the terminal would move the space out of the bold.
        let document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
            {"type": "text", "text": "two"}, {"type": "text", "text": " nodes", "marks": [{"type": "bold"}]}
        ]}]});
        let mut entry = saved("2026-12-03", Slot::Morning, "");
        entry.document = document.clone();
        entry.mood = Some(5);
        entry.energy = Some(5);
        let control_character = saved("2026-12-03", Slot::Evening, "bell \u{7} here");
        let fixture = Fixture::with(vec![entry, control_character]);
        let mut app = app(&fixture);
        assert!(app.read_only());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert!(app.writing().is_none());
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        let stored = fixture.stored("2026-12-03", Slot::Morning).unwrap();
        assert_eq!(
            (stored.depth, stored.complete, stored.revision),
            (Depth::Deep, true, 3)
        );
        assert_eq!(stored.document, document);
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert!(app.read_only());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert!(app.writing().is_none());
    }

    /// The depth chosen before the first input becomes the draft's; later it is saved.
    #[test]
    fn depth_cycles_before_and_after_the_draft_exists() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        assert_eq!(app.depth(), Depth::Daily);
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        assert_eq!(app.depth(), Depth::Deep);
        assert_eq!(fixture.saves.get(), 0);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "x", &fixture);
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert_eq!(
            fixture.stored("2026-12-03", Slot::Morning).unwrap().depth,
            Depth::Deep
        );
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        assert_eq!(app.depth(), Depth::Quick);
        assert_eq!(
            fixture.stored("2026-12-03", Slot::Morning).unwrap().depth,
            Depth::Quick
        );
        // Another slot starts again from the default depth.
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert_eq!(app.depth(), Depth::Daily);
    }

    /// terminal-journal — Complete check-in in the terminal / Completing an entry.
    #[test]
    fn completion_is_explicit_and_explains_what_is_missing() {
        let mut entry = saved("2026-12-03", Slot::Morning, "Coffee.");
        entry.mood = Some(6);
        let fixture = Fixture::with(vec![entry]);
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert_eq!(
            app.notice().unwrap().message(),
            "To mark this entry complete, add an energy score. It stays a draft until then, with everything kept."
        );
        assert_eq!(fixture.saves.get(), 0);
        fixture.entries.borrow_mut()[0].energy = Some(4);
        app.load(&fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert_eq!(app.notice(), None);
        assert!(
            fixture
                .stored("2026-12-03", Slot::Morning)
                .unwrap()
                .complete
        );
        assert_eq!(app.save_state(), "Saved");
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert!(
            !fixture
                .stored("2026-12-03", Slot::Morning)
                .unwrap()
                .complete
        );
        // An empty slot explains everything completion needs.
        app.handle(key(KeyCode::Tab), now(), &fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert_eq!(
            app.notice().unwrap().message(),
            "To mark this entry complete, add some writing, a mood score and an energy score. It stays a draft until then, with everything kept."
        );
    }

    /// terminal-journal — Complete check-in in the terminal / Gentle view.
    #[test]
    fn gentle_view_offers_no_completion() {
        let mut entry = saved("2026-12-03", Slot::Morning, "Coffee.");
        entry.mood = Some(6);
        entry.energy = Some(4);
        let fixture = Fixture::with(vec![entry]);
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let mut app = App::new(&gentle, false, now());
        app.load(&fixture);
        app.handle(key(KeyCode::Char('c')), now(), &fixture);
        assert_eq!(app.notice(), None);
        assert_eq!(fixture.saves.get(), 0);
        assert!(!app.visibility().durations);
    }

    #[test]
    fn a_failed_depth_change_says_so_and_keeps_the_entry() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Coffee.")]);
        let mut app = app(&fixture);
        fixture.failure.set(Some(Error::Storage));
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        assert_eq!(
            app.notice(),
            Some(&Notice::ChangeNotSaved { reloaded: false })
        );
        assert_eq!(app.depth(), Depth::Daily);
        // The entry as saved is unchanged and still saved.
        assert_eq!(app.save_state(), "Saved");
    }

    /// A conflicting depth or completion change has no typed text to keep, so the saved version
    /// is read again and the next change applies to it.
    #[test]
    fn a_conflicting_change_shows_the_saved_version_again() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Coffee.")]);
        let mut app = app(&fixture);
        {
            let mut entries = fixture.entries.borrow_mut();
            entries[0].revision = 4;
            entries[0].depth = Depth::Quick;
        }
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        assert_eq!(
            app.notice(),
            Some(&Notice::ChangeNotSaved { reloaded: true })
        );
        assert_eq!(app.depth(), Depth::Quick);
        app.handle(key(KeyCode::Char('d')), now(), &fixture);
        assert_eq!(app.notice(), None);
        assert_eq!(
            fixture.stored("2026-12-03", Slot::Morning).unwrap().depth,
            Depth::Daily
        );
    }

    /// Opening the editor and leaving it without a change never rewrites the entry, even when
    /// its stored document is shaped differently from what the editor would save.
    #[test]
    fn leaving_the_editor_without_a_change_saves_nothing() {
        let mut entry = saved("2026-12-03", Slot::Morning, "");
        let document = json!({"type": "doc", "content": [{"type": "paragraph", "attrs": {"textAlign": null}, "content": [
            {"type": "text", "text": "split "}, {"type": "text", "text": "text"}
        ]}]});
        entry.document = document.clone();
        let fixture = Fixture::with(vec![entry]);
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert_eq!(app.writing().unwrap().text(), "split text");
        app.handle(control('s'), now(), &fixture);
        type_text(&mut app, "x", &fixture);
        app.handle(key(KeyCode::Backspace), now(), &fixture);
        app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(app.writing().is_none());
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        assert_eq!(fixture.saves.get(), 0);
        assert_eq!(
            fixture
                .stored("2026-12-03", Slot::Morning)
                .unwrap()
                .document,
            document
        );
    }

    #[test]
    fn a_paste_after_the_quit_warning_asks_again() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "Typed", &fixture);
        fixture.failure.set(Some(Error::Storage));
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        app.paste(" and pasted", now());
        assert_eq!(app.notice(), None);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
        assert_eq!(app.writing().unwrap().text(), "Typed and pasted");
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
    }

    #[test]
    fn reading_ignores_control_and_option_combinations() {
        let mut entry = saved("2026-12-03", Slot::Morning, "Coffee.");
        entry.mood = Some(5);
        entry.energy = Some(5);
        let fixture = Fixture::with(vec![entry]);
        let mut app = app(&fixture);
        let alt = |character| KeyEvent::new(KeyCode::Char(character), KeyModifiers::ALT);
        for event in [control('d'), alt('d'), control('e'), alt('c'), control('t')] {
            assert_eq!(app.handle(event, now(), &fixture), Control::Continue);
        }
        let shifted = KeyEvent::new(KeyCode::Right, KeyModifiers::ALT);
        app.handle(shifted, now(), &fixture);
        assert_eq!(fixture.saves.get(), 0);
        assert_eq!(
            (app.date(), app.slot()),
            (date("2026-12-03"), Slot::Morning)
        );
        assert_eq!(app.depth(), Depth::Daily);
        // Control-L asks for a full redraw while reading and writing, and changes nothing.
        assert_eq!(app.handle(control('l'), now(), &fixture), Control::Redraw);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert_eq!(app.handle(control('l'), now(), &fixture), Control::Redraw);
        assert_eq!(app.writing().unwrap().text(), "Coffee.");
    }

    #[test]
    fn a_paste_reaches_only_the_open_editor() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.paste("ignored", now());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        app.paste("Une journée 🌿\nsuite", now());
        assert_eq!(app.writing().unwrap().text(), "Une journée 🌿\nsuite");
        assert!(app.flush(&fixture));
        assert_eq!(
            fixture
                .stored("2026-12-03", Slot::Morning)
                .unwrap()
                .document,
            json!({"type": "doc", "content": [{"type": "paragraph", "content": [
                {"type": "text", "text": "Une journée 🌿"},
                {"type": "hardBreak"},
                {"type": "text", "text": "suite"}
            ]}]})
        );
    }

    /// terminal-journal — Complete check-in in the terminal: the first answer creates the draft
    /// in the preference time zone, answers are saved after a pause, and Escape saves and
    /// closes the check-in.
    #[test]
    fn a_check_in_answer_creates_the_draft_and_saves_after_a_pause() {
        let fixture = Fixture::default();
        // 23:30 in Paris on 2 December, already 3 December in Auckland.
        let now = at("2026-12-02T22:30:00Z");
        let mut app = App::new(&auckland(), false, now);
        app.load(&fixture);
        for code in [KeyCode::Char('e'), KeyCode::Char('i')] {
            app.handle(key(code), now, &fixture);
        }
        assert!(app.check_in().is_some());
        assert_eq!(app.save_state(), "");
        app.handle(key(KeyCode::Char('7')), now, &fixture);
        assert_eq!(app.save_state(), "Saving…");
        app.tick(now + AUTOSAVE_DELAY, &auckland(), &fixture);
        let stored = fixture.stored("2026-12-03", Slot::Evening).unwrap();
        assert_eq!(
            (
                stored.mood,
                stored.revision,
                stored.created_time_zone.as_str()
            ),
            (Some(7), 1, "Pacific/Auckland")
        );
        assert_eq!(app.save_state(), "Saved");
        for code in [KeyCode::Tab, KeyCode::Char('3'), KeyCode::Esc] {
            app.handle(key(code), now, &fixture);
        }
        assert!(app.check_in().is_none());
        let stored = fixture.stored("2026-12-03", Slot::Evening).unwrap();
        assert_eq!((stored.energy, stored.revision), (Some(3), 2));
        // Opening and closing the check-in again saves nothing.
        for code in [KeyCode::Char('i'), KeyCode::Tab, KeyCode::Esc] {
            app.handle(key(code), now, &fixture);
        }
        assert_eq!(fixture.saves.get(), 2);
    }

    /// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce: the
    /// check-in stays editable, and its saves carry the document unchanged.
    #[test]
    fn a_check_in_save_keeps_read_only_writing_as_it_was() {
        let mut entry = saved("2026-12-03", Slot::Morning, "");
        // Bold that starts with a space, as another editor may store it.
        entry.document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
            {"type": "text", "text": "Desktop"},
            {"type": "text", "text": " writing", "marks": [{"type": "bold"}]}
        ]}]});
        let fixture = Fixture::with(vec![entry.clone()]);
        let mut app = app(&fixture);
        assert!(app.read_only());
        for code in [KeyCode::Char('i'), KeyCode::Char('4'), KeyCode::Esc] {
            app.handle(key(code), now(), &fixture);
        }
        let stored = fixture.stored("2026-12-03", Slot::Morning).unwrap();
        assert_eq!((stored.mood, stored.revision), (Some(4), 2));
        assert_eq!(stored.document, entry.document);
        assert!(app.read_only());
    }

    #[test]
    fn a_conflicting_check_in_keeps_the_answers_until_the_saved_version_is_reloaded() {
        let fixture = Fixture::with(vec![saved("2026-12-03", Slot::Morning, "Coffee.")]);
        let mut app = app(&fixture);
        for code in [KeyCode::Char('i'), KeyCode::Char('6')] {
            app.handle(key(code), now(), &fixture);
        }
        // The desktop app saved the entry meanwhile.
        {
            let mut entries = fixture.entries.borrow_mut();
            entries[0].revision = 5;
            entries[0].energy = Some(2);
        }
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(app.check_in().is_some());
        assert_eq!(app.save_failure(), Some(SaveFailure::Conflict));
        assert_eq!(app.save_state(), "Couldn't save");
        assert_eq!(app.check_in().unwrap().values().mood, Some(6));
        // A pause does not meet the same newer revision again.
        app.tick(
            now() + AUTOSAVE_DELAY * 2,
            &Preferences::default(),
            &fixture,
        );
        assert_eq!(fixture.saves.get(), 0);
        app.handle(control('r'), now(), &fixture);
        let values = app.check_in().unwrap().values();
        assert_eq!((values.mood, values.energy), (None, Some(2)));
        assert_eq!(app.save_failure(), None);
        assert_eq!(app.save_state(), "Saved");
    }

    #[test]
    fn quick_check_in_with_hidden_scores_explains_why_nothing_opens() {
        let preferences = Preferences {
            show_scores: false,
            default_depth: Depth::Quick,
            ..Preferences::default()
        };
        let fixture = Fixture::default();
        let mut app = App::new(&preferences, false, now());
        app.load(&fixture);
        app.handle(key(KeyCode::Char('i')), now(), &fixture);
        assert!(app.check_in().is_none());
        assert_eq!(app.notice(), Some(&Notice::NoCheckIn));
        assert!(!Notice::NoCheckIn.is_failure());
    }

    #[test]
    fn the_end_of_the_check_in_saves_the_answers_and_starts_writing() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        for code in [KeyCode::Char('i'), KeyCode::Char('5')] {
            app.handle(key(code), now(), &fixture);
        }
        for _ in 0..6 {
            app.handle(key(KeyCode::PageDown), now(), &fixture);
        }
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert!(app.check_in().is_none());
        assert!(app.writing().is_some());
        assert_eq!(
            fixture.stored("2026-12-03", Slot::Morning).unwrap().mood,
            Some(5)
        );
    }

    #[test]
    fn quitting_saves_the_answers_or_warns_when_it_cannot() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        for code in [KeyCode::Char('i'), KeyCode::Char('8')] {
            app.handle(key(code), now(), &fixture);
        }
        fixture.failure.set(Some(Error::Storage));
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
        assert_eq!(app.check_in().unwrap().values().mood, Some(8));
        fixture.failure.set(None);
        app.handle(key(KeyCode::Char('9')), now(), &fixture);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        assert_eq!(
            fixture.stored("2026-12-03", Slot::Morning).unwrap().mood,
            Some(9)
        );
    }

    #[test]
    fn an_empty_check_in_moves_on_to_the_new_date_at_midnight() {
        let fixture = Fixture::default();
        // 23:59 in Paris.
        let mut app = App::new(&Preferences::default(), false, at("2026-12-03T22:59:00Z"));
        app.load(&fixture);
        app.handle(key(KeyCode::Char('i')), now(), &fixture);
        app.tick(
            at("2026-12-03T23:01:00Z"),
            &Preferences::default(),
            &fixture,
        );
        assert_eq!(app.date(), date("2026-12-04"));
        assert!(app.check_in().is_some());
        // A check-in with an answer stays on its date, saved there.
        app.handle(
            key(KeyCode::Char('5')),
            at("2026-12-04T22:59:59Z"),
            &fixture,
        );
        app.tick(
            at("2026-12-04T23:00:00Z"),
            &Preferences::default(),
            &fixture,
        );
        assert_eq!(app.date(), date("2026-12-04"));
        assert_eq!(
            fixture.stored("2026-12-04", Slot::Morning).unwrap().mood,
            Some(5)
        );
    }

    /// terminal-journal — Reading in the terminal / Calendar to a day: r opens the reading
    /// views, Enter on a day shows it, and returning keeps the browsed month.
    #[test]
    fn r_opens_the_reading_views_and_a_day_opened_there_returns_to_its_month() {
        let fixture = Fixture::with(vec![saved("2026-11-20", Slot::Evening, "Earlier")]);
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Char('r')), now(), &fixture);
        assert!(app.browsing());
        assert_eq!(app.reading().tab(), Tab::Recent);
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Calendar);
        app.handle(key(KeyCode::PageUp), now(), &fixture);
        for _ in 0..17 {
            app.handle(key(KeyCode::Right), now(), &fixture);
        }
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert!(!app.browsing());
        assert_eq!(
            (app.date(), app.slot()),
            (date("2026-11-20"), Slot::Evening)
        );
        assert_eq!(app.entry().unwrap().date, "2026-11-20");
        app.handle(key(KeyCode::Char('r')), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Calendar);
        assert_eq!(app.reading().calendar().month(), date("2026-11-01"));
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(!app.browsing());
        assert_eq!(app.date(), date("2026-11-20"));
        // The day opened is a chosen date: midnight leaves it.
        app.tick(
            at("2026-12-03T23:30:00Z"),
            &Preferences::default(),
            &fixture,
        );
        assert_eq!(app.date(), date("2026-11-20"));
    }

    #[test]
    fn the_search_key_opens_search_where_typed_letters_never_quit() {
        let fixture = Fixture::with(vec![saved("2026-12-01", Slot::Morning, "Quiet")]);
        let mut app = app(&fixture);
        assert_eq!(
            app.handle(key(KeyCode::Char('/')), now(), &fixture),
            Control::Continue
        );
        assert_eq!(app.reading().tab(), Tab::Search);
        for character in "quiet".chars() {
            assert_eq!(
                app.handle(key(KeyCode::Char(character)), now(), &fixture),
                Control::Continue
            );
        }
        assert_eq!(app.reading().search().words(), "quiet");
        app.tick(now() + SEARCH_DELAY, &Preferences::default(), &fixture);
        assert_eq!(app.reading().search().results().len(), 1);
        // A question mark is typed, not the keys list.
        app.handle(key(KeyCode::Char('?')), now(), &fixture);
        assert!(!app.help());
        assert_eq!(app.reading().search().words(), "quiet?");
        app.handle(key(KeyCode::Backspace), now(), &fixture);
        app.tick(now() + SEARCH_DELAY, &Preferences::default(), &fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert!(!app.browsing());
        assert_eq!(app.date(), date("2026-12-01"));
        // In a view without a text field, q quits and ? lists the keys.
        app.handle(key(KeyCode::Char('r')), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Search);
        app.handle(key(KeyCode::BackTab), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Calendar);
        app.handle(key(KeyCode::Char('?')), now(), &fixture);
        assert!(app.help());
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(!app.help() && app.browsing());
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Quit
        );
    }

    /// terminal-journal — Reading in the terminal / Weekly notes: notes are saved after a
    /// pause and on quit, and a failed save asks before quitting without them.
    #[test]
    fn weekly_notes_are_saved_on_quit_or_warn_when_they_cannot_be() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Char('r')), now(), &fixture);
        app.handle(key(KeyCode::BackTab), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Week);
        assert_eq!(app.save_state(), "");
        app.handle(key(KeyCode::End), now(), &fixture);
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "Week notes", &fixture);
        assert_eq!(app.save_state(), "Saving…");
        app.tick(now() + AUTOSAVE_DELAY, &Preferences::default(), &fixture);
        assert_eq!(app.save_state(), "Saved");
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").cloned(),
            Some(("Week notes".to_owned(), 1))
        );
        type_text(&mut app, "!", &fixture);
        fixture.failure.set(Some(Error::Storage));
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
        assert_eq!(app.save_state(), "Couldn't save");
        assert_eq!(
            app.save_failure_message(),
            Some(
                "Your notes could not be saved. They are kept here; diary tries again when you save or leave."
            )
        );
        fixture.failure.set(None);
        // A typed key asks again; here it goes into the notes.
        app.handle(key(KeyCode::Char('?')), now(), &fixture);
        assert!(!app.help());
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").unwrap().0,
            "Week notes!?"
        );
    }

    #[test]
    fn a_paste_reaches_the_search_words_and_the_notes() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Char('/')), now(), &fixture);
        app.paste("two words", now());
        assert_eq!(app.reading().search().words(), "two words");
        app.handle(key(KeyCode::Tab), now(), &fixture);
        assert_eq!(app.reading().tab(), Tab::Week);
        app.handle(key(KeyCode::End), now(), &fixture);
        app.paste("ignored while no field has the keyboard", now());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        app.paste("Pasted notes", now());
        assert_eq!(app.reading().week().notes().text(), "Pasted notes");
        assert!(app.flush(&fixture));
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").unwrap().0,
            "Pasted notes"
        );
    }

    /// The reading views keep their browsed month when the person returns from a day they
    /// opened, and start again from a date the person then chose in the day view.
    #[test]
    fn the_reading_views_restart_only_from_a_date_chosen_in_the_day_view() {
        let fixture = Fixture::with(vec![saved("2026-10-10", Slot::Morning, "October")]);
        let mut app = app(&fixture);
        for code in [
            KeyCode::Char('r'),
            KeyCode::Tab,
            KeyCode::PageUp,
            KeyCode::BackTab,
            KeyCode::Enter,
        ] {
            app.handle(key(code), now(), &fixture);
        }
        assert_eq!(app.date(), date("2026-10-10"));
        // Back from the day opened: the calendar is still on November.
        for code in [KeyCode::Char('r'), KeyCode::Tab] {
            app.handle(key(code), now(), &fixture);
        }
        assert_eq!(app.reading().calendar().month(), date("2026-11-01"));
        // From a date chosen in the day view: the views start from it.
        for code in [KeyCode::BackTab, KeyCode::Enter, KeyCode::Char('t')] {
            app.handle(key(code), now(), &fixture);
        }
        assert_eq!(app.date(), date("2026-12-03"));
        for code in [KeyCode::Char('r'), KeyCode::Tab] {
            app.handle(key(code), now(), &fixture);
        }
        assert_eq!(app.reading().calendar().month(), date("2026-12-01"));
        assert_eq!(app.reading().calendar().focus(), date("2026-12-03"));
    }

    /// A session whose backup folder is chosen and whose plan is stored in `directory`.
    fn with_folder(fixture: &Fixture, directory: &std::path::Path) -> App {
        let plan = journal_core::BackupPlan {
            folder: Some(directory.join("Backups")),
            ..journal_core::BackupPlan::default()
        };
        app(fixture).with_backups(Backups::new(
            Some(plan),
            directory.join("backup-plan.json"),
            None,
        ))
    }

    fn enter_passphrase(app: &mut App, fixture: &Fixture) {
        for _ in 0..2 {
            type_text(app, "correct horse battery", fixture);
            app.handle(key(KeyCode::Enter), now(), fixture);
        }
    }

    /// terminal-journal — Daily backup at quit / Due backup at quit: q asks for the passphrase,
    /// the backup is made, and diary quits once it is recorded.
    #[test]
    fn quitting_makes_todays_backup_first_when_it_is_due() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = Fixture::default();
        let mut app = with_folder(&fixture, directory.path());
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Continue
        );
        assert!(app.backups().flow().is_some());
        enter_passphrase(&mut app, &fixture);
        assert_eq!(
            app.tick(now(), &Preferences::default(), &fixture),
            Control::Quit
        );
        assert_eq!(
            app.closing(),
            Some(&BackupNote::Saved {
                retention_warning: false,
                recorded: true
            })
        );
        let plan =
            journal_core::BackupPlan::load(&directory.path().join("backup-plan.json")).unwrap();
        assert!(!plan.is_due("2026-12-03"));
    }

    /// Escape from the backup returns to the journal as it was left, unsaved writing included.
    #[test]
    fn escape_from_the_backup_returns_to_the_writing_left_open() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = Fixture::default();
        let mut app = with_folder(&fixture, directory.path());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        type_text(&mut app, "Not saved", &fixture);
        fixture.failure.set(Some(Error::Storage));
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert_eq!(app.notice(), Some(&Notice::QuitUnsaved));
        // A second Control-Q leaves the writing; today's backup is still asked for.
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Continue);
        assert!(app.backups().flow().is_some());
        assert_eq!(app.notice(), None);
        app.handle(key(KeyCode::Esc), now(), &fixture);
        assert!(app.backups().flow().is_none());
        assert_eq!(app.writing().unwrap().text(), "Not saved");
        // Control-Q during the backup quits without it.
        app.handle(control('q'), now(), &fixture);
        app.handle(control('q'), now(), &fixture);
        assert_eq!(app.handle(control('q'), now(), &fixture), Control::Quit);
        assert_eq!(app.closing(), Some(&BackupNote::Skipped));
    }

    /// Back up now from the day view, then quitting makes no second backup that day.
    #[test]
    fn b_backs_up_now_and_says_so() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = Fixture::default();
        let mut app = with_folder(&fixture, directory.path());
        app.handle(key(KeyCode::Char('b')), now(), &fixture);
        enter_passphrase(&mut app, &fixture);
        assert_eq!(
            app.tick(now(), &Preferences::default(), &fixture),
            Control::Continue
        );
        assert_eq!(
            app.notice(),
            Some(&Notice::Backup("Backup saved.".to_owned()))
        );
        assert!(!app.notice().unwrap().is_failure());
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Quit
        );
        assert_eq!(app.closing(), Some(&BackupNote::NotDue));
        assert_eq!(fixture.backup_passphrases.borrow().len(), 1);
    }

    /// terminal-journal — Daily backup at quit / No backup folder: without a folder or with
    /// unreadable settings, diary says why and quits without a backup.
    #[test]
    fn quitting_without_a_folder_or_settings_says_why() {
        let fixture = Fixture::default();
        let mut app = app(&fixture);
        app.handle(key(KeyCode::Char('b')), now(), &fixture);
        assert_eq!(app.notice(), Some(&Notice::Backup(NOT_SET_UP.to_owned())));
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Quit
        );
        assert_eq!(app.closing(), Some(&BackupNote::NotSetUp));
        let mut app = app_with_unreadable_plan(&fixture);
        app.handle(key(KeyCode::Char('b')), now(), &fixture);
        assert_eq!(
            app.notice(),
            Some(&Notice::Backup(SETTINGS_UNREADABLE.to_owned()))
        );
        // In the reading views too, q goes through the backup.
        app.handle(key(KeyCode::Char('r')), now(), &fixture);
        assert_eq!(
            app.handle(key(KeyCode::Char('q')), now(), &fixture),
            Control::Quit
        );
        assert_eq!(app.closing(), Some(&BackupNote::SettingsUnreadable));
        assert!(fixture.backup_passphrases.borrow().is_empty());
    }

    fn app_with_unreadable_plan(fixture: &Fixture) -> App {
        app(fixture).with_backups(Backups::new(None, std::path::PathBuf::new(), None))
    }

    /// A paste fills the passphrase field while the backup asks for it.
    #[test]
    fn a_paste_reaches_the_passphrase_field() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = Fixture::default();
        let mut app = with_folder(&fixture, directory.path());
        app.handle(key(KeyCode::Char('q')), now(), &fixture);
        app.paste("correct horse battery", now());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        app.paste("correct horse battery", now());
        app.handle(key(KeyCode::Enter), now(), &fixture);
        assert_eq!(
            app.tick(now(), &Preferences::default(), &fixture),
            Control::Quit
        );
        assert_eq!(
            fixture.backup_passphrases.borrow().as_slice(),
            ["correct horse battery"]
        );
    }
}
