//! Drawing the reading views: recent entries, the month calendar, search and the weekly review
//! with its notes. The header row carries the view's title, the row under it the four tabs with
//! the one shown in reverse video, and the footer the view's keys. Lists scroll to keep the
//! highlighted entry or the focused row on screen.

use crate::{
    app::App,
    calendar::Calendar,
    document,
    editor::drawn_width,
    reading::{RECENT_LIMIT, Reading, Recent, Search, Tab, Week, WeekRow},
    sanitize::inert,
    theme::Theme,
    view::{self, caret_position},
};
use chrono::NaiveDate;
use journal_core::{Entry, Measure, Slot, document_text, emotion_vocabulary};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

const RECENT_KEYS: &str = "↑/↓ entry · Enter open · Tab view · Esc back · ? keys · q quit";
const CALENDAR_KEYS: &str =
    "←/→ day · ↑/↓ week · Page Down/Up month · t today · Enter open · Esc back";
const SEARCH_KEYS: &str =
    "Type to search · ↑/↓ result · Enter open · Tab view · Esc back · Control-Q quit";
const WEEK_KEYS: &str =
    "←/→ week · t this week · ↑/↓ row · Enter open or edit · Tab view · Esc back";

/// The desktop's explanation of what search reads (D-017).
pub const SEARCH_HINT: &str = "Search matches words in titles, writing, check-in answers, actions, small wins and your own emotion words, ignoring letter case and Latin accents.";
/// The desktop's calendar legend; the terminal's markers have no colour to explain.
pub const CALENDAR_LEGEND: &str = "M: Morning. E: Evening. Empty dates stay empty.";
pub const NO_ENTRY_ON_DATE: &str = "No saved entry on this date.";
pub const NO_ENTRIES_MATCH: &str = "No entries match these words.";
pub const NO_ENTRIES_YET: &str = "No saved entries yet.";
/// Shown while the search for the words typed has not run yet.
pub const OPENING_ENTRIES: &str = "Opening saved entries…";
/// The desktop's words for a week without entries.
pub const EMPTY_WEEK: &str =
    "No recorded entries in this week. Your notes are still yours to write.";
/// The desktop's meta sentence of the weekly review, shortened to one row at 80 columns so
/// that the notes' label stays on the first screen.
pub const WEEK_META: &str = "Monday–Sunday ISO week; entries excluded from insights are omitted.";
/// The desktop's coverage note, under Gentle view.
pub const GENTLE_COVERAGE: &str =
    "Gentle view keeps recorded dates visible and hides optional measures and counts.";
/// The desktop's coverage note while scores are hidden, pointing to the desktop's settings.
pub const HIDDEN_SCORES_COVERAGE: &str = "Scores are hidden at the moment; you can show them in Through the Days, in Settings, under Writing. Recorded dates stay visible; optional measures and counts are not shown.";
pub const NOTES_LABEL: &str = "Your notes";
pub use crate::reading::NOTES_PLACEHOLDER;
/// Shown under writing-free entries in lists, as on the desktop.
pub const CHECK_IN_ONLY: &str = "A saved check-in, ready to revisit.";

/// Rows the notes editor takes.
const NOTES_ROWS: u16 = 6;
/// Columns a week's day label takes, such as "Wed 30 ".
const DAY_LABEL_WIDTH: usize = 7;
/// The indentation of an entry's second line and of the week's second entry.
const INDENT: &str = "    ";

/// The header row's title for the view shown.
pub fn title(reading: &Reading) -> String {
    match reading.tab() {
        Tab::Recent => "Recent entries".to_owned(),
        Tab::Calendar => reading.calendar().month().format("%B %Y").to_string(),
        Tab::Search => "Search".to_owned(),
        Tab::Week => {
            let week = reading.week();
            format!("{} to {}", long_date(week.start()), long_date(week.end()))
        }
    }
}

