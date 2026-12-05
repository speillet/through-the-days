//! The reading views: recent entries, the month calendar, search and the weekly review with
//! its notes. They open from the day view with `r`, as tabs that Tab and Shift-Tab move
//! through, and Enter on an entry or a day opens it in the day view. Their state stays while
//! the day view is shown, so returning to a view finds it as it was: the calendar keeps its
//! browsed month, search its words and results, and the review its week and its notes.
//!
//! Only the weekly notes are written here. They share the writing's autosave: the first
//! change marks them, a quiet moment, Escape, Control-S, leaving the week and quitting save
//! them as the next acknowledged revision, and a failure keeps the typed text. After a
//! conflict, Control-S keeps the typed text over the stored notes and Control-R loads them.

use crate::{
    autosave::{Autosave, SaveFailure},
    calendar::Calendar,
    editor::{Editor, Outcome},
};
use chrono::{DateTime, Datelike, Days, NaiveDate, TimeDelta, Utc};
use journal_core::{Entry, Error, ReadingReport, Slot};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{Entries, Store, first_date, last_date};

/// How many of the latest entries the recent view lists.
pub const RECENT_LIMIT: usize = 100;

/// How long search waits after the last typed character before it runs.
pub const SEARCH_DELAY: TimeDelta = TimeDelta::milliseconds(300);

/// The desktop's placeholder for the weekly notes.
pub const NOTES_PLACEHOLDER: &str = "What would you like to remember about this week?";

/// Rows moved by Page Up and Page Down in a list.
const PAGE: usize = 10;

/// The reading views, in the order of their tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Recent,
    Calendar,
    Search,
    Week,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Recent, Tab::Calendar, Tab::Search, Tab::Week];

    pub fn title(self) -> &'static str {
        match self {
            Self::Recent => "Recent",
            Self::Calendar => "Calendar",
            Self::Search => "Search",
            Self::Week => "Week",
        }
    }

    fn next(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    fn previous(self) -> Self {
        let index = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// What a key asks of the day view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Nothing,
    /// Show this date and slot in the day view.
    Open(NaiveDate, Slot),
    /// Return to the day view.
    Close,
}

/// The reading views and the one shown.
pub struct Reading {
    tab: Tab,
    /// The day view's date when the views were last opened or left; opening them from
    /// another date starts the calendar and the week from it.
    opened_on: NaiveDate,
    recent: Recent,
    calendar: Calendar,
    search: Search,
    week: Week,
}

impl Reading {
    /// The views, before they are first opened, around `date`.
    pub fn new(date: NaiveDate, today: NaiveDate) -> Self {
        Self {
            tab: Tab::Recent,
            opened_on: date,
            recent: Recent::default(),
            calendar: Calendar::new(date, date == today),
            search: Search::default(),
            week: Week::new(date, date == today),
        }
    }

    /// Shows `tab`, or the tab shown last, from the day view's `date`, reading what it shows.
    /// A date other than the one the views were left on starts the calendar and the week from
    /// it; returning from a day they opened keeps the browsed month and week.
    pub fn open(
        &mut self,
        tab: Option<Tab>,
        date: NaiveDate,
        today: NaiveDate,
        source: &impl Entries,
    ) {
        if let Some(tab) = tab {
            self.tab = tab;
        }
        if date != self.opened_on {
            self.calendar = Calendar::new(date, date == today);
            self.week.go_to(date, date == today);
        }
        self.opened_on = date;
        self.load(source);
    }

    /// The views were left for the day view's `date`: returning while it still shows that
    /// date keeps the browsed month and week.
    pub fn left_on(&mut self, date: NaiveDate) {
        self.opened_on = date;
    }

    /// Reads what the tab shown needs.
    fn load(&mut self, source: &impl Entries) {
        match self.tab {
            Tab::Recent => self.recent.load(source),
            Tab::Calendar => self.calendar.load(source),
            Tab::Search => self.search.run(source),
            Tab::Week => self.week.load(source),
        }
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn recent(&self) -> &Recent {
        &self.recent
    }

    pub fn calendar(&self) -> &Calendar {
        &self.calendar
    }

    pub fn search(&self) -> &Search {
        &self.search
    }

    pub fn week(&self) -> &Week {
        &self.week
    }

    /// Whether typed characters go into a text field: the search words or the notes.
    pub fn typing(&self) -> bool {
        match self.tab {
            Tab::Search => true,
            Tab::Week => self.week.editing(),
            Tab::Recent | Tab::Calendar => false,
        }
    }

    /// Whether the notes hold text not saved yet.
    pub fn is_dirty(&self) -> bool {
        self.week.is_dirty()
    }

    /// Why the notes could not be saved, until a save succeeds.
    pub fn failure(&self) -> Option<SaveFailure> {
        self.week.failure()
    }

    /// The notes' save state while the week is shown, as the desktop's saver shows it;
    /// nothing on the other views.
    pub fn save_state(&self) -> &'static str {
        if self.tab == Tab::Week {
            self.week.save_state()
        } else {
            ""
        }
    }

    /// Whether the notes should be saved now.
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        self.week.due(now)
    }

    /// Whether the search should run now.
    pub fn search_due(&self, now: DateTime<Utc>) -> bool {
        self.search.due(now)
    }

    /// Runs a search whose quiet moment has passed.
    pub fn run_search(&mut self, source: &impl Entries) {
        self.search.run(source);
    }

    /// Saves the notes when they changed; returns whether they are saved.
    pub fn save(&mut self, store: &impl Store) -> bool {
        self.week.save(store)
    }

    /// At midnight, a calendar or a week that followed today moves on to the new date.
    pub fn follow(&mut self, today: NaiveDate, source: &impl Entries) {
        self.calendar.follow(today, source);
        self.week.follow(today, source);
    }

    /// Inserts pasted text in the search words or the notes.
    pub fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        match self.tab {
            Tab::Search => self.search.paste(text, now),
            Tab::Week => self.week.paste(text, now),
            Tab::Recent | Tab::Calendar => {}
        }
    }

    /// Applies one key. Quitting, the keys list and redrawing are the day view's.
    pub fn input(
        &mut self,
        key: KeyEvent,
        now: DateTime<Utc>,
        today: NaiveDate,
        store: &impl Store,
    ) -> Request {
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => {
                // Leaving the week saves its notes first; unsaved notes keep it.
                if self.tab == Tab::Week && !self.week.leave(store) {
                    return Request::Nothing;
                }
                self.tab = if key.code == KeyCode::Tab {
                    self.tab.next()
                } else {
                    self.tab.previous()
                };
                self.load(store);
                Request::Nothing
            }
            KeyCode::Esc if self.tab == Tab::Week && self.week.editing() => {
                self.week.leave(store);
                Request::Nothing
            }
            KeyCode::Esc => {
                if self.tab == Tab::Week && !self.week.leave(store) {
                    return Request::Nothing;
                }
                Request::Close
            }
            _ => match self.tab {
                Tab::Recent => self.recent.input(key),
                Tab::Calendar => self.calendar_input(key, today, store),
                Tab::Search => self.search.input(key, now, store),
                Tab::Week => self.week.input(key, now, today, store),
            },
        }
    }

    fn calendar_input(
        &mut self,
        key: KeyEvent,
        today: NaiveDate,
        source: &impl Entries,
    ) -> Request {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.calendar.move_days(-1, source),
            KeyCode::Right | KeyCode::Char('l') => self.calendar.move_days(1, source),
            KeyCode::Up | KeyCode::Char('k') => self.calendar.move_days(-7, source),
            KeyCode::Down | KeyCode::Char('j') => self.calendar.move_days(7, source),
            KeyCode::PageUp => self.calendar.page(-1, source),
            KeyCode::PageDown => self.calendar.page(1, source),
            KeyCode::Char('p') if control => self.calendar.page(-1, source),
            KeyCode::Char('n') if control => self.calendar.page(1, source),
            KeyCode::Home | KeyCode::Char('g') => self.calendar.go_first(source),
            KeyCode::End | KeyCode::Char('G') => self.calendar.go_last(source),
            KeyCode::Char('t') => self.calendar.go_today(today, source),
            KeyCode::Enter => {
                let date = self.calendar.focus();
                let slot = first_slot(self.calendar.entries_on(date));
                return Request::Open(date, slot);
            }
            _ => {}
        }
        Request::Nothing
    }
}

