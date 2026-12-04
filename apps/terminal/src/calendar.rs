//! The month calendar: a Monday-first grid of the month shown, marking the days that hold a
//! Morning or an Evening entry, with a focused day whose entries are previewed and can be
//! opened.
//!
//! Months stay between January 0001 and December 9999, the range a journal date can take, and
//! moves that would pass those limits do nothing. Paging a month keeps the focused day of the
//! month, clamped in a shorter month; moving by a day or a week across the month's edge shows
//! the focused day's month. Days without entries are shown as they are: nothing is counted,
//! missed or owed.

use crate::app::{Entries, first_date, last_date};
use chrono::{Datelike, Days, Months, NaiveDate, Weekday};
use journal_core::{Entry, Slot};

/// The month calendar and its focused day.
pub struct Calendar {
    /// The first day of the month shown.
    month: NaiveDate,
    focus: NaiveDate,
    /// The month's saved entries, Morning before Evening on a date.
    entries: Vec<Entry>,
    read_failed: bool,
    /// The focused day was reached as today's, not chosen; at midnight it moves on to the new
    /// date, as the desktop's calendar does.
    follow_today: bool,
}

impl Calendar {
    /// A calendar focused on `date`, in its month. `today` says whether that date is today's,
    /// so that the focus follows the date across midnight until another day is chosen.
    pub fn new(date: NaiveDate, today: bool) -> Self {
        Self {
            month: first_of_month(date),
            focus: date,
            entries: Vec::new(),
            read_failed: false,
            follow_today: today,
        }
    }

    /// Reads the entries of the month shown.
    pub fn load(&mut self, source: &impl Entries) {
        let from = self.month.format("%Y-%m-%d").to_string();
        let to = last_of_month(self.month).format("%Y-%m-%d").to_string();
        match source.entries_between(&from, &to) {
            Ok(entries) => {
                self.entries = entries;
                self.read_failed = false;
            }
            Err(_) => {
                self.entries.clear();
                self.read_failed = true;
            }
        }
    }

    /// The first day of the month shown.
    pub fn month(&self) -> NaiveDate {
        self.month
    }

    pub fn focus(&self) -> NaiveDate {
        self.focus
    }

    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    /// The weeks of the month shown, Monday first, with `None` for the days of the months
    /// around it.
    pub fn weeks(&self) -> Vec<[Option<NaiveDate>; 7]> {
        let last = last_of_month(self.month);
        let mut weeks = Vec::with_capacity(6);
        let mut week = [None; 7];
        let mut day = self.month;
        loop {
            week[day.weekday().num_days_from_monday() as usize] = Some(day);
            if day == last {
                weeks.push(week);
                return weeks;
            }
            if day.weekday() == Weekday::Sun {
                weeks.push(week);
                week = [None; 7];
            }
            let Some(next) = day.succ_opt() else {
                weeks.push(week);
                return weeks;
            };
            day = next;
        }
    }

    /// The saved entries of `date`, Morning before Evening.
    pub fn entries_on(&self, date: NaiveDate) -> impl Iterator<Item = &Entry> {
        let key = date.format("%Y-%m-%d").to_string();
        self.entries.iter().filter(move |entry| entry.date == key)
    }

    /// Whether `date` holds an entry in `slot`.
    pub fn has_entry(&self, date: NaiveDate, slot: Slot) -> bool {
        self.entries_on(date).any(|entry| entry.slot == slot)
    }

    /// Moves the focus by `days`, showing the focused day's month.
    pub fn move_days(&mut self, days: i64, source: &impl Entries) {
        let moved = if days < 0 {
            self.focus.checked_sub_days(Days::new(days.unsigned_abs()))
        } else {
            self.focus.checked_add_days(Days::new(days.unsigned_abs()))
        };
        if let Some(date) = moved.filter(in_journal_range) {
            self.go_to(date, source);
        }
    }

    /// Shows the month `months` away, keeping the focused day of the month, clamped in a
    /// shorter month.
    pub fn page(&mut self, months: i32, source: &impl Entries) {
        let moved = if months < 0 {
            self.month
                .checked_sub_months(Months::new(months.unsigned_abs()))
        } else {
            self.month
                .checked_add_months(Months::new(months.unsigned_abs()))
        };
        let Some(month) = moved.filter(in_journal_range) else {
            return;
        };
        let day = self.focus.day().min(last_of_month(month).day());
        let focus = month.with_day(day).unwrap_or(month);
        self.go_to(focus, source);
    }

    /// Focuses today, in its month.
    pub fn go_today(&mut self, today: NaiveDate, source: &impl Entries) {
        self.go_to(today, source);
        self.follow_today = true;
    }