/// The four views as tabs, the one shown in reverse video.
pub fn tabs_line(reading: &Reading, theme: &Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for tab in Tab::ALL {
        let style = if tab == reading.tab() {
            theme.selected()
        } else {
            Style::default()
        };
        spans.push(Span::styled(format!(" {} ", tab.title()), style));
        spans.push(Span::raw("  "));
    }
    Line::from(spans)
}

/// The footer for the view shown.
pub fn keys(reading: &Reading) -> &'static str {
    match reading.tab() {
        Tab::Recent => RECENT_KEYS,
        Tab::Calendar => CALENDAR_KEYS,
        Tab::Search => SEARCH_KEYS,
        Tab::Week if reading.week().editing() => view::WRITING_KEYS,
        Tab::Week => WEEK_KEYS,
    }
}

/// The status row: counts unless Gentle view hides them, and the notes' save state.
pub fn status_line(app: &App, theme: &Theme) -> Line<'static> {
    let reading = app.reading();
    let gentle = !app.visibility().completion_prompts;
    let count = |n: usize| {
        if gentle {
            String::new()
        } else {
            plural(n, "saved entry", "saved entries")
        }
    };
    let text = match reading.tab() {
        Tab::Recent if reading.recent().read_failed() => String::new(),
        Tab::Recent => count(reading.recent().entries().len()),
        Tab::Calendar if reading.calendar().read_failed() => String::new(),
        Tab::Calendar => {
            let calendar = reading.calendar();
            let n = calendar
                .weeks()
                .iter()
                .flatten()
                .flatten()
                .map(|date| calendar.entries_on(*date).count())
                .sum();
            let text = count(n);
            if text.is_empty() {
                text
            } else {
                format!("{text} this month")
            }
        }
        Tab::Search => {
            let search = reading.search();
            let n = search.results().len();
            if search.is_current() && n > 0 && !gentle {
                if n == 1 {
                    "1 saved entry matches".to_owned()
                } else {
                    format!("{n} saved entries match")
                }
            } else {
                String::new()
            }
        }
        Tab::Week => {
            let state = app.save_state();
            if state.is_empty() {
                "Notes".to_owned()
            } else {
                return Line::from(vec![
                    Span::raw("Notes  ·  "),
                    Span::styled(
                        state,
                        if app.save_failure().is_some() {
                            theme.error()
                        } else {
                            theme.hint()
                        },
                    ),
                ]);
            }
        }
    };
    Line::from(text)
}

/// The keys of the reading views, for the keys list. It fits 80 × 24 with its border.
pub fn help_lines(theme: &Theme) -> Vec<Line<'static>> {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    vec![
        Line::from("Tab, Shift-Tab    next or previous view"),
        Line::from("Esc               back to the day"),
        Line::from("Enter             open the entry or day; on Your notes, edit them"),
        Line::from("↑  ↓  or  k  j    move; also Page Up, Page Down, Home, End"),
        Line::styled("Calendar", bold),
        Line::from("←  →  ↑  ↓        a day or a week"),
        Line::from("Page Down, Page Up  next or previous month, as Control-N, Control-P"),
        Line::from("t                 today"),
        Line::styled("Search", bold),
        Line::from("Type words; results follow after a short pause"),
        Line::styled("Week", bold),
        Line::from("←  →              previous or next week; also Page Down, Page Up"),
        Line::from("t                 this week"),
        Line::from("Esc, Control-S    stop editing the notes, or save them now"),
        Line::from("Control-R         after a conflict, load the saved notes"),
        Line::from("?  or  Esc        close this list"),
        Line::from("Control-L         draw the screen again"),
        Line::from("q  or  Control-C  quit while nothing is typed; Control-Q always"),
        Line::styled(
            "diary uses the journal while Through the Days is closed.",
            theme.hint(),
        ),
    ]
}