/// The slot to open on a day: the first that holds an entry, or Morning.
fn first_slot<'a>(entries: impl Iterator<Item = &'a Entry>) -> Slot {
    let mut slots = entries.map(|entry| entry.slot);
    slots.next().unwrap_or(Slot::Morning)
}

/// A position in a list that keys move.
fn moved(highlight: usize, len: usize, key: KeyCode) -> usize {
    let last = len.saturating_sub(1);
    let position = match key {
        KeyCode::Up | KeyCode::Char('k') => highlight.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j') => highlight.saturating_add(1),
        KeyCode::PageUp => highlight.saturating_sub(PAGE),
        KeyCode::PageDown => highlight.saturating_add(PAGE),
        KeyCode::Home | KeyCode::Char('g') => 0,
        KeyCode::End | KeyCode::Char('G') => last,
        _ => highlight,
    };
    position.min(last)
}

// -- Recent entries ---------------------------------------------------------------------------

/// The latest entries, newest first.
#[derive(Default)]
pub struct Recent {
    entries: Vec<Entry>,
    highlight: usize,
    read_failed: bool,
    /// Whether older entries exist beyond the list.
    cut: bool,
}

impl Recent {
    /// Reads one entry more than the list shows, to know whether older ones exist.
    pub fn load(&mut self, source: &impl Entries) {
        match source.recent(RECENT_LIMIT + 1) {
            Ok(mut entries) => {
                self.cut = entries.len() > RECENT_LIMIT;
                entries.truncate(RECENT_LIMIT);
                self.entries = entries;
                self.read_failed = false;
            }
            Err(_) => {
                self.entries.clear();
                self.cut = false;
                self.read_failed = true;
            }
        }
        self.highlight = self.highlight.min(self.entries.len().saturating_sub(1));
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn highlight(&self) -> usize {
        self.highlight
    }

    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    /// Whether the list stops short of older entries.
    pub fn is_cut(&self) -> bool {
        self.cut
    }

    fn input(&mut self, key: KeyEvent) -> Request {
        if key.code == KeyCode::Enter {
            return self
                .entries
                .get(self.highlight)
                .and_then(open)
                .unwrap_or(Request::Nothing);
        }
        self.highlight = moved(self.highlight, self.entries.len(), key.code);
        Request::Nothing
    }
}

/// The request that opens `entry` in the day view.
fn open(entry: &Entry) -> Option<Request> {
    let date = NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d").ok()?;
    Some(Request::Open(date, entry.slot))
}

// -- Search -----------------------------------------------------------------------------------

/// Local search over the whole saved entry (D-017), run after a quiet moment.
pub struct Search {
    editor: Editor,
    /// The words the results are for.
    searched: String,
    results: Vec<Entry>,
    highlight: usize,
    /// When the words last changed, until the search runs.
    changed: Option<DateTime<Utc>>,
    read_failed: bool,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            editor: Editor::single_line("").with_placeholder("Find a word in your entries"),
            searched: String::new(),
            results: Vec::new(),
            highlight: 0,
            changed: None,
            read_failed: false,
        }
    }
}

impl Search {
    /// The words typed.
    pub fn words(&self) -> String {
        self.editor.text()
    }

    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    /// The entries found, newest first.
    pub fn results(&self) -> &[Entry] {
        &self.results
    }

    pub fn highlight(&self) -> usize {
        self.highlight
    }

    /// Whether the results are for the words typed.
    pub fn is_current(&self) -> bool {
        self.changed.is_none()
    }

    /// Whether anything was searched for.
    pub fn is_empty(&self) -> bool {
        self.searched.is_empty()
    }

    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    fn due(&self, now: DateTime<Utc>) -> bool {
        self.changed
            .is_some_and(|changed| now.signed_duration_since(changed) >= SEARCH_DELAY)
    }

    /// Searches the words typed. Searching saves nothing.
    fn run(&mut self, source: &impl Entries) {
        self.changed = None;
        let words = self.editor.text().trim().to_owned();
        if words.is_empty() {
            self.results.clear();
            self.read_failed = false;
        } else {
            match source.search(&words) {
                Ok(results) => {
                    self.results = results;
                    self.read_failed = false;
                }
                Err(_) => {
                    self.results.clear();
                    self.read_failed = true;
                }
            }
        }
        if words != self.searched {
            self.highlight = 0;
        }
        self.searched = words;
        self.highlight = self.highlight.min(self.results.len().saturating_sub(1));
    }

