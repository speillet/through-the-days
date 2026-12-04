//! What the terminal shows, and how keys move through it.
//!
//! The view follows today's journal date in the preference time zone until the person moves to
//! another date; it opens on Morning, as the desktop's Today does. Dates stay between 1 January
//! 0001 and 31 December 9999, the range a journal date can take.

use chrono::{DateTime, Days, NaiveDate, Utc};
use journal_core::{Entry, Error, Journal, Preferences, Slot};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Rows moved by Page Up and Page Down.
const PAGE: u16 = 10;

/// Where entries come from: the journal, or a fixture in tests.
pub trait Entries {
    /// The saved entries of `date` (`YYYY-MM-DD`), not including trashed ones.
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error>;
}

impl Entries for Journal {
    fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
        Journal::entries_on(self, date)
    }
}

/// Whether the session goes on after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Continue,
    Quit,
}

/// The state of the terminal view.
#[derive(Debug)]
pub struct App {
    today: NaiveDate,
    date: NaiveDate,
    slot: Slot,
    /// The view moves to the new date at midnight until the person picks another date.
    follow_today: bool,
    entries: Vec<Entry>,
    read_failed: bool,
    scroll: u16,
    max_scroll: u16,
    help: bool,
    scores_hidden: bool,
    gentle: bool,
    preferences_unreadable: bool,
}

impl App {
    pub fn new(
        preferences: &Preferences,
        preferences_unreadable: bool,
        now: DateTime<Utc>,
    ) -> Self {
        let today = journal_date(preferences, now);
        Self {
            today,
            date: today,
            slot: Slot::Morning,
            follow_today: true,
            entries: Vec::new(),
            read_failed: false,
            scroll: 0,
            max_scroll: 0,
            help: false,
            scores_hidden: preferences.gentle || !preferences.show_scores,
            gentle: preferences.gentle,
            preferences_unreadable,
        }
    }

    /// Reads the entries of the date shown.
    pub fn load(&mut self, source: &impl Entries) {
        match source.entries_on(&self.date.format("%Y-%m-%d").to_string()) {
            Ok(entries) => {
                self.entries = entries;
                self.read_failed = false;
            }
            Err(_) => {
                self.entries.clear();
                self.read_failed = true;
            }
        }
        self.scroll = 0;
    }