/// Draws the view shown in `area`.
pub fn draw(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let reading = app.reading();
    let scores_hidden = app.scores_hidden();
    match reading.tab() {
        Tab::Recent => draw_recent(frame, area, reading.recent(), theme),
        Tab::Calendar => draw_calendar(
            frame,
            area,
            reading.calendar(),
            app.today(),
            scores_hidden,
            theme,
        ),
        Tab::Search => draw_search(frame, area, reading.search(), theme),
        Tab::Week => draw_week(frame, area, app, reading.week(), theme),
    }
}

// -- Recent entries ---------------------------------------------------------------------------

fn draw_recent(frame: &mut Frame, area: Rect, recent: &Recent, theme: &Theme) {
    let mut top = Vec::new();
    if recent.read_failed() {
        top.extend(document::text_lines(
            "Recent entries could not be read. Try again, or quit and open Through the Days.",
            "",
            theme.error(),
            area.width,
            theme,
        ));
    } else if recent.entries().is_empty() {
        top.push(Line::from(NO_ENTRIES_YET));
    } else if recent.is_cut() {
        top.extend(document::text_lines(
            &format!(
                "The latest {RECENT_LIMIT} entries. The calendar and search reach the others."
            ),
            "",
            theme.hint(),
            area.width,
            theme,
        ));
    }
    if !top.is_empty() {
        top.push(Line::from(""));
    }
    draw_entries(
        frame,
        area,
        top,
        recent.entries(),
        recent.highlight(),
        theme,
    );
}

/// Draws `top`, then `entries` scrolled to the highlighted one.
fn draw_entries(
    frame: &mut Frame,
    area: Rect,
    top: Vec<Line<'static>>,
    entries: &[Entry],
    highlight: usize,
    theme: &Theme,
) {
    let rows = u16::try_from(top.len())
        .unwrap_or(u16::MAX)
        .min(area.height);
    let [head, list] = Layout::vertical([Constraint::Length(rows), Constraint::Min(0)]).areas(area);
    frame.render_widget(Paragraph::new(top), head);
    let mut lines = Vec::new();
    let mut focus = None;
    for (index, entry) in entries.iter().enumerate() {
        let start = lines.len();
        lines.extend(entry_lines(entry, index == highlight, list.width, theme));
        if index == highlight {
            focus = Some((start, lines.len()));
        }
    }
    let scroll = scroll_for(focus, usize::from(list.height));
    frame.render_widget(
        Paragraph::new(lines).scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0)),
        list,
    );
}

/// The first row shown: as near the top as possible with the whole focused block on screen, or
/// its start when it is taller than the screen.
fn scroll_for(focus: Option<(usize, usize)>, height: usize) -> usize {
    focus.map_or(0, |(start, end)| end.saturating_sub(height).min(start))
}

/// An entry in a list: its date, slot and status, then its title or the start of its writing.
fn entry_lines(entry: &Entry, highlighted: bool, width: u16, theme: &Theme) -> Vec<Line<'static>> {
    let marker = if highlighted { "▸ " } else { "  " };
    let style = if highlighted {
        theme.selected()
    } else {
        Style::default().add_modifier(Modifier::BOLD)
    };
    let heading = format!(
        "{} · {} · {}",
        long_date_of(&entry.date),
        slot_name(entry.slot),
        status(entry)
    );
    let room = usize::from(width).saturating_sub(INDENT.len());
    let (text, style_of_text) = match excerpt(entry) {
        Some(text) => (text, Style::default()),
        None => (CHECK_IN_ONLY.to_owned(), theme.hint()),
    };
    vec![
        Line::from(vec![Span::raw(marker), Span::styled(heading, style)]),
        Line::from(vec![
            Span::raw(INDENT),
            Span::styled(one_line(&text, room), style_of_text),
        ]),
    ]
}