    fn input(&mut self, key: KeyEvent, now: DateTime<Utc>, source: &impl Entries) -> Request {
        match key.code {
            KeyCode::Enter if self.changed.is_some() => {
                self.run(source);
                Request::Nothing
            }
            KeyCode::Enter => self
                .results
                .get(self.highlight)
                .and_then(open)
                .unwrap_or(Request::Nothing),
            KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown => {
                self.highlight = moved(self.highlight, self.results.len(), key.code);
                Request::Nothing
            }
            _ => {
                if self.editor.input(key) == Outcome::Changed {
                    self.changed = Some(now);
                }
                Request::Nothing
            }
        }
    }

    fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        if self.editor.paste(text) {
            self.changed = Some(now);
        }
    }
}

// -- Weekly review ----------------------------------------------------------------------------

/// The Monday and the Sunday of the ISO week holding `date`.
pub fn week_of(date: NaiveDate) -> (NaiveDate, NaiveDate) {
    let monday = date
        .checked_sub_days(Days::new(u64::from(date.weekday().num_days_from_monday())))
        .unwrap_or(date);
    let sunday = monday.checked_add_days(Days::new(6)).unwrap_or(monday);
    (monday, sunday)
}

/// What the journal holds for the week shown.
pub struct Reviewed {
    /// The week's entries that insights read, oldest first.
    pub entries: Vec<Entry>,
    pub report: ReadingReport,
    /// The desktop's local summary, when it is still current.
    pub summary: Option<String>,
}

/// The row the keys are on in the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekRow {
    /// A day of the week, 0 for Monday.
    Day(usize),
    Notes,
}

/// The weekly review of one Monday–Sunday week, with its notes.
pub struct Week {
    /// The Monday of the week shown.
    start: NaiveDate,
    /// The week was reached as today's, not chosen; a new week after midnight moves on to it
    /// once the notes are saved.
    follow_today: bool,
    reviewed: Option<Reviewed>,
    read_failed: bool,
    row: WeekRow,
    editing: bool,
    notes: Editor,
    /// The notes as stored, and their revision.
    saved_notes: String,
    revision: u32,
    dirty: bool,
    autosave: Autosave,
}

impl Week {
    fn new(date: NaiveDate, today: bool) -> Self {
        Self {
            start: week_of(date).0,
            follow_today: today,
            reviewed: None,
            read_failed: false,
            row: WeekRow::Day(0),
            editing: false,
            notes: Editor::new("").with_placeholder(NOTES_PLACEHOLDER),
            saved_notes: String::new(),
            revision: 0,
            dirty: false,
            autosave: Autosave::default(),
        }
    }

    /// Shows the week holding `date`, once the notes are saved.
    fn go_to(&mut self, date: NaiveDate, today: bool) {
        if self.dirty {
            return;
        }
        let start = week_of(date).0;
        if start != self.start {
            self.start = start;
            self.reviewed = None;
            self.row = WeekRow::Day(0);
            self.editing = false;
            // The notes left are saved; until the new week is read, it has none, so a failed
            // read never shows or saves them under another week.
            self.notes = Editor::new("").with_placeholder(NOTES_PLACEHOLDER);
            self.saved_notes.clear();
            self.revision = 0;
        }
        self.follow_today = today;
    }

    /// Reads the week. Typed notes stay; stored notes replace the editor's text only while
    /// nothing is typed.
    pub fn load(&mut self, source: &impl Entries) {
        // The week of Monday 27 December 9999 ends in the year 10000, past the last journal
        // date; its entries end on 31 December.
        let (start, end) = (self.start, self.end().min(last_date()));
        let date = start.format("%Y-%m-%d").to_string();
        let review = source.weekly_review(&date).and_then(|review| {
            let entries = source.entries_between(&date, &end.format("%Y-%m-%d").to_string())?;
            Ok((review, entries))
        });
        match review {
            Ok((review, entries)) => {
                self.reviewed = Some(Reviewed {
                    entries: entries
                        .into_iter()
                        .filter(|entry| entry.include_in_insights)
                        .collect(),
                    report: review.report,
                    summary: review.summary,
                });
                self.read_failed = false;
                if !self.dirty {
                    self.saved_notes = review.notes;
                    self.revision = review.revision;
                    self.notes = Editor::new(&self.saved_notes).with_placeholder(NOTES_PLACEHOLDER);
                }
            }
            Err(_) => {
                self.reviewed = None;
                self.read_failed = true;
            }
        }
    }

    /// The Monday of the week shown.
    pub fn start(&self) -> NaiveDate {
        self.start
    }

    /// The Sunday of the week shown.
    pub fn end(&self) -> NaiveDate {
        week_of(self.start).1
    }

    /// The days of the week shown, Monday first.
    pub fn days(&self) -> impl Iterator<Item = NaiveDate> {
        let start = self.start;
        (0..7).filter_map(move |offset| start.checked_add_days(Days::new(offset)))
    }

    /// Whether `date` is a journal date, which a day view can show: the last week's Saturday
    /// and Sunday fall in the year 10000.
    fn openable(date: NaiveDate) -> bool {
        (first_date()..=last_date()).contains(&date)
    }

    pub fn reviewed(&self) -> Option<&Reviewed> {
        self.reviewed.as_ref()
    }

    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    pub fn row(&self) -> WeekRow {
        self.row
    }

    /// Whether the notes have the keyboard.
    pub fn editing(&self) -> bool {
        self.editing
    }

    pub fn notes(&self) -> &Editor {
        &self.notes
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn failure(&self) -> Option<SaveFailure> {
        self.autosave.failure()
    }

    pub fn due(&self, now: DateTime<Utc>) -> bool {
        self.autosave.due(self.dirty, now)
    }

    /// Couldn't save from a failed save until one succeeds, Saving… while typed notes wait,
    /// Saved once the week has notes, and nothing before.
    pub fn save_state(&self) -> &'static str {
        if self.failure().is_some() {
            "Couldn't save"
        } else if self.dirty {
            "Saving…"
        } else if self.revision > 0 {
            "Saved"
        } else {
            ""
        }
    }