    /// Focuses the first day of the month shown.
    pub fn go_first(&mut self, source: &impl Entries) {
        self.go_to(self.month, source);
    }

    /// Focuses the last day of the month shown.
    pub fn go_last(&mut self, source: &impl Entries) {
        self.go_to(last_of_month(self.month), source);
    }

    /// At midnight, a focus that followed today moves on to the new date.
    pub fn follow(&mut self, today: NaiveDate, source: &impl Entries) {
        if self.follow_today && self.focus != today {
            self.go_to(today, source);
            self.follow_today = true;
        }
    }

    /// Focuses `date`, reading its month when it is not the one shown. Choosing a day ends
    /// following today.
    fn go_to(&mut self, date: NaiveDate, source: &impl Entries) {
        self.focus = date;
        self.follow_today = false;
        let month = first_of_month(date);
        if month != self.month {
            self.month = month;
            self.load(source);
        }
    }
}

fn in_journal_range(date: &NaiveDate) -> bool {
    (first_date()..=last_date()).contains(date)
}

/// The first day of `date`'s month.
pub fn first_of_month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap_or(date)
}

/// The last day of `date`'s month.
pub fn last_of_month(date: NaiveDate) -> NaiveDate {
    first_of_month(date)
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt())
        .unwrap_or(date)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{Calendar, first_of_month, last_of_month};
    use crate::fixture::Fixture;
    use chrono::NaiveDate;
    use journal_core::{Entry, Slot};

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn days(weeks: &[[Option<NaiveDate>; 7]]) -> Vec<Vec<Option<u32>>> {
        weeks
            .iter()
            .map(|week| {
                week.iter()
                    .map(|day| day.map(|day| day.format("%-d").to_string().parse().unwrap()))
                    .collect()
            })
            .collect()
    }

    /// terminal-journal — Reading in the terminal / Calendar to a day: the grid is Monday
    /// first, and a day is marked only for the slots it holds.
    #[test]
    fn the_month_is_laid_out_monday_first_with_its_entries_marked() {
        let fixture = Fixture::with(vec![
            Entry::draft("2026-12-03", Slot::Morning),
            Entry::draft("2026-12-03", Slot::Evening),
            Entry::draft("2026-12-25", Slot::Evening),
            Entry::draft("2026-11-30", Slot::Morning),
        ]);
        let mut calendar = Calendar::new(date("2026-12-03"), true);
        calendar.load(&fixture);
        assert_eq!(*fixture.reads.borrow(), ["2026-12-01..2026-12-31"]);
        let weeks = calendar.weeks();
        // 1 December 2026 is a Tuesday.
        assert_eq!(
            days(&weeks)[0],
            [None, Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]
        );
        assert_eq!(
            days(&weeks)[4][..4],
            [Some(28), Some(29), Some(30), Some(31)]
        );
        assert_eq!(weeks.len(), 5);
        assert!(calendar.has_entry(date("2026-12-03"), Slot::Morning));
        assert!(calendar.has_entry(date("2026-12-03"), Slot::Evening));
        assert!(!calendar.has_entry(date("2026-12-25"), Slot::Morning));
        assert!(calendar.has_entry(date("2026-12-25"), Slot::Evening));
        // A day without entries is simply unmarked.
        assert_eq!(calendar.entries_on(date("2026-12-04")).count(), 0);
        assert!(!calendar.read_failed());
    }

    #[test]
    fn february_fits_four_weeks_when_it_starts_on_a_monday() {
        // February 2027 starts on a Monday and has 28 days.
        let calendar = Calendar::new(date("2027-02-14"), false);
        let weeks = calendar.weeks();
        assert_eq!(weeks.len(), 4);
        assert_eq!(days(&weeks)[0][0], Some(1));
        assert_eq!(days(&weeks)[3][6], Some(28));
    }

    /// terminal-journal — Reading in the terminal / Calendar to a day: moving by a day or a
    /// week across the month's edge shows the focused day's month.
    #[test]
    fn moves_across_the_edge_of_the_month_show_the_new_month() {
        let fixture = Fixture::with(Vec::new());
        let mut calendar = Calendar::new(date("2026-12-01"), false);
        calendar.load(&fixture);
        calendar.move_days(-1, &fixture);
        assert_eq!(calendar.focus(), date("2026-11-30"));
        assert_eq!(calendar.month(), date("2026-11-01"));
        calendar.move_days(7, &fixture);
        assert_eq!(calendar.focus(), date("2026-12-07"));
        assert_eq!(calendar.month(), date("2026-12-01"));
        assert_eq!(fixture.reads.borrow().len(), 3);
        // A move within the month reads nothing again.
        calendar.move_days(1, &fixture);
        assert_eq!(fixture.reads.borrow().len(), 3);
    }

    /// Paging keeps the day of the month, clamped in a shorter month.
    #[test]
    fn paging_keeps_the_day_of_the_month_and_clamps_it() {
        let fixture = Fixture::with(Vec::new());
        let mut calendar = Calendar::new(date("2027-01-31"), false);
        calendar.page(1, &fixture);
        assert_eq!(calendar.focus(), date("2027-02-28"));
        calendar.page(1, &fixture);
        assert_eq!(calendar.focus(), date("2027-03-28"));
        calendar.page(-2, &fixture);
        assert_eq!(calendar.focus(), date("2027-01-28"));
        calendar.go_last(&fixture);
        assert_eq!(calendar.focus(), date("2027-01-31"));
        calendar.go_first(&fixture);
        assert_eq!(calendar.focus(), date("2027-01-01"));
        // A leap day is kept.
        let mut calendar = Calendar::new(date("2028-01-29"), false);
        calendar.page(1, &fixture);
        assert_eq!(calendar.focus(), date("2028-02-29"));
    }

    /// calendar-reading — Month navigation and markers / First and last months: nothing before
    /// 1 January 0001 or after 31 December 9999 is offered.
    #[test]
    fn moves_and_pages_stop_at_the_first_and_last_months() {
        let fixture = Fixture::with(Vec::new());
        let mut calendar = Calendar::new(date("0001-01-03"), false);
        calendar.page(-1, &fixture);
        calendar.move_days(-7, &fixture);
        assert_eq!(calendar.focus(), date("0001-01-03"));
        calendar.move_days(-2, &fixture);
        assert_eq!(calendar.focus(), date("0001-01-01"));
        calendar.move_days(-1, &fixture);
        assert_eq!(calendar.focus(), date("0001-01-01"));
        assert_eq!(calendar.weeks().len(), 5);
        let mut calendar = Calendar::new(date("9999-12-28"), false);
        calendar.page(1, &fixture);
        calendar.move_days(7, &fixture);
        assert_eq!(calendar.focus(), date("9999-12-28"));
        calendar.move_days(3, &fixture);
        assert_eq!(calendar.focus(), date("9999-12-31"));
        calendar.move_days(1, &fixture);
        assert_eq!(calendar.focus(), date("9999-12-31"));
        assert_eq!(
            calendar.weeks().last().unwrap()[4],
            Some(date("9999-12-31"))
        );
        assert_eq!(last_of_month(date("9999-12-01")), date("9999-12-31"));
        assert_eq!(first_of_month(date("0001-01-31")), date("0001-01-01"));
    }

    /// calendar-reading — Month navigation and markers / Today after paging and Today followed
    /// past midnight.
    #[test]
    fn today_returns_to_its_month_and_follows_midnight_until_a_day_is_chosen() {
        let fixture = Fixture::with(Vec::new());
        let mut calendar = Calendar::new(date("2026-12-03"), true);
        calendar.load(&fixture);
        calendar.page(-3, &fixture);
        assert_eq!(calendar.month(), date("2026-09-01"));
        calendar.go_today(date("2026-12-03"), &fixture);
        assert_eq!(
            (calendar.month(), calendar.focus()),
            (date("2026-12-01"), date("2026-12-03"))
        );
        calendar.follow(date("2026-12-04"), &fixture);
        assert_eq!(calendar.focus(), date("2026-12-04"));
        // A chosen day stays at midnight.
        calendar.move_days(-1, &fixture);
        calendar.follow(date("2026-12-05"), &fixture);
        assert_eq!(calendar.focus(), date("2026-12-03"));
        // Following today into a new month shows that month.
        let mut calendar = Calendar::new(date("2026-12-31"), true);
        calendar.load(&fixture);
        calendar.follow(date("2027-01-01"), &fixture);
        assert_eq!(
            (calendar.month(), calendar.focus()),
            (date("2027-01-01"), date("2027-01-01"))
        );
    }

    #[test]
    fn a_failed_read_marks_nothing() {
        let fixture = Fixture::with(vec![Entry::draft("2026-12-03", Slot::Morning)]);
        fixture.unreadable.set(true);
        let mut calendar = Calendar::new(date("2026-12-03"), false);
        calendar.load(&fixture);
        assert!(calendar.read_failed());
        assert!(!calendar.has_entry(date("2026-12-03"), Slot::Morning));
        fixture.unreadable.set(false);
        calendar.load(&fixture);
        assert!(!calendar.read_failed());
        assert!(calendar.has_entry(date("2026-12-03"), Slot::Morning));
    }
}