/// The entry's title, or the start of its writing; nothing for a writing-free entry.
fn excerpt(entry: &Entry) -> Option<String> {
    let title = entry.title.trim();
    if !title.is_empty() {
        return Some(title.to_owned());
    }
    let text = document_text(&entry.document);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// `text` on one row of at most `width` cells, its whitespace collapsed, cut with an ellipsis
/// and every character inert.
fn one_line(text: &str, width: usize) -> String {
    let collapsed = inert(&text.split_whitespace().collect::<Vec<_>>().join(" ")).into_owned();
    if drawn_width(&collapsed) <= width {
        return collapsed;
    }
    let mut out = String::new();
    let mut used = 0;
    for grapheme in collapsed.graphemes(true) {
        let cells = grapheme.width();
        if used + cells + 1 > width {
            break;
        }
        out.push_str(grapheme);
        used += cells;
    }
    out.push('…');
    out
}

fn status(entry: &Entry) -> &'static str {
    if entry.complete { "Completed" } else { "Draft" }
}

fn slot_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Morning => "Morning",
        Slot::Evening => "Evening",
    }
}

/// The desktop's long date, such as "Sunday 22 November 2026".
fn long_date(date: NaiveDate) -> String {
    date.format("%A %-d %B %Y").to_string()
}

/// `long_date` of a stored date, or the stored text when it is not a date.
fn long_date_of(date: &str) -> String {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").map_or_else(|_| inert(date).into_owned(), long_date)
}

/// The desktop's `EntryValues`: each recorded score unless scores are hidden, then the person's
/// own word or the chosen emotion's label.
fn values(entry: &Entry, scores_hidden: bool) -> String {
    let mut parts = Vec::new();
    if !scores_hidden {
        for (label, score) in [
            ("Mood", entry.mood),
            ("Energy", entry.energy),
            ("Pride", entry.pride),
            ("Perceived progress", entry.progress),
        ] {
            if let Some(score) = score {
                let neutral = matches!(label, "Mood" | "Energy") && score == 5;
                parts.push(format!(
                    "{label} {score}/10{}",
                    if neutral { " (neutral)" } else { "" }
                ));
            }
        }
    }
    let own = entry.another_emotion.trim();
    if !own.is_empty() {
        parts.push(inert(own).into_owned());
    } else if let Some(emotion) = emotion_vocabulary().emotion(&entry.emotion) {
        parts.push(emotion.label.clone());
    }
    parts.join(" · ")
}

/// `one` when `count` is 1, otherwise `many`, with the count.
fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

// -- Calendar ---------------------------------------------------------------------------------