    /// Whether the week can be left: its notes are saved, or saved now.
    fn leave(&mut self, store: &impl Store) -> bool {
        if self.save(store) {
            self.editing = false;
            true
        } else {
            false
        }
    }

    /// Saves the notes when they changed; returns whether they are saved. Notes typed back to
    /// what is stored are not written again. A failure keeps the text.
    pub fn save(&mut self, store: &impl Store) -> bool {
        if !self.dirty {
            return true;
        }
        let text = self.notes.text();
        if text == self.saved_notes {
            self.dirty = false;
            self.autosave.mark_saved();
            return true;
        }
        let date = self.start.format("%Y-%m-%d").to_string();
        match store.save_weekly_notes(&date, &text, self.revision) {
            Ok(review) => {
                self.saved_notes = text;
                self.revision = review.revision;
                self.dirty = false;
                self.autosave.mark_saved();
                true
            }
            Err(Error::Conflict) => {
                self.autosave.mark_failed(SaveFailure::Conflict);
                false
            }
            Err(_) => {
                self.autosave.mark_failed(SaveFailure::Storage);
                false
            }
        }
    }

    /// After a conflict, keeps the typed notes over the stored ones: adopts the stored
    /// revision, then saves.
    fn keep_text(&mut self, store: &impl Store) -> bool {
        if self.failure() == Some(SaveFailure::Conflict) {
            let date = self.start.format("%Y-%m-%d").to_string();
            if let Ok(review) = store.weekly_review(&date) {
                self.saved_notes = review.notes;
                self.revision = review.revision;
            }
        }
        self.save(store)
    }

    /// After a conflict, replaces the typed notes with the stored ones. When the week cannot
    /// be read, the typed notes stay, with the conflict.
    fn load_saved(&mut self, source: &impl Entries) {
        if self.failure() != Some(SaveFailure::Conflict) {
            return;
        }
        let date = self.start.format("%Y-%m-%d").to_string();
        let Ok(review) = source.weekly_review(&date) else {
            self.read_failed = true;
            return;
        };
        self.saved_notes = review.notes;
        self.revision = review.revision;
        self.notes = Editor::new(&self.saved_notes).with_placeholder(NOTES_PLACEHOLDER);
        self.dirty = false;
        self.autosave = Autosave::default();
        self.load(source);
    }

    /// At midnight, a week that followed today moves on to a new week once its notes are
    /// saved and no longer being edited, so they keep their text, caret and week; a new day in
    /// the same week changes nothing.
    fn follow(&mut self, today: NaiveDate, source: &impl Entries) {
        if self.follow_today && !self.dirty && !self.editing && week_of(today).0 != self.start {
            self.go_to(today, true);
            self.load(source);
        }
    }

    fn input(
        &mut self,
        key: KeyEvent,
        now: DateTime<Utc>,
        today: NaiveDate,
        store: &impl Store,
    ) -> Request {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if self.editing {
            match key.code {
                KeyCode::Char('s') if control => {
                    self.keep_text(store);
                }
                KeyCode::Char('r') if control => self.load_saved(store),
                // Every other key goes to the editor, Control and Option ones included: undo,
                // redo and word deletions change the notes as typing does.
                _ => {
                    if self.notes.input(key) == Outcome::Changed {
                        self.dirty = true;
                        self.autosave.edited(now);
                    }
                }
            }
            return Request::Nothing;
        }
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.row = previous_row(self.row),
            KeyCode::Down | KeyCode::Char('j') => self.row = next_row(self.row),
            KeyCode::Home | KeyCode::Char('g') => self.row = WeekRow::Day(0),
            KeyCode::End | KeyCode::Char('G') => self.row = WeekRow::Notes,
            KeyCode::Left | KeyCode::Char('h') | KeyCode::PageUp => self.move_weeks(-1, store),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::PageDown => {
                self.move_weeks(1, store);
            }
            KeyCode::Char('p') if control => self.move_weeks(-1, store),
            KeyCode::Char('n') if control => self.move_weeks(1, store),
            KeyCode::Char('t') => {
                if self.leave(store) {
                    self.go_to(today, true);
                    self.load(store);
                }
            }
            KeyCode::Char('s') if control => {
                self.keep_text(store);
            }
            KeyCode::Char('r') if control => self.load_saved(store),
            KeyCode::Enter => match self.row {
                WeekRow::Notes => self.editing = true,
                WeekRow::Day(index) => {
                    // Opening a day leaves the week, so its notes are saved first.
                    let day = self.days().nth(index).filter(|date| Self::openable(*date));
                    if let Some(date) = day
                        && self.leave(store)
                    {
                        let slot = first_slot(self.entries_on(date));
                        return Request::Open(date, slot);
                    }
                }
            },
            _ => {}
        }
        Request::Nothing
    }

    /// The week's entries of `date` that insights read.
    pub fn entries_on(&self, date: NaiveDate) -> impl Iterator<Item = &Entry> {
        let key = date.format("%Y-%m-%d").to_string();
        self.reviewed
            .iter()
            .flat_map(|reviewed| reviewed.entries.iter())
            .filter(move |entry| entry.date == key)
    }

    /// Shows the week `weeks` away, once the notes are saved, within the journal's dates.
    fn move_weeks(&mut self, weeks: i64, store: &impl Store) {
        if !self.leave(store) {
            return;
        }
        let moved = if weeks < 0 {
            self.start
                .checked_sub_days(Days::new(7 * weeks.unsigned_abs()))
        } else {
            self.start
                .checked_add_days(Days::new(7 * weeks.unsigned_abs()))
        };
        // A week is offered while its Monday is a journal date; the week of 27 December 9999
        // ends in the year 10000, as on the desktop.
        if let Some(start) = moved.filter(|start| (first_date()..=last_date()).contains(start)) {
            self.go_to(start, false);
            self.load(store);
        }
    }

    fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        if self.editing && self.notes.paste(text) {
            self.dirty = true;
            self.autosave.edited(now);
        }
    }
}

fn next_row(row: WeekRow) -> WeekRow {
    match row {
        WeekRow::Day(index) if index < 6 => WeekRow::Day(index + 1),
        WeekRow::Day(_) | WeekRow::Notes => WeekRow::Notes,
    }
}