    /// Applies one key.
    pub fn handle(&mut self, key: KeyEvent, source: &impl Entries) -> Control {
        if key.kind != KeyEventKind::Press {
            return Control::Continue;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('c' | 'q') if control => return Control::Quit,
            KeyCode::Char('q') => return Control::Quit,
            KeyCode::Esc if self.help => self.help = false,
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Left | KeyCode::Char('h') => self.move_by(-1, source),
            KeyCode::Right | KeyCode::Char('l') => self.move_by(1, source),
            KeyCode::Char('t') => self.go_today(source),
            KeyCode::Tab | KeyCode::BackTab => self.choose(self.other_slot()),
            KeyCode::Char('m') => self.choose(Slot::Morning),
            KeyCode::Char('e') => self.choose(Slot::Evening),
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

    /// Follows the journal date across midnight in the preference time zone.
    pub fn tick(&mut self, now: DateTime<Utc>, preferences: &Preferences, source: &impl Entries) {
        let today = journal_date(preferences, now);
        if today == self.today {
            return;
        }
        let previous = self.today;
        self.today = today;
        if self.follow_today && self.date == previous {
            self.date = today;
            self.load(source);
        }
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

    /// Scores stay hidden in Gentle view and when the person turned scores off.
    pub fn scores_hidden(&self) -> bool {
        self.scores_hidden
    }

    /// Gentle view also hides the completion state.
    pub fn gentle(&self) -> bool {
        self.gentle
    }

    pub fn preferences_unreadable(&self) -> bool {
        self.preferences_unreadable
    }

    fn other_slot(&self) -> Slot {
        match self.slot {
            Slot::Morning => Slot::Evening,
            Slot::Evening => Slot::Morning,
        }
    }

    fn choose(&mut self, slot: Slot) {
        if slot != self.slot {
            self.slot = slot;
            self.scroll = 0;
        }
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
        self.load(source);
    }

    fn go_today(&mut self, source: &impl Entries) {
        self.follow_today = true;
        if self.date != self.today {
            self.date = self.today;
            self.load(source);
        }
    }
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
    use super::{App, Control, Entries};
    use chrono::{DateTime, NaiveDate, Utc};
    use journal_core::{Entry, Error, Preferences, Slot};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use std::cell::RefCell;

    /// Entries for a few dates, counting reads.
    #[derive(Default)]
    struct Fixture {
        entries: Vec<Entry>,
        reads: RefCell<Vec<String>>,
    }

    impl Entries for Fixture {
        fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
            self.reads.borrow_mut().push(date.to_owned());
            Ok(self
                .entries
                .iter()
                .filter(|entry| entry.date == date)
                .cloned()
                .collect())
        }
    }

    fn at(instant: &str) -> DateTime<Utc> {
        instant.parse().unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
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
        let fixture = Fixture {
            entries: vec![Entry::draft("2026-12-02", Slot::Evening)],
            ..Fixture::default()
        };
        let mut app = App::new(&Preferences::default(), false, at("2026-12-03T09:00:00Z"));
        app.load(&fixture);
        assert!(app.entry().is_none());
        app.handle(key(KeyCode::Left), &fixture);
        assert_eq!(app.date(), date("2026-12-02"));
        app.handle(key(KeyCode::Tab), &fixture);
        assert_eq!(app.slot(), Slot::Evening);
        assert_eq!(app.entry().unwrap().date, "2026-12-02");
        app.handle(key(KeyCode::Char('m')), &fixture);
        assert_eq!(app.slot(), Slot::Morning);
        app.handle(key(KeyCode::Right), &fixture);
        app.handle(key(KeyCode::Right), &fixture);
        assert_eq!(app.date(), date("2026-12-04"));
        app.handle(key(KeyCode::Char('t')), &fixture);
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
        let mut app = App::new(&Preferences::default(), false, at("0001-01-01T12:00:00Z"));
        app.handle(key(KeyCode::Left), &fixture);
        assert_eq!(app.date(), date("0001-01-01"));
        let mut app = App::new(&Preferences::default(), false, at("9999-12-31T12:00:00Z"));
        app.handle(key(KeyCode::Right), &fixture);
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
        app.handle(key(KeyCode::Left), &fixture);
        app.tick(at("2026-12-04T11:00:00Z"), &preferences, &fixture);
        assert_eq!(app.today(), date("2026-12-05"));
        assert_eq!(app.date(), date("2026-12-03"));
    }

    #[test]
    fn scrolling_stays_within_the_drawn_content() {
        let fixture = Fixture::default();
        let mut app = App::new(&Preferences::default(), false, at("2026-12-03T09:00:00Z"));
        app.set_max_scroll(3);
        for _ in 0..5 {
            app.handle(key(KeyCode::Down), &fixture);
        }
        assert_eq!(app.scroll(), 3);
        app.handle(key(KeyCode::Home), &fixture);
        assert_eq!(app.scroll(), 0);
        app.handle(key(KeyCode::End), &fixture);
        assert_eq!(app.scroll(), 3);
        app.set_max_scroll(1);
        assert_eq!(app.scroll(), 1);
    }

    #[test]
    fn q_and_control_keys_quit_and_help_toggles() {
        let fixture = Fixture::default();
        let mut app = App::new(&Preferences::default(), false, at("2026-12-03T09:00:00Z"));
        assert_eq!(
            app.handle(key(KeyCode::Char('?')), &fixture),
            Control::Continue
        );
        assert!(app.help());
        app.handle(key(KeyCode::Esc), &fixture);
        assert!(!app.help());
        assert_eq!(app.handle(key(KeyCode::Char('q')), &fixture), Control::Quit);
        let control_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(app.handle(control_c, &fixture), Control::Quit);
    }

    #[test]
    fn gentle_view_and_the_scores_preference_hide_scores() {
        let now = at("2026-12-03T09:00:00Z");
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let hidden = Preferences {
            show_scores: false,
            ..Preferences::default()
        };
        assert!(App::new(&gentle, false, now).scores_hidden());
        assert!(App::new(&hidden, false, now).scores_hidden());
        assert!(!App::new(&Preferences::default(), false, now).scores_hidden());
    }
}