fn draw_calendar(
    frame: &mut Frame,
    area: Rect,
    calendar: &Calendar,
    today: NaiveDate,
    scores_hidden: bool,
    theme: &Theme,
) {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    let mut lines = vec![Line::styled(
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .map(|day| format!("{day:<7}"))
            .collect::<String>()
            .trim_end()
            .to_owned(),
        theme.hint(),
    )];
    for week in calendar.weeks() {
        let mut spans = Vec::new();
        for day in week {
            let Some(date) = day else {
                spans.push(Span::raw("       "));
                continue;
            };
            let mut style = Style::default();
            if date == today {
                style = style.add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
            }
            if date == calendar.focus() {
                style = style.patch(theme.selected());
            }
            spans.push(Span::styled(date.format("%e").to_string(), style));
            let morning = if calendar.has_entry(date, Slot::Morning) {
                'M'
            } else {
                ' '
            };
            let evening = if calendar.has_entry(date, Slot::Evening) {
                'E'
            } else {
                ' '
            };
            spans.push(Span::styled(format!(" {morning}{evening}"), bold));
            spans.push(Span::raw("  "));
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(""));
    lines.push(Line::styled(CALENDAR_LEGEND, theme.hint()));
    lines.push(Line::from(""));
    if calendar.read_failed() {
        lines.push(Line::styled(
            "This month could not be read. Try again, or quit and open Through the Days.",
            theme.error(),
        ));
    }
    let focus = calendar.focus();
    let mut heading = long_date(focus);
    if focus == today {
        heading.push_str(" · Today");
    }
    lines.push(Line::styled(heading, bold));
    let entries: Vec<&Entry> = calendar.entries_on(focus).collect();
    if entries.is_empty() && !calendar.read_failed() {
        lines.push(Line::styled(format!("  {NO_ENTRY_ON_DATE}"), theme.hint()));
    }
    for entry in entries {
        lines.extend(preview_lines(entry, scores_hidden, area.width, theme));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

/// An entry under the calendar's date: its slot, status and values, then its title or the
/// start of its writing.
fn preview_lines(
    entry: &Entry,
    scores_hidden: bool,
    width: u16,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    // "  Morning  " takes eleven cells before the status and values; the values wrap under
    // them rather than being cut, so every score and the emotion stay visible.
    let lead = format!("  {:<9}", slot_name(entry.slot));
    let indent = " ".repeat(lead.len());
    let room = usize::from(width).saturating_sub(lead.len());
    let mut first = status(entry).to_owned();
    let values = values(entry, scores_hidden);
    if !values.is_empty() {
        first.push_str(" · ");
        first.push_str(&values);
    }
    let (text, style) = match excerpt(entry) {
        Some(text) => (text, Style::default()),
        None => (CHECK_IN_ONLY.to_owned(), theme.hint()),
    };
    let mut lines = document::text_lines(&first, &indent, Style::default(), width, theme);
    // The first row's indentation gives way to the slot's name.
    if let Some(head) = lines.first_mut() {
        match head.spans.first_mut() {
            Some(span) if span.content == indent => *span = Span::styled(lead, bold),
            _ => head.spans.insert(0, Span::styled(lead, bold)),
        }
    }
    lines.push(Line::from(vec![
        Span::raw(indent),
        Span::styled(one_line(&text, room), style),
    ]));
    lines
}

// -- Search -----------------------------------------------------------------------------------

const SEARCH_LABEL: &str = "Search journal: ";

fn draw_search(frame: &mut Frame, area: Rect, search: &Search, theme: &Theme) {
    // The words, then their state, then the results.
    let [words, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    frame.render_widget(Paragraph::new(Line::from(SEARCH_LABEL)), words);
    let label = u16::try_from(SEARCH_LABEL.width()).unwrap_or(u16::MAX);
    let field = Rect {
        x: words.x + label.min(words.width),
        width: words.width.saturating_sub(label),
        ..words
    };
    frame.render_widget(search.editor(), field);
    if let Some(position) = caret_position(field, search.editor().caret()) {
        frame.set_cursor_position(position);
    }
    let mut top = Vec::new();
    if search.read_failed() {
        top.extend(document::text_lines(
            "The search could not read the journal. Try again, or quit and open Through the Days.",
            "",
            theme.error(),
            rest.width,
            theme,
        ));
    } else if search.words().trim().is_empty() {
        top.extend(document::text_lines(
            SEARCH_HINT,
            "",
            theme.hint(),
            rest.width,
            theme,
        ));
    } else if !search.is_current() {
        top.push(Line::styled(OPENING_ENTRIES, theme.hint()));
    } else if search.results().is_empty() {
        top.push(Line::from(NO_ENTRIES_MATCH));
    }
    top.push(Line::from(""));
    draw_entries(
        frame,
        rest,
        top,
        search.results(),
        search.highlight(),
        theme,
    );
}

// -- Weekly review ----------------------------------------------------------------------------

/// Where the notes editor is drawn among the week's rows.
#[derive(Debug, Clone, Copy)]
struct EditorSlot {
    row: usize,
    height: u16,
}

fn draw_week(frame: &mut Frame, area: Rect, app: &App, week: &Week, theme: &Theme) {
    let (lines, focus, editor) = week_lines(app, week, area.width, theme);
    let height = usize::from(area.height);
    let scroll = scroll_for(focus, height);
    frame.render_widget(
        Paragraph::new(lines).scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0)),
        area,
    );
    let Some(slot) = editor else {
        return;
    };
    let Some(row) = slot
        .row
        .checked_sub(scroll)
        .filter(|row| *row < height)
        .and_then(|row| u16::try_from(row).ok())
    else {
        return;
    };
    let column = u16::try_from(INDENT.len()).unwrap_or(0);
    let rect = Rect {
        x: area.x + column,
        y: area.y + row,
        width: area.width.saturating_sub(column),
        height: slot.height.min(area.height - row),
    };
    frame.render_widget(week.notes(), rect);
    if let Some(position) = caret_position(rect, week.notes().caret()) {
        frame.set_cursor_position(position);
    }
}

type WeekPage = (
    Vec<Line<'static>>,
    Option<(usize, usize)>,
    Option<EditorSlot>,
);

/// The week's rows: its coverage, its days and its notes, with the focused row's range and the
/// notes editor's slot while the notes are edited.
fn week_lines(app: &App, week: &Week, width: u16, theme: &Theme) -> WeekPage {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    let scores_hidden = app.scores_hidden();
    let gentle = !app.visibility().completion_prompts;
    let mut lines = document::text_lines(WEEK_META, "", theme.hint(), width, theme);
    if week.read_failed() {
        lines.push(Line::styled(
            "This week could not be read. Try again, or quit and open Through the Days.",
            theme.error(),
        ));
    } else if let Some(reviewed) = week.reviewed() {
        if gentle {
            lines.extend(document::text_lines(
                GENTLE_COVERAGE,
                "",
                Style::default(),
                width,
                theme,
            ));
        } else if scores_hidden {
            lines.extend(document::text_lines(
                HIDDEN_SCORES_COVERAGE,
                "",
                Style::default(),
                width,
                theme,
            ));
        } else {
            let report = &reviewed.report;
            lines.extend(document::text_lines(
                &format!(
                    "{} of {}; {}. Saved drafts are included. Missing scores are not zero.",
                    plural(report.recorded_days, "recorded day", "recorded days"),
                    report.calendar_days,
                    plural(report.entries, "saved entry", "saved entries")
                ),
                "",
                Style::default(),
                width,
                theme,
            ));
            for metric in app.timeline_metrics() {
                let (label, measure) = match metric.as_str() {
                    "mood" => ("Mood", &report.mood),
                    "energy" => ("Energy", &report.energy),
                    "pride" => ("Pride", &report.pride),
                    "progress" => ("Perceived progress", &report.progress),
                    _ => continue,
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("{label:<20}"), bold),
                    Span::raw(measure_text(measure, report.calendar_days)),
                ]));
            }
            lines.push(Line::from(format!(
                "{} and {}.",
                plural(report.wins, "approved small win", "approved small wins"),
                plural(report.actions, "reported action", "reported actions")
            )));
        }
    }
    lines.push(Line::from(""));
    let mut focus = None;
    for (index, date) in week.days().enumerate() {
        let start = lines.len();
        let focused = !week.editing() && week.row() == WeekRow::Day(index);
        let marker = if focused { "› " } else { "  " };
        // The weekday and the day of the month; the title gives the months. Seven columns
        // keep a day with all four scores at 10 within 80 columns.
        let label = date.format("%a %-d").to_string();
        let padding = " ".repeat(DAY_LABEL_WIDTH.saturating_sub(label.width()));
        let label_style = if focused { theme.selected() } else { bold };
        let entries: Vec<&Entry> = week.entries_on(date).collect();
        if entries.is_empty() {
            lines.push(Line::from(vec![
                Span::raw(marker),
                Span::styled(label.clone(), label_style),
                Span::raw(padding.clone()),
                Span::styled("No entry", theme.hint()),
            ]));
        }
        for (position, entry) in entries.iter().enumerate() {
            let mut spans = if position == 0 {
                vec![
                    Span::raw(marker),
                    Span::styled(label.clone(), label_style),
                    Span::raw(padding.clone()),
                ]
            } else {
                vec![Span::raw(" ".repeat(2 + DAY_LABEL_WIDTH))]
            };
            spans.push(Span::styled(format!("{:<8}", slot_name(entry.slot)), bold));
            spans.push(Span::raw(day_values(entry, app, scores_hidden)));
            lines.push(Line::from(spans));
        }
        if focused {
            focus = Some((start, lines.len()));
        }
    }
    if week
        .reviewed()
        .is_some_and(|reviewed| reviewed.entries.is_empty())
    {
        lines.push(Line::styled(EMPTY_WEEK, theme.hint()));
    }
    lines.push(Line::from(""));
    // The notes: their label, then the editor while they are typed, or their text.
    let notes_focused = week.row() == WeekRow::Notes;
    let start = lines.len();
    let marker = if notes_focused && !week.editing() {
        "› "
    } else {
        "  "
    };
    let mut spans = vec![
        Span::raw(marker),
        Span::styled(
            NOTES_LABEL,
            if notes_focused && !week.editing() {
                theme.selected()
            } else {
                bold
            },
        ),
    ];
    if notes_focused && !week.editing() {
        spans.push(Span::styled("  Enter edits the notes.", theme.hint()));
    } else if week.editing() {
        spans.push(Span::styled(
            "  Esc keeps them and stops editing.",
            theme.hint(),
        ));
    }
    lines.push(Line::from(spans));
    let mut editor = None;
    if week.editing() {
        editor = Some(EditorSlot {
            row: lines.len(),
            height: NOTES_ROWS,
        });
        lines.extend(std::iter::repeat_n(Line::from(""), usize::from(NOTES_ROWS)));
    } else {
        let text = week.notes().text();
        if text.trim().is_empty() {
            lines.push(Line::styled(
                format!("{INDENT}{NOTES_PLACEHOLDER}"),
                theme.hint(),
            ));
        } else {
            lines.extend(document::text_lines(
                &text,
                INDENT,
                Style::default(),
                width,
                theme,
            ));
        }
    }
    if notes_focused {
        focus = Some((start, lines.len()));
    }
    (lines, focus, editor)
}