fn previous_row(row: WeekRow) -> WeekRow {
    match row {
        WeekRow::Day(index) => WeekRow::Day(index.saturating_sub(1)),
        WeekRow::Notes => WeekRow::Day(6),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{RECENT_LIMIT, Reading, Request, SEARCH_DELAY, Tab, WeekRow, week_of};
    use crate::{autosave::SaveFailure, fixture::Fixture, writing::AUTOSAVE_DELAY};
    use chrono::{DateTime, NaiveDate, Utc};
    use journal_core::{Entry, Error, Slot};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use serde_json::json;

    fn now() -> DateTime<Utc> {
        "2026-12-03T09:00:00Z".parse().unwrap()
    }

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn control(character: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
    }

    fn saved(day: &str, slot: Slot, text: &str) -> Entry {
        let mut entry = Entry::draft(day, slot);
        entry.document = json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [{"type": "text", "text": text}]}
        ]});
        entry.revision = 1;
        entry
    }

    fn today() -> NaiveDate {
        date("2026-12-03")
    }

    /// The views opened from today, on `tab`.
    fn opened(fixture: &Fixture, tab: Tab) -> Reading {
        let mut reading = Reading::new(today(), today());
        reading.open(Some(tab), today(), today(), fixture);
        reading
    }

    fn press(reading: &mut Reading, codes: &[KeyCode], fixture: &Fixture) -> Request {
        let mut request = Request::Nothing;
        for code in codes {
            request = reading.input(key(*code), now(), today(), fixture);
        }
        request
    }

    fn type_text(reading: &mut Reading, text: &str, fixture: &Fixture) {
        for character in text.chars() {
            let code = if character == '\n' {
                KeyCode::Enter
            } else {
                KeyCode::Char(character)
            };
            reading.input(key(code), now(), today(), fixture);
        }
    }

    #[test]
    fn tabs_cycle_in_both_directions_and_escape_returns_to_the_day() {
        let fixture = Fixture::default();
        let mut reading = opened(&fixture, Tab::Recent);
        for expected in [Tab::Calendar, Tab::Search, Tab::Week, Tab::Recent] {
            press(&mut reading, &[KeyCode::Tab], &fixture);
            assert_eq!(reading.tab(), expected);
        }
        press(&mut reading, &[KeyCode::BackTab], &fixture);
        assert_eq!(reading.tab(), Tab::Week);
        assert_eq!(
            press(&mut reading, &[KeyCode::Esc], &fixture),
            Request::Close
        );
        // Each tab read what it shows when it was shown.
        let reads = fixture.reads.borrow().clone();
        assert!(reads.contains(&"recent".to_owned()));
        assert!(reads.contains(&"2026-12-01..2026-12-31".to_owned()));
        assert!(reads.contains(&"week 2026-11-30".to_owned()));
    }

    /// terminal-journal — Reading in the terminal: recent entries, newest first, open on their
    /// own date and slot.
    #[test]
    fn recent_entries_are_listed_newest_first_and_open_their_slot() {
        let fixture = Fixture::with(vec![
            saved("2026-12-01", Slot::Morning, "First"),
            saved("2026-12-02", Slot::Evening, "Latest"),
            saved("2026-12-02", Slot::Morning, "Middle"),
        ]);
        let mut reading = opened(&fixture, Tab::Recent);
        let dates: Vec<_> = reading
            .recent()
            .entries()
            .iter()
            .map(|entry| (entry.date.as_str(), entry.slot))
            .collect();
        // Newest date first and Morning before Evening, as the desktop's My Journal lists.
        assert_eq!(
            dates,
            [
                ("2026-12-02", Slot::Morning),
                ("2026-12-02", Slot::Evening),
                ("2026-12-01", Slot::Morning)
            ]
        );
        assert_eq!(reading.recent().highlight(), 0);
        assert!(!reading.recent().is_cut());
        press(
            &mut reading,
            &[KeyCode::Down, KeyCode::Down, KeyCode::Down],
            &fixture,
        );
        assert_eq!(reading.recent().highlight(), 2);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-12-01"), Slot::Morning)
        );
        press(&mut reading, &[KeyCode::Home, KeyCode::Char('j')], &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-12-02"), Slot::Evening)
        );
        // An empty journal opens nothing.
        let empty = Fixture::default();
        let mut reading = opened(&empty, Tab::Recent);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &empty),
            Request::Nothing
        );
        assert!(reading.recent().entries().is_empty());
    }

    #[test]
    fn a_long_journal_lists_the_latest_entries_and_says_the_list_is_cut() {
        let mut entries = Vec::new();
        let mut day = date("2026-01-01");
        for _ in 0..(RECENT_LIMIT + 5) {
            entries.push(saved(
                &day.format("%Y-%m-%d").to_string(),
                Slot::Morning,
                "x",
            ));
            day = day.succ_opt().unwrap();
        }
        let fixture = Fixture::with(entries);
        let reading = opened(&fixture, Tab::Recent);
        assert_eq!(reading.recent().entries().len(), RECENT_LIMIT);
        assert!(reading.recent().is_cut());
        assert_eq!(reading.recent().entries()[0].date, "2026-04-15");
        // Exactly as many entries as the list shows leaves nothing out.
        fixture.entries.borrow_mut().truncate(RECENT_LIMIT);
        let reading = opened(&fixture, Tab::Recent);
        assert_eq!(reading.recent().entries().len(), RECENT_LIMIT);
        assert!(!reading.recent().is_cut());
    }

    /// terminal-journal — Reading in the terminal / Search covers the whole entry: a word in
    /// a difficulty answer finds its entry, and the search runs after a quiet moment.
    #[test]
    fn search_runs_after_a_pause_and_finds_a_word_in_a_reflection_answer() {
        let mut difficult = saved("2026-12-01", Slot::Evening, "Nothing to see.");
        difficult.reflection.difficulty = "Fatigue".to_owned();
        let fixture = Fixture::with(vec![
            difficult,
            saved("2026-12-02", Slot::Morning, "A fatigue-free day"),
        ]);
        let mut reading = opened(&fixture, Tab::Search);
        assert!(reading.search().is_empty());
        type_text(&mut reading, "fatigue", &fixture);
        assert!(!reading.search().is_current());
        assert!(reading.search().results().is_empty());
        assert!(!reading.search_due(now()));
        assert!(reading.search_due(now() + SEARCH_DELAY));
        reading.run_search(&fixture);
        assert!(reading.search().is_current());
        let found: Vec<_> = reading
            .search()
            .results()
            .iter()
            .map(|entry| entry.date.as_str())
            .collect();
        assert_eq!(found, ["2026-12-02", "2026-12-01"]);
        press(&mut reading, &[KeyCode::Down], &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-12-01"), Slot::Evening)
        );
        // Searching saved nothing.
        assert_eq!(fixture.saves.get(), 0);
        // Enter before the pause runs the search instead of opening.
        type_text(&mut reading, " free", &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Nothing
        );
        assert_eq!(reading.search().results().len(), 1);
        assert_eq!(reading.search().words(), "fatigue free");
        // Emptying the words clears the results.
        for _ in 0.."fatigue free".len() {
            press(&mut reading, &[KeyCode::Backspace], &fixture);
        }
        reading.run_search(&fixture);
        assert!(reading.search().results().is_empty());
        assert!(reading.search().is_empty());
    }

    #[test]
    fn search_words_keep_to_one_line_and_pastes_count_as_typing() {
        let fixture = Fixture::with(vec![saved("2026-12-01", Slot::Morning, "Tea time")]);
        let mut reading = opened(&fixture, Tab::Search);
        reading.paste("tea\ntime", now());
        assert_eq!(reading.search().words(), "tea time");
        assert!(reading.search_due(now() + SEARCH_DELAY));
        reading.run_search(&fixture);
        assert_eq!(reading.search().results().len(), 1);
        // Leaving and returning keeps the words and runs the search again.
        assert_eq!(
            press(&mut reading, &[KeyCode::Esc], &fixture),
            Request::Close
        );
        reading.open(None, today(), today(), &fixture);
        assert_eq!(reading.tab(), Tab::Search);
        assert_eq!(reading.search().words(), "tea time");
        assert_eq!(reading.search().results().len(), 1);
    }

    /// terminal-journal — Reading in the terminal / Calendar to a day: a marked day opens on
    /// its first entry, and returning keeps the browsed month.
    #[test]
    fn the_calendar_opens_a_day_and_keeps_its_month_on_return() {
        let fixture = Fixture::with(vec![saved("2026-11-20", Slot::Evening, "Earlier")]);
        let mut reading = opened(&fixture, Tab::Calendar);
        assert_eq!(reading.calendar().focus(), today());
        press(&mut reading, &[KeyCode::PageUp], &fixture);
        assert_eq!(reading.calendar().month(), date("2026-11-01"));
        assert_eq!(reading.calendar().focus(), date("2026-11-03"));
        for _ in 0..17 {
            press(&mut reading, &[KeyCode::Right], &fixture);
        }
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-11-20"), Slot::Evening)
        );
        // The day view shows 20 November; returning from it keeps November.
        reading.open(None, date("2026-11-20"), today(), &fixture);
        assert_eq!(reading.tab(), Tab::Calendar);
        assert_eq!(reading.calendar().month(), date("2026-11-01"));
        assert_eq!(reading.calendar().focus(), date("2026-11-20"));
        // Opening from a date chosen in the day view starts from that date.
        reading.open(None, date("2027-02-14"), today(), &fixture);
        assert_eq!(reading.calendar().month(), date("2027-02-01"));
        assert_eq!(reading.calendar().focus(), date("2027-02-14"));
        // An unmarked day opens on Morning.
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2027-02-14"), Slot::Morning)
        );
        press(&mut reading, &[KeyCode::Char('t')], &fixture);
        assert_eq!(reading.calendar().focus(), today());
    }

    #[test]
    fn week_bounds_are_monday_to_sunday() {
        assert_eq!(
            week_of(date("2026-12-03")),
            (date("2026-11-30"), date("2026-12-06"))
        );
        assert_eq!(
            week_of(date("2026-11-30")),
            (date("2026-11-30"), date("2026-12-06"))
        );
        assert_eq!(
            week_of(date("2026-12-06")),
            (date("2026-11-30"), date("2026-12-06"))
        );
    }

    /// terminal-journal — Reading in the terminal / Weekly notes: the notes are saved as the
    /// next revision after a pause, on Escape and when leaving the week.
    #[test]
    fn weekly_notes_are_saved_after_a_pause_and_when_the_week_is_left() {
        let fixture = Fixture::with(vec![saved("2026-12-01", Slot::Morning, "Tuesday")]);
        let mut reading = opened(&fixture, Tab::Week);
        let week = reading.week();
        assert_eq!(week.start(), date("2026-11-30"));
        assert_eq!(week.end(), date("2026-12-06"));
        assert_eq!(week.row(), WeekRow::Day(0));
        assert_eq!(week.reviewed().unwrap().report.entries, 1);
        assert!(!week.editing());
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        assert!(reading.week().editing());
        assert_eq!(reading.week().row(), WeekRow::Notes);
        type_text(&mut reading, "A quiet week.", &fixture);
        assert!(reading.is_dirty());
        assert!(!reading.due(now()));
        assert!(reading.due(now() + AUTOSAVE_DELAY));
        assert!(reading.save(&fixture));
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").cloned(),
            Some(("A quiet week.".to_owned(), 1))
        );
        assert!(!reading.is_dirty());
        type_text(&mut reading, "\nTwo lines.", &fixture);
        press(&mut reading, &[KeyCode::Esc], &fixture);
        assert!(!reading.week().editing());
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").cloned(),
            Some(("A quiet week.\nTwo lines.".to_owned(), 2))
        );
        // Leaving the week with the arrow keys saves too, and the next week has its own notes.
        press(&mut reading, &[KeyCode::Enter], &fixture);
        type_text(&mut reading, "!", &fixture);
        press(&mut reading, &[KeyCode::Esc, KeyCode::Right], &fixture);
        assert_eq!(reading.week().start(), date("2026-12-07"));
        assert_eq!(reading.week().notes().text(), "");
        assert_eq!(fixture.notes.borrow().get("2026-11-30").unwrap().1, 3);
        press(&mut reading, &[KeyCode::Left], &fixture);
        assert_eq!(reading.week().notes().text(), "A quiet week.\nTwo lines.!");
        assert_eq!(fixture.saves.get(), 3);
        // Notes typed back to what is stored are not written again.
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "x", &fixture);
        press(&mut reading, &[KeyCode::Backspace, KeyCode::Esc], &fixture);
        assert_eq!(fixture.saves.get(), 3);
        // A word deleted with Control-W, and an undo, change the notes as typing does.
        press(&mut reading, &[KeyCode::Enter], &fixture);
        reading.input(control('w'), now(), today(), &fixture);
        assert!(reading.is_dirty());
        press(&mut reading, &[KeyCode::Esc], &fixture);
        // The editor deletes the punctuation before the caret as a word of its own.
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").unwrap().0,
            "A quiet week.\nTwo lines"
        );
        press(&mut reading, &[KeyCode::Enter], &fixture);
        reading.input(control('z'), now(), today(), &fixture);
        assert!(reading.is_dirty());
        press(&mut reading, &[KeyCode::Esc], &fixture);
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").unwrap().0,
            "A quiet week.\nTwo lines.!"
        );
    }

    /// terminal-journal — Reading in the terminal / Weekly notes: a failed save keeps the typed
    /// notes on screen, and the week stays until they are saved.
    #[test]
    fn a_failed_notes_save_keeps_the_text_and_the_week() {
        let fixture = Fixture::default();
        let mut reading = opened(&fixture, Tab::Week);
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "Kept", &fixture);
        fixture.failure.set(Some(Error::Storage));
        assert!(!reading.save(&fixture));
        assert_eq!(reading.failure(), Some(SaveFailure::Storage));
        assert_eq!(reading.week().notes().text(), "Kept");
        // Escape, Tab and the arrows keep the week while the notes are unsaved.
        press(&mut reading, &[KeyCode::Esc], &fixture);
        assert!(reading.week().editing());
        assert_eq!(
            press(&mut reading, &[KeyCode::Esc], &fixture),
            Request::Nothing
        );
        press(&mut reading, &[KeyCode::Tab], &fixture);
        assert_eq!(reading.tab(), Tab::Week);
        // Typing on keeps the failure until a save succeeds.
        type_text(&mut reading, "!", &fixture);
        assert_eq!(reading.failure(), Some(SaveFailure::Storage));
        fixture.failure.set(None);
        reading.input(control('s'), now(), today(), &fixture);
        assert_eq!(reading.failure(), None);
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").cloned(),
            Some(("Kept!".to_owned(), 1))
        );
        assert_eq!(
            press(&mut reading, &[KeyCode::Esc], &fixture),
            Request::Nothing
        );
        assert!(!reading.week().editing());
        assert_eq!(
            press(&mut reading, &[KeyCode::Esc], &fixture),
            Request::Close
        );
    }

    /// weekly-reviews — Authorship and source freshness / Notes changed elsewhere: Control-S
    /// keeps the typed text over the stored notes, Control-R loads them.
    #[test]
    fn a_conflict_keeps_the_text_until_it_is_kept_or_the_saved_notes_are_loaded() {
        let fixture = Fixture::default();
        fixture
            .notes
            .borrow_mut()
            .insert("2026-11-30".to_owned(), ("Stored".to_owned(), 1));
        let mut reading = opened(&fixture, Tab::Week);
        assert_eq!(reading.week().notes().text(), "Stored");
        press(
            &mut reading,
            &[KeyCode::End, KeyCode::Enter, KeyCode::End],
            &fixture,
        );
        type_text(&mut reading, " and typed", &fixture);
        // The desktop app saved the week meanwhile.
        fixture
            .notes
            .borrow_mut()
            .insert("2026-11-30".to_owned(), ("Changed elsewhere".to_owned(), 2));
        assert!(!reading.save(&fixture));
        assert_eq!(reading.failure(), Some(SaveFailure::Conflict));
        assert_eq!(reading.week().notes().text(), "Stored and typed");
        // A pause does not meet the same newer revision again.
        assert!(!reading.due(now() + AUTOSAVE_DELAY * 2));
        reading.input(control('r'), now(), today(), &fixture);
        assert_eq!(reading.week().notes().text(), "Changed elsewhere");
        assert_eq!(reading.failure(), None);
        assert!(!reading.is_dirty());
        // Keeping the typed text saves it over the stored notes.
        type_text(&mut reading, "?", &fixture);
        fixture
            .notes
            .borrow_mut()
            .insert("2026-11-30".to_owned(), ("Changed again".to_owned(), 3));
        assert!(!reading.save(&fixture));
        assert_eq!(reading.failure(), Some(SaveFailure::Conflict));
        reading.input(control('s'), now(), today(), &fixture);
        assert_eq!(reading.failure(), None);
        assert_eq!(
            fixture.notes.borrow().get("2026-11-30").cloned(),
            Some(("Changed elsewhere?".to_owned(), 4))
        );
    }

    /// terminal-journal — Reading in the terminal / Days without entries: a week's day opens
    /// on its first entry, or on Morning when it has none.
    #[test]
    fn a_day_of_the_week_opens_in_the_day_view() {
        let fixture = Fixture::with(vec![saved("2026-12-02", Slot::Evening, "Wednesday")]);
        let mut reading = opened(&fixture, Tab::Week);
        press(&mut reading, &[KeyCode::Down, KeyCode::Down], &fixture);
        assert_eq!(reading.week().row(), WeekRow::Day(2));
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-12-02"), Slot::Evening)
        );
        press(&mut reading, &[KeyCode::Up], &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("2026-12-01"), Slot::Morning)
        );
        for _ in 0..9 {
            press(&mut reading, &[KeyCode::Down], &fixture);
        }
        assert_eq!(reading.week().row(), WeekRow::Notes);
        press(&mut reading, &[KeyCode::Up], &fixture);
        assert_eq!(reading.week().row(), WeekRow::Day(6));
    }

    /// weekly-reviews — Local weekly reflection / This week followed into a new week, and New
    /// week while writing notes.
    #[test]
    fn the_week_follows_today_into_a_new_week_unless_notes_are_typed() {
        let fixture = Fixture::default();
        let mut reading = opened(&fixture, Tab::Week);
        // A new day in the same week changes nothing.
        reading.follow(date("2026-12-04"), &fixture);
        assert_eq!(reading.week().start(), date("2026-11-30"));
        reading.follow(date("2026-12-07"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-07"));
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "Monday thoughts", &fixture);
        reading.follow(date("2026-12-14"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-07"));
        // Saved notes still being edited keep their week, text and caret.
        assert!(reading.save(&fixture));
        reading.follow(date("2026-12-14"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-07"));
        assert!(reading.week().editing());
        assert_eq!(reading.week().notes().text(), "Monday thoughts");
        press(&mut reading, &[KeyCode::Esc], &fixture);
        reading.follow(date("2026-12-14"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-14"));
        // A chosen week stays.
        press(&mut reading, &[KeyCode::Left], &fixture);
        reading.follow(date("2026-12-21"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-07"));
        reading.input(key(KeyCode::Char('t')), now(), date("2026-12-14"), &fixture);
        assert_eq!(reading.week().start(), date("2026-12-14"));
    }

    /// weekly-reviews — Local weekly reflection / First or last journal week and Week that
    /// ends in year 10000.
    #[test]
    fn weeks_stop_at_the_first_and_last_journal_weeks() {
        let fixture = Fixture::default();
        let mut reading = Reading::new(date("0001-01-03"), today());
        reading.open(Some(Tab::Week), date("0001-01-03"), today(), &fixture);
        assert_eq!(reading.week().start(), date("0001-01-01"));
        press(&mut reading, &[KeyCode::Left], &fixture);
        assert_eq!(reading.week().start(), date("0001-01-01"));
        let mut reading = Reading::new(date("9999-12-31"), today());
        reading.open(Some(Tab::Week), date("9999-12-31"), today(), &fixture);
        assert_eq!(reading.week().start(), date("9999-12-27"));
        assert_eq!(
            reading.week().end().format("%Y-%m-%d").to_string(),
            "+10000-01-02"
        );
        // Its entries are read up to the last journal date.
        assert!(
            fixture
                .reads
                .borrow()
                .contains(&"9999-12-27..9999-12-31".to_owned())
        );
        press(&mut reading, &[KeyCode::Right], &fixture);
        assert_eq!(reading.week().start(), date("9999-12-27"));
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "Last week", &fixture);
        assert!(reading.save(&fixture));
        assert_eq!(
            fixture.notes.borrow().get("9999-12-27").cloned(),
            Some(("Last week".to_owned(), 1))
        );
    }

    #[test]
    fn a_failed_read_is_reported_and_the_notes_stay() {
        let fixture = Fixture::default();
        let mut reading = opened(&fixture, Tab::Week);
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "Mine", &fixture);
        press(&mut reading, &[KeyCode::Esc], &fixture);
        fixture.unreadable.set(true);
        reading.open(None, today(), today(), &fixture);
        assert!(reading.week().read_failed());
        assert!(reading.week().reviewed().is_none());
        assert_eq!(reading.week().notes().text(), "Mine");
        press(&mut reading, &[KeyCode::Tab], &fixture);
        assert!(reading.recent().read_failed());
        press(&mut reading, &[KeyCode::Tab], &fixture);
        assert!(reading.calendar().read_failed());
    }

    /// A week whose read fails shows no notes, and saves none, from the week left.
    #[test]
    fn a_week_that_cannot_be_read_shows_no_notes_of_the_week_left() {
        let fixture = Fixture::default();
        fixture
            .notes
            .borrow_mut()
            .insert("2026-11-30".to_owned(), ("Last week's words".to_owned(), 2));
        let mut reading = opened(&fixture, Tab::Week);
        assert_eq!(reading.week().notes().text(), "Last week's words");
        assert_eq!(reading.save_state(), "Saved");
        fixture.unreadable.set(true);
        press(&mut reading, &[KeyCode::Right], &fixture);
        let week = reading.week();
        assert_eq!(week.start(), date("2026-12-07"));
        assert!(week.read_failed());
        assert_eq!(week.notes().text(), "");
        assert_eq!(reading.save_state(), "");
        // Once the journal is readable, the new week's own notes are read.
        fixture.unreadable.set(false);
        press(&mut reading, &[KeyCode::Char('t')], &fixture);
        press(&mut reading, &[KeyCode::Right], &fixture);
        assert!(!reading.week().read_failed());
        assert_eq!(reading.week().notes().text(), "");
        assert_eq!(
            fixture.notes.borrow().get("2026-12-07"),
            None,
            "nothing was written into the new week"
        );
    }

    /// weekly-reviews — Notes changed elsewhere: Control-R loads the stored notes only when
    /// the week can be read; otherwise the typed notes stay, with the conflict.
    #[test]
    fn control_r_keeps_the_typed_notes_when_the_week_cannot_be_read() {
        let fixture = Fixture::default();
        let mut reading = opened(&fixture, Tab::Week);
        press(&mut reading, &[KeyCode::End, KeyCode::Enter], &fixture);
        type_text(&mut reading, "Typed here", &fixture);
        fixture
            .notes
            .borrow_mut()
            .insert("2026-11-30".to_owned(), ("Changed elsewhere".to_owned(), 1));
        assert!(!reading.save(&fixture));
        assert_eq!(reading.failure(), Some(SaveFailure::Conflict));
        fixture.unreadable.set(true);
        reading.input(control('r'), now(), today(), &fixture);
        assert_eq!(reading.week().notes().text(), "Typed here");
        assert!(reading.is_dirty());
        assert_eq!(reading.failure(), Some(SaveFailure::Conflict));
        assert_eq!(reading.save_state(), "Couldn't save");
        fixture.unreadable.set(false);
        reading.input(control('r'), now(), today(), &fixture);
        assert_eq!(reading.week().notes().text(), "Changed elsewhere");
        assert!(!reading.is_dirty());
    }

    /// The last journal week's Saturday and Sunday fall in the year 10000, which no day view
    /// shows: Enter on them opens nothing.
    #[test]
    fn the_last_weeks_days_in_the_year_10000_open_nothing() {
        let fixture = Fixture::default();
        let mut reading = Reading::new(date("9999-12-31"), today());
        reading.open(Some(Tab::Week), date("9999-12-31"), today(), &fixture);
        for _ in 0..5 {
            press(&mut reading, &[KeyCode::Down], &fixture);
        }
        assert_eq!(reading.week().row(), WeekRow::Day(5));
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Nothing
        );
        press(&mut reading, &[KeyCode::Down], &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Nothing
        );
        press(&mut reading, &[KeyCode::Up, KeyCode::Up], &fixture);
        assert_eq!(
            press(&mut reading, &[KeyCode::Enter], &fixture),
            Request::Open(date("9999-12-31"), Slot::Morning)
        );
    }
}