/// A day's entry in the week: each visible measure, or Recorded while scores are hidden. The
/// row keeps to one line at 80 columns, so progress goes by its short name, as in the day view.
fn day_values(entry: &Entry, app: &App, scores_hidden: bool) -> String {
    if scores_hidden {
        return "Recorded".to_owned();
    }
    let parts: Vec<String> = app
        .timeline_metrics()
        .iter()
        .filter_map(|metric| {
            let (label, score) = match metric.as_str() {
                "mood" => ("Mood", entry.mood),
                "energy" => ("Energy", entry.energy),
                "pride" => ("Pride", entry.pride),
                "progress" => ("Progress", entry.progress),
                _ => return None,
            };
            Some(match score {
                Some(score) => format!("{label} {score}/10"),
                None => format!("{label} —"),
            })
        })
        .collect();
    if parts.is_empty() {
        "Recorded".to_owned()
    } else {
        parts.join(" · ")
    }
}

/// The desktop's measure line: "Mean 6.5/10, n=2 · 2 recorded days of 7", or No observations.
fn measure_text(measure: &Measure, calendar_days: usize) -> String {
    match measure.mean {
        None => "No observations".to_owned(),
        Some(mean) => {
            // One decimal at most, halves rounded away from zero, as the desktop's en-GB
            // number format shows a mean.
            let mut text = format!("{:.1}", (mean * 10.0).round() / 10.0);
            if let Some(whole) = text.strip_suffix(".0") {
                text = whole.to_owned();
            }
            format!(
                "Mean {text}/10, n={} · {} of {calendar_days}",
                measure.observations,
                plural(measure.recorded_days, "recorded day", "recorded days")
            )
        }
    }
}
