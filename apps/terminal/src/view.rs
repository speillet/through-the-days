//! Drawing the terminal view: the date, the Morning and Evening slots, the entry, its editor or
//! its check-in, notices, a status line and the keys. Below 80×24 only a request for a larger
//! window is drawn, never journal text.

use crate::{
    app::App, checkin::Question, checkin_view, document, rules, sanitize::inert, theme::Theme,
    writing::Writing,
};
use journal_core::{Entry, Slot, document_text, emotion_vocabulary};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use serde_json::{Value, json};

/// The smallest window the view is drawn in.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

/// The depth key is in the keys list (?), for room.
const READING_KEYS: &str =
    "←/→ day · Tab slot · Enter write · i check-in · c complete · ? keys · q quit";
/// Gentle view offers no completion.
const GENTLE_KEYS: &str =
    "←/→ day · Tab slot · Enter write · i check-in · d depth · ? keys · q quit";
const WRITING_KEYS: &str =
    "Esc done · Control-S save · Control-Z undo · Control-Y redo · Control-Q quit";
const CHECK_IN_KEYS: &str =
    "Tab next · Shift-Tab back · Page Down/Up step · Esc done · Control-Q quit";

/// Shown under writing that the terminal cannot reproduce exactly.
pub const READ_ONLY_NOTE: &str = "This writing has formatting diary cannot reproduce exactly, so it is read-only here. Edit it in Through the Days.";

/// Shown while the stored display preferences cannot be read (D-016).
pub const PREFERENCES_NOTE: &str = "Display preferences could not be read; the defaults are shown.";

/// Shown under the request for a larger window when nothing needs saying.
pub const SMALL_WINDOW_NOTE: &str = "Your writing is kept. Control-Q quits.";

/// Rows a notice may take above the status line.
const NOTICE_ROWS: usize = 4;

/// Draws the view and returns how far its content can scroll.
pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) -> u16 {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area, app);
        return 0;
    }
    let notice = notice_lines(app, area.width.saturating_sub(4), theme);
    let notice_rows = u16::try_from(notice.len()).unwrap_or(u16::MAX);
    let [header, tabs, body, notice_area, status, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(notice_rows),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(header_line(app, theme)), header);
    frame.render_widget(Paragraph::new(slot_line(app, theme)), tabs);
    let content = body.inner(Margin {
        horizontal: 2,
        vertical: 1,
    });
    let max_scroll = if let Some(writing) = app.writing() {
        draw_writing(frame, app.entry(), writing, content);
        0
    } else if let Some(check_in) = app.check_in() {
        checkin_view::draw(frame, content, check_in, theme);
        0
    } else {
        let lines = body_lines(app, content.width, theme);
        let rows = u16::try_from(lines.len()).unwrap_or(u16::MAX);
        let max_scroll = rows.saturating_sub(content.height);
        frame.render_widget(
            Paragraph::new(lines).scroll((app.scroll().min(max_scroll), 0)),
            content,
        );
        max_scroll
    };
    frame.render_widget(
        Paragraph::new(notice),
        notice_area.inner(Margin {
            horizontal: 2,
            vertical: 0,
        }),
    );
    frame.render_widget(Paragraph::new(status_line(app, theme)), status);
    let keys = if app.writing().is_some() {
        WRITING_KEYS
    } else if app.check_in().is_some() {
        CHECK_IN_KEYS
    } else if app.visibility().completion_prompts {
        READING_KEYS
    } else {
        GENTLE_KEYS
    };
    frame.render_widget(Paragraph::new(Line::styled(keys, theme.hint())), footer);
    if app.help() {
        draw_help(frame, area, app, theme);
    }
    max_scroll
}

/// The request for a larger window, with the notice or save failure of the moment: a second
/// Control-Q must never discard writing without its warning on screen.
fn draw_too_small(frame: &mut Frame, area: Rect, app: &App) {
    let note = app
        .notice()
        .map(|notice| notice.message())
        .or_else(|| app.save_failure_message())
        .unwrap_or(SMALL_WINDOW_NOTE);
    let message = Paragraph::new(vec![
        Line::from("Enlarge this window to at least 80 × 24 to read your journal."),
        Line::from(note.to_owned()),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true });
    frame.render_widget(message, area);
}

/// The editor, under the entry's title when it has one, with the terminal's cursor at the caret.
fn draw_writing(frame: &mut Frame, entry: Option<&Entry>, writing: &Writing, content: Rect) {
    let mut area = content;
    if let Some(title) = entry
        .map(|entry| entry.title.trim())
        .filter(|title| !title.is_empty())
        && area.height > 2
    {
        frame.render_widget(
            Paragraph::new(Line::styled(
                inert(title).into_owned(),
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Rect { height: 1, ..area },
        );
        area.y += 2;
        area.height -= 2;
    }
    frame.render_widget(writing, area);
    if let Some(position) = caret_position(area, writing.caret()) {
        frame.set_cursor_position(position);
    }
}

/// Where the terminal's cursor goes for a field drawn in `area` with its caret at `caret`, a
/// row and a column within it. After the last cell of a row, the caret waits at the start of
/// the next one, where the next character goes, as a terminal waits to wrap.
pub fn caret_position(area: Rect, (row, column): (usize, usize)) -> Option<Position> {
    let (Ok(row), Ok(column)) = (u16::try_from(row), u16::try_from(column)) else {
        return None;
    };
    let (row, column) = if column >= area.width && row.saturating_add(1) < area.height {
        (row + 1, 0)
    } else {
        (row, column.min(area.width.saturating_sub(1)))
    };
    (row < area.height).then(|| Position::new(area.x + column, area.y + row))
}

fn header_line(app: &App, theme: &Theme) -> Line<'static> {
    let mut label = app.date().format("%A %-d %B %Y").to_string();
    if app.date() == app.today() {
        label.push_str(" · Today");
    }
    let mut spans = vec![Span::styled(label, theme.heading())];
    if app.writing().is_some() {
        spans.push(Span::styled("  ·  Writing", theme.hint()));
    } else if app.check_in().is_some() {
        spans.push(Span::styled("  ·  Check-in", theme.hint()));
    }
    Line::from(spans)
}

fn slot_line(app: &App, theme: &Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for slot in [Slot::Morning, Slot::Evening] {
        let saved = if app.entry_in(slot).is_some() {
            " •"
        } else {
            ""
        };
        let label = format!(" {}{saved} ", slot_name(slot));
        let style = if slot == app.slot() {
            theme.selected()
        } else {
            Style::default()
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw("  "));
    }
    Line::from(spans)
}

fn slot_name(slot: Slot) -> &'static str {
    match slot {
        Slot::Morning => "Morning",
        Slot::Evening => "Evening",
    }
}

/// The entry of the slot shown, or a neutral note when there is none.
fn body_lines(app: &App, width: u16, theme: &Theme) -> Vec<Line<'static>> {
    if app.read_failed() {
        return vec![Line::styled(
            "The entries of this date could not be read. Try another date, or quit and open Through the Days.",
            theme.error(),
        )];
    }
    let Some(entry) = app.entry() else {
        return vec![
            Line::from(format!(
                "No {} entry on this date.",
                slot_name(app.slot()).to_lowercase()
            )),
            Line::from(""),
            Line::styled("Press Enter to write.", theme.hint()),
        ];
    };
    let mut lines = Vec::new();
    if !entry.title.trim().is_empty() {
        lines.push(Line::styled(
            inert(&entry.title).into_owned(),
            Style::default().add_modifier(Modifier::BOLD),
        ));
        lines.push(Line::from(""));
    }
    if document_text(&entry.document).trim().is_empty() {
        lines.push(Line::styled("No writing in this entry.", theme.hint()));
    } else {
        lines.extend(document::lines(&entry.document, width, theme));
    }
    let answers = check_in_lines(entry, app.scores_hidden(), width, theme);
    if !answers.is_empty() {
        lines.push(Line::from(""));
        lines.extend(answers);
    }
    lines
}

/// The check-in's answers in the desktop's order of stages, each under its question: scores
/// unless they are hidden, the chosen emotion and the person's own word, then the written
/// answers, activities and small wins. Unanswered questions are left out.
fn check_in_lines(
    entry: &Entry,
    scores_hidden: bool,
    width: u16,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let summary = check_in_summary(entry, scores_hidden);
    if !summary.is_empty() {
        lines.extend(document::lines(&text_document(&summary), width, theme));
    }
    let slot = entry.slot;
    let reflection = &entry.reflection;
    let mut answer = |label: &str, text: &str| {
        if text.trim().is_empty() {
            return;
        }
        lines.push(Line::styled(
            label.to_owned(),
            Style::default().add_modifier(Modifier::BOLD),
        ));
        lines.extend(document::text_lines(
            text,
            "  ",
            Style::default(),
            width,
            theme,
        ));
    };
    answer(Question::Intention.label(slot), &reflection.intention);
    if slot == Slot::Morning {
        answer(Question::NextStep.label(slot), &reflection.next_step);
    }
    let activities: Vec<&str> = entry
        .actions
        .iter()
        .map(|action| action.text.as_str())
        .collect();
    answer("Activities", &activities.join(", "));
    let wins: Vec<String> = entry
        .wins
        .iter()
        .map(|win| format!("• {}", win.text))
        .collect();
    answer("Small wins", &wins.join("\n"));
    answer(Question::ProudOf.label(slot), &reflection.proud_of);
    if !scores_hidden {
        let scores: Vec<String> = [("Pride", entry.pride), ("Progress", entry.progress)]
            .into_iter()
            .filter_map(|(name, score)| score.map(|score| format!("{name} {score}/10")))
            .collect();
        answer("Scores", &scores.join(" · "));
    }
    answer(Question::Helped.label(slot), &reflection.helped);
    answer(Question::Learned.label(slot), &reflection.learned);
    answer(Question::Difficulty.label(slot), &reflection.difficulty);
    if slot == Slot::Evening {
        answer(Question::NextStep.label(slot), &reflection.next_step);
    }
    lines
}

/// One paragraph of plain text, wrapped like writing.
fn text_document(text: &str) -> Value {
    json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": text}]}
    ]})
}

/// Mood and energy unless scores are hidden, then the chosen emotion and the person's own word.
fn check_in_summary(entry: &Entry, scores_hidden: bool) -> String {
    let mut parts = Vec::new();
    if !scores_hidden {
        if let Some(mood) = entry.mood {
            parts.push(format!("Mood {mood}/10"));
        }
        if let Some(energy) = entry.energy {
            parts.push(format!("Energy {energy}/10"));
        }
    }
    if let Some(emotion) = emotion_vocabulary().emotion(&entry.emotion) {
        parts.push(format!("Feeling {}", emotion.label.to_lowercase()));
    }
    if !entry.another_emotion.trim().is_empty() {
        parts.push(entry.another_emotion.trim().to_owned());
    }
    parts.join(" · ")
}

/// The notice of the last key, a save failure in the editor, or the read-only note.
fn notice_lines(app: &App, width: u16, theme: &Theme) -> Vec<Line<'static>> {
    let (message, style) = if let Some(notice) = app.notice() {
        let style = if notice.is_failure() {
            theme.error()
        } else {
            Style::default()
        };
        (notice.message(), style)
    } else if let Some(message) = app.save_failure_message() {
        (message, theme.error())
    } else if app.writing().is_none() && app.check_in().is_none() && app.read_only() {
        (READ_ONLY_NOTE, theme.hint())
    } else if app.preferences_unreadable() {
        (PREFERENCES_NOTE, theme.error())
    } else {
        return Vec::new();
    };
    let mut lines = document::lines(&text_document(message), width, theme);
    lines.truncate(NOTICE_ROWS);
    lines
        .into_iter()
        .map(|line| line.patch_style(style))
        .collect()
}

/// The depth, its duration unless hidden, the entry's status and the save state. Gentle view
/// hides the duration and the completion key, while the status stays, as on the desktop.
fn status_line(app: &App, theme: &Theme) -> Line<'static> {
    if app.read_failed() {
        return Line::from("");
    }
    let depth = app.depth();
    let mut spans = vec![Span::raw(rules::depth_label(depth))];
    if app.visibility().durations {
        spans.push(Span::styled(
            format!(" · {}", rules::depth_duration(depth)),
            theme.hint(),
        ));
    }
    spans.push(Span::raw(format!(
        "  ·  {}",
        rules::status_label(app.entry())
    )));
    let save_state = app.save_state();
    if !save_state.is_empty() {
        let failed = app.save_failure().is_some();
        spans.push(Span::raw("  ·  "));
        spans.push(Span::styled(
            save_state,
            if failed { theme.error() } else { theme.hint() },
        ));
    }
    Line::from(spans)
}

fn draw_help(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    let mut lines = vec![
        Line::from("←  →  or  h  l    previous or next day"),
        Line::from("t                 today"),
        Line::from("Tab, m, e         Morning or Evening"),
        Line::from("↑  ↓  or  k  j    scroll; also Page Up, Page Down, Home, End"),
        Line::from("Enter             write in this slot"),
        Line::from("i                 answer the check-in"),
        Line::from("d                 next writing depth"),
    ];
    if app.visibility().completion_prompts {
        lines.push(Line::from(
            "c                 mark complete, or back to draft",
        ));
    }
    // Without blank lines between the sections, the whole list fits 80 × 24.
    lines.extend([
        Line::from("?  or  Esc        close this list"),
        Line::from("Control-L         draw the screen again"),
        Line::from("q  or  Control-C  quit"),
        Line::styled("While writing", bold),
        Line::from("Esc, Control-S    save and stop writing, or save now"),
        Line::from("Control-Z, Control-Y   undo, redo"),
        Line::from("Option or Control with ← → or Backspace   by word"),
        Line::styled("In the check-in", bold),
        Line::from("Tab, Shift-Tab    next or previous question"),
        Line::from("Page Down, Page Up  next or previous step, as Control-N, Control-P"),
        Line::from("Esc               save and close the check-in"),
        Line::from("Control-R         after a conflict, load the saved version"),
        Line::from("Control-Q         save and quit, while writing or answering"),
        Line::styled(
            "diary uses the journal while Through the Days is closed.",
            theme.hint(),
        ),
    ]);
    let width = 70.min(area.width);
    let height = u16::try_from(lines.len() + 2)
        .unwrap_or(u16::MAX)
        .min(area.height);
    let popup = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Keys ")),
        popup,
    );
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{PREFERENCES_NOTE, draw};
    use crate::{
        app::{App, Entries, Store},
        theme::Theme,
    };
    use chrono::{DateTime, Utc};
    use journal_core::{Entry, Error, Preferences, Slot};
    use ratatui::{
        Terminal,
        backend::TestBackend,
        buffer::Buffer,
        crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
        layout::Position,
        style::{Color, Modifier},
    };
    use serde_json::json;
    use std::cell::{Cell, RefCell};
    use unicode_width::UnicodeWidthStr;

    /// Saved entries, and whether saving fails.
    struct Fixture(RefCell<Vec<Entry>>, Cell<bool>);

    impl Fixture {
        fn new(entries: Vec<Entry>) -> Self {
            Self(RefCell::new(entries), Cell::new(false))
        }
    }

    impl Entries for Fixture {
        fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
            Ok(self
                .0
                .borrow()
                .iter()
                .filter(|entry| entry.date == date)
                .cloned()
                .collect())
        }
    }

    impl Store for Fixture {
        fn save(&self, mut entry: Entry) -> Result<Entry, Error> {
            if self.1.get() {
                return Err(Error::Storage);
            }
            entry.revision += 1;
            let mut entries = self.0.borrow_mut();
            entries.retain(|saved| saved.id != entry.id);
            entries.push(entry.clone());
            Ok(entry)
        }
    }

    fn now() -> DateTime<Utc> {
        "2026-12-03T09:00:00Z".parse().unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn morning(text: &str) -> Entry {
        let mut entry = Entry::draft("2026-12-03", Slot::Morning);
        entry.document = json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [{"type": "text", "text": text}]},
            {"type": "bulletList", "content": [{"type": "listItem", "content": [
                {"type": "paragraph", "content": [{"type": "text", "text": "call Léa"}]}
            ]}]}
        ]});
        entry.mood = Some(6);
        entry.energy = Some(4);
        entry.revision = 1;
        entry
    }

    struct Drawn {
        rows: Vec<String>,
        buffer: Buffer,
        cursor: Option<Position>,
    }

    fn render(app: &App, theme: Theme, width: u16, height: u16) -> Drawn {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        // The second frame draws the editor with the viewport its first frame measured.
        for _ in 0..2 {
            terminal
                .draw(|frame| {
                    draw(frame, app, &theme);
                })
                .unwrap();
        }
        let cursor = (app.writing().is_some() || app.check_in().is_some())
            .then(|| terminal.get_cursor_position().ok())
            .flatten();
        let buffer = terminal.backend().buffer().clone();
        let rows = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol().to_owned())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect();
        Drawn {
            rows,
            buffer,
            cursor,
        }
    }

    fn app_with(fixture: &Fixture, preferences: &Preferences) -> App {
        let mut app = App::new(preferences, false, now());
        app.load(fixture);
        app
    }

    fn press(app: &mut App, codes: &[KeyCode], fixture: &Fixture) {
        for code in codes {
            app.handle(key(*code), now(), fixture);
        }
    }

    fn shows(rows: &[String], text: &str) -> bool {
        rows.iter().any(|row| row.contains(text))
    }

    const COLOR: Theme = Theme { color: true };

    #[test]
    fn the_writing_appears_under_the_date_and_slots_at_the_smallest_size() {
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let app = app_with(&fixture, &Preferences::default());
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(rows[0], "Thursday 3 December 2026 · Today");
        assert!(rows[1].starts_with(" Morning •    Evening"));
        let writing = rows
            .iter()
            .position(|row| row.contains("Coffee on the balcony."))
            .unwrap();
        assert!(writing > 1);
        assert!(rows[writing + 2].contains("• call Léa"));
        assert!(shows(&rows, "Mood 6/10 · Energy 4/10"));
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Draft  ·  Saved"
        );
        assert_eq!(
            rows[23],
            "←/→ day · Tab slot · Enter write · i check-in · c complete · ? keys · q quit"
        );
    }

    #[test]
    fn a_larger_window_shows_the_same_entry() {
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let app = app_with(&fixture, &Preferences::default());
        let rows = render(&app, COLOR, 120, 40).rows;
        assert!(shows(&rows, "Coffee on the balcony."));
        assert!(rows[39].starts_with("←/→ day"));
    }

    /// terminal-journal — Complete check-in in the terminal / Gentle view. As on the desktop,
    /// the entry's status stays; the completion key goes.
    #[test]
    fn gentle_view_hides_scores_durations_and_completion_also_while_writing() {
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let mut app = app_with(&fixture, &gentle);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "Coffee on the balcony."));
        assert_eq!(rows[22], "Daily Journal  ·  Draft  ·  Saved");
        assert!(!shows(&rows, "Mood") && !shows(&rows, "About") && !shows(&rows, "complete"));
        press(&mut app, &[KeyCode::Enter], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "Coffee on the balcony."));
        assert!(!shows(&rows, "About") && !shows(&rows, "complete"));
        assert_eq!(rows[22], "Daily Journal  ·  Draft  ·  Saved");
    }

    #[test]
    fn durations_follow_their_own_preference() {
        let fixture = Fixture::new(Vec::new());
        let preferences = Preferences {
            show_durations: false,
            ..Preferences::default()
        };
        let mut app = app_with(&fixture, &preferences);
        press(&mut app, &[KeyCode::Char('d')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(rows[22], "Deep Reflection  ·  Not started");
    }

    #[test]
    fn an_empty_slot_is_described_neutrally() {
        let fixture = Fixture::new(Vec::new());
        let app = app_with(&fixture, &Preferences::default());
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "No morning entry on this date."));
        assert!(shows(&rows, "Press Enter to write."));
        assert!(rows[1].starts_with(" Morning    Evening"));
    }

    /// terminal-journal — Writing first in the terminal: the editor, its caret and save state.
    #[test]
    fn the_editor_shows_the_text_as_light_markdown_with_the_caret_at_its_end() {
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Enter], &fixture);
        let drawn = render(&app, COLOR, 80, 24);
        assert_eq!(
            drawn.rows[0],
            "Thursday 3 December 2026 · Today  ·  Writing"
        );
        assert_eq!(drawn.rows[3], "  Coffee on the balcony.");
        assert_eq!(drawn.rows[5], "  - call Léa");
        assert_eq!(drawn.cursor, Some(Position::new(12, 5)));
        assert!(drawn.rows[23].starts_with("Esc done · Control-S save"));
        press(&mut app, &[KeyCode::Char('!')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Draft  ·  Saving…"
        );
        press(&mut app, &[KeyCode::Esc], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Draft  ·  Saved"
        );
        assert!(shows(&rows, "• call Léa!"));
    }

    /// terminal-journal — Accents and emoji: the caret stays after wide characters.
    #[test]
    fn the_caret_follows_wide_characters() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Enter], &fixture);
        app.paste("平和 👩\u{200d}💻 é", now());
        let drawn = render(&app, COLOR, 80, 24);
        // The cell after a wide glyph is drawn blank in the test buffer.
        assert_eq!(drawn.rows[3], "  平 和  👩\u{200d}💻  é");
        // Two wide ideographs, a space, a wide emoji, a space and é: 2 + 4 + 1 + 2 + 1 + 1.
        assert_eq!(drawn.cursor, Some(Position::new(2 + 9, 3)));
    }

    /// terminal-journal — Accents and emoji: rows holding emoji written with a variation
    /// selector keep every character on screen. The text area counts ❤️ (U+2764 U+FE0F) as one
    /// cell, while terminals draw it in two.
    #[test]
    fn rows_with_variation_selector_emoji_keep_every_character_on_screen() {
        let fixture = Fixture::new(Vec::new());
        // The text area fits the first row in the editor's 76 columns; drawn, it needs 79.
        let sparse = format!("{}{}", "❤️ ".repeat(3), "x".repeat(70));
        // Sixty hearts fit one row by the text area's measure, and need 120 columns drawn.
        let dense = "❤️".repeat(60);
        for text in [sparse.as_str(), dense.as_str()] {
            let mut app = app_with(&fixture, &Preferences::default());
            press(&mut app, &[KeyCode::Enter], &fixture);
            app.paste(text, now());
            let drawn = render(&app, COLOR, 80, 24);
            let shown = drawn.rows.concat();
            for character in ['x', '❤'] {
                assert_eq!(
                    shown.matches(character).count(),
                    text.matches(character).count(),
                    "{:#?}",
                    drawn.rows
                );
            }
            // The caret is right after the last character drawn.
            let cursor = drawn.cursor.unwrap();
            let last = (0..80)
                .rev()
                .find(|x| !drawn.buffer[(*x, cursor.y)].symbol().trim().is_empty())
                .unwrap();
            let width = u16::try_from(drawn.buffer[(last, cursor.y)].symbol().width()).unwrap();
            assert_eq!(cursor.x, last + width, "{:#?}", drawn.rows);
        }
    }

    /// After a row that fills the editor, the caret waits at the start of the next row, where
    /// the next character goes, rather than on the row's last character.
    #[test]
    fn the_caret_after_a_full_row_waits_at_the_start_of_the_next() {
        let fixture = Fixture::new(Vec::new());
        for text in [
            "x".repeat(76),
            format!("{} {}", "a".repeat(37), "b".repeat(38)),
        ] {
            let mut app = app_with(&fixture, &Preferences::default());
            press(&mut app, &[KeyCode::Enter], &fixture);
            app.paste(&text, now());
            let drawn = render(&app, COLOR, 80, 24);
            assert_eq!(drawn.rows[3].trim().chars().count(), 76);
            assert_eq!(drawn.cursor, Some(Position::new(2, 4)));
        }
    }

    /// The caret stays right after a joined emoji on a wrapped row, where ratatui draws it.
    #[test]
    fn the_caret_follows_a_joined_emoji_on_a_wrapped_row() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Enter], &fixture);
        app.paste(&format!("{}👩\u{200d}💻👍🏽x", "word ".repeat(20)), now());
        let drawn = render(&app, COLOR, 80, 24);
        let cursor = drawn.cursor.unwrap();
        assert_eq!(cursor.y, 4);
        let x = (0..80)
            .find(|x| drawn.buffer[(*x, cursor.y)].symbol() == "x")
            .unwrap();
        assert_eq!(cursor.x, x + 1);
        assert!(drawn.rows[4].contains("👩\u{200d}💻"));
    }

    /// terminal-journal — Complete check-in in the terminal / Completing an entry.
    #[test]
    fn a_missing_answer_explains_completion_above_the_status() {
        let mut entry = morning("Coffee.");
        entry.energy = None;
        let fixture = Fixture::new(vec![entry]);
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Char('c')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(
            rows[20],
            "  To mark this entry complete, add an energy score. It stays a draft until"
        );
        assert_eq!(rows[21], "  then, with everything kept.");
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Draft  ·  Saved"
        );
    }

    /// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce.
    #[test]
    fn read_only_writing_says_where_to_edit_it() {
        let mut entry = morning("");
        entry.document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
            {"type": "text", "text": "two"}, {"type": "text", "text": " nodes", "marks": [{"type": "bold"}]}
        ]}]});
        let fixture = Fixture::new(vec![entry]);
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Enter], &fixture);
        assert!(app.writing().is_none());
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "two nodes"));
        let note = rows[20..22].join(" ");
        assert!(note.contains("This writing has formatting diary cannot reproduce exactly"));
        assert!(note.contains("Edit it in Through the Days."));
    }

    /// terminal-journal — Terminal display and input / Small window.
    #[test]
    fn a_small_window_shows_no_journal_text_and_keeps_the_writing() {
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let mut app = app_with(&fixture, &Preferences::default());
        for (width, height) in [(79, 24), (80, 23)] {
            let shown = render(&app, COLOR, width, height).rows.concat();
            assert!(shown.contains("Enlarge this window to at least 80 × 24"));
            assert!(!shown.contains("Coffee"));
            assert!(!shown.contains("Mood"));
        }
        press(&mut app, &[KeyCode::Enter, KeyCode::Char('!')], &fixture);
        let shown = render(&app, COLOR, 79, 24).rows.concat();
        assert!(!shown.contains("Coffee"));
        assert!(shown.contains("Your writing is kept."));
        assert_eq!(
            app.writing().unwrap().text(),
            "Coffee on the balcony.\n\n- call Léa!"
        );
    }

    /// terminal-journal — Terminal display and input / Small window: a save failure, and the
    /// request to press Control-Q again, are shown in a small window too, so writing is never
    /// left behind without the warning on screen.
    #[test]
    fn a_small_window_shows_why_writing_is_not_saved() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Enter, KeyCode::Char('a')], &fixture);
        fixture.1.set(true);
        app.handle(
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
            now(),
            &fixture,
        );
        let shown = render(&app, COLOR, 79, 24).rows.join(" ");
        assert!(
            shown.contains("Press Control-Q again to quit without them"),
            "{shown}"
        );
        assert!(!shown.contains("Your writing is kept."));
        press(&mut app, &[KeyCode::Char('b')], &fixture);
        let shown = render(&app, COLOR, 79, 24).rows.join(" ");
        assert!(
            shown.contains("Your writing could not be saved."),
            "{shown}"
        );
    }

    /// Unreadable display preferences are reported in the notice area, while the depth, the
    /// status and the save state stay on the status line.
    #[test]
    fn unreadable_preferences_leave_the_status_line_in_place() {
        let fixture = Fixture::new(Vec::new());
        let mut app = App::new(&Preferences::default(), true, now());
        app.load(&fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(rows[21], format!("  {PREFERENCES_NOTE}"));
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Not started"
        );
        press(&mut app, &[KeyCode::Enter, KeyCode::Char('a')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(
            rows[22],
            "Daily Journal · About 5–10 minutes  ·  Not started  ·  Saving…"
        );
        press(&mut app, &[KeyCode::Esc, KeyCode::Char('d')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(rows[21], format!("  {PREFERENCES_NOTE}"));
        assert_eq!(
            rows[22],
            "Deep Reflection · About 15–20 minutes  ·  Draft  ·  Saved"
        );
    }

    /// terminal-journal — Terminal display and input / No colour.
    #[test]
    fn no_colour_draws_every_cell_in_the_terminal_default_colours() {
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let mut app = app_with(&fixture, &Preferences::default());
        let check = |app: &App| {
            let buffer = render(app, Theme { color: false }, 80, 24).buffer;
            for y in 0..24 {
                for x in 0..80 {
                    let cell = &buffer[(x, y)];
                    assert_eq!(
                        (cell.fg, cell.bg),
                        (Color::Reset, Color::Reset),
                        "cell {x},{y}"
                    );
                }
            }
        };
        check(&app);
        press(&mut app, &[KeyCode::Char('c')], &fixture);
        check(&app);
        press(&mut app, &[KeyCode::Tab, KeyCode::Enter], &fixture);
        check(&app);
        // The check-in marks its choices without colour too.
        press(
            &mut app,
            &[KeyCode::Esc, KeyCode::Char('i'), KeyCode::Char('7')],
            &fixture,
        );
        check(&app);
        let drawn = render(&app, Theme { color: false }, 80, 24);
        let (row, column) = position(&drawn.rows, "[7]");
        let cell = &drawn.buffer[(column, row)];
        assert!(cell.modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn control_characters_and_the_keys_list_are_drawn_safely() {
        let fixture = Fixture::new(vec![morning("before\u{1b}[2Jafter")]);
        let mut app = app_with(&fixture, &Preferences::default());
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "before␛[2Jafter"));
        // Writing with a control character stays read-only rather than hiding it in the editor.
        assert!(app.read_only());
        press(&mut app, &[KeyCode::Char('?')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "Keys"));
        assert!(shows(&rows, "q  or  Control-C  quit"));
        assert!(shows(
            &rows,
            "Control-R         after a conflict, load the saved version"
        ));
        assert!(shows(&rows, "Control-L         draw the screen again"));
        // The whole list fits the smallest window, inside its border.
        assert!(shows(
            &rows,
            "diary uses the journal while Through the Days is closed."
        ));
    }

    /// Where `text` starts on screen, as a row and a column of cells.
    fn position(rows: &[String], text: &str) -> (u16, u16) {
        rows.iter()
            .enumerate()
            .find_map(|(row, shown)| {
                shown.find(text).map(|byte| {
                    let column = shown[..byte].width();
                    (u16::try_from(row).unwrap(), u16::try_from(column).unwrap())
                })
            })
            .unwrap_or_else(|| panic!("{text:?} is not on screen:\n{}", rows.join("\n")))
    }

    /// terminal-journal — Complete check-in in the terminal: the steps, the focused question
    /// and its keys fit the smallest window, and a chosen score is shown in words.
    #[test]
    fn the_check_in_shows_its_steps_and_the_focused_question_at_the_smallest_size() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Char('i')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert_eq!(rows[0], "Thursday 3 December 2026 · Today  ·  Check-in");
        assert!(shows(&rows, "Check-in  Every question is optional."));
        assert!(shows(&rows, " How am I feeling? · Today's intention ·"));
        assert!(shows(&rows, "› Mood"));
        assert!(shows(&rows, "Not recorded"));
        assert!(shows(
            &rows,
            "0 is very unpleasant, 5 is neutral and 10 is very pleasant."
        ));
        assert_eq!(
            rows[23],
            "Tab next · Shift-Tab back · Page Down/Up step · Esc done · Control-Q quit"
        );
        press(&mut app, &[KeyCode::Char('7'), KeyCode::Tab], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "[7]"));
        assert!(shows(&rows, "Selected: 7, pleasant"));
        assert!(shows(&rows, "› How is my energy?"));
        assert!(shows(&rows, "Not started  ·  Saving…") || shows(&rows, "Draft  ·  Saving…"));
    }

    /// terminal-journal — Complete check-in in the terminal / Emotion search: matching words
    /// appear with their family, and the cursor stays in the search field.
    #[test]
    fn the_emotion_search_lists_matching_words_with_their_family() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(
            &mut app,
            &[
                KeyCode::Char('i'),
                KeyCode::Tab,
                KeyCode::Tab,
                KeyCode::Char('t'),
                KeyCode::Char('e'),
                KeyCode::Char('n'),
                KeyCode::Down,
            ],
            &fixture,
        );
        let drawn = render(&app, COLOR, 80, 24);
        let rows = &drawn.rows;
        assert!(shows(rows, "› Which word fits?"));
        assert!(shows(rows, "3 emotions match."));
        assert!(shows(rows, "Tense         Unpleasant, higher energy"));
        assert!(shows(rows, "▸   Content       Pleasant, lower energy"));
        assert!(shows(rows, "Content: "));
        let (row, column) = position(rows, "Search: ten");
        assert_eq!(drawn.cursor, Some(Position::new(column + 11, row)));
        // Searching saved nothing.
        assert!(fixture.0.borrow().is_empty());
        press(&mut app, &[KeyCode::Enter, KeyCode::Tab], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "› Chosen: Content"));
        assert!(shows(
            &rows,
            "Enter or Delete clears it; scores and your own word stay."
        ));
    }

    /// A stage taller than the window scrolls to the focused question.
    #[test]
    fn a_tall_stage_scrolls_to_the_focused_question() {
        let fixture = Fixture::new(Vec::new());
        let mut app = app_with(&fixture, &Preferences::default());
        press(
            &mut app,
            &[
                KeyCode::Char('i'),
                KeyCode::Char('7'),
                KeyCode::Tab,
                KeyCode::Char('3'),
            ],
            &fixture,
        );
        press(&mut app, &[KeyCode::Tab, KeyCode::Tab], &fixture);
        let drawn = render(&app, COLOR, 80, 24);
        assert!(shows(&drawn.rows, "› Another emotion"));
        assert!(!shows(&drawn.rows, "› Mood"));
        assert!(drawn.cursor.is_some());
        // The steps stay above the scrolled questions.
        assert!(shows(&drawn.rows, " How am I feeling? "));
    }

    /// terminal-journal — Complete check-in in the terminal / Gentle view.
    #[test]
    fn gentle_view_asks_no_score_in_the_check_in() {
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let fixture = Fixture::new(vec![morning("Coffee on the balcony.")]);
        let mut app = app_with(&fixture, &gentle);
        press(&mut app, &[KeyCode::Char('i')], &fixture);
        let rows = render(&app, COLOR, 80, 24).rows;
        assert!(shows(&rows, "› Which word fits?"));
        assert!(!shows(&rows, "Mood") && !shows(&rows, "Moving forward"));
        assert_eq!(rows[22], "Daily Journal  ·  Draft  ·  Saved");
    }

    /// terminal-journal — Terminal front end for the same journal / Same entry in both
    /// programs: reading shows every check-in answer under its question.
    #[test]
    fn reading_shows_every_answer_under_its_question() {
        let mut entry = morning("Coffee on the balcony.");
        entry.slot = Slot::Evening;
        entry.emotion = "calm".to_owned();
        entry.another_emotion = "apaisée".to_owned();
        entry.reflection.helped = "A walk\nand tea".to_owned();
        entry.reflection.next_step = "Call Léa".to_owned();
        entry.actions = vec![journal_core::Action {
            id: "a".to_owned(),
            text: "Walking".to_owned(),
            category: "walking".to_owned(),
        }];
        entry.wins = vec![journal_core::Win {
            id: "w".to_owned(),
            text: "Finished the draft".to_owned(),
            origin: "manual".to_owned(),
            include_in_insights: true,
        }];
        entry.pride = Some(8);
        let fixture = Fixture::new(vec![entry]);
        let mut app = app_with(&fixture, &Preferences::default());
        press(&mut app, &[KeyCode::Char('e')], &fixture);
        let rows = render(&app, COLOR, 120, 40).rows;
        assert!(shows(
            &rows,
            "Mood 6/10 · Energy 4/10 · Feeling calm · apaisée"
        ));
        let helped = position(&rows, "What helped?").0;
        assert!(rows[usize::from(helped) + 1].contains("  A walk"));
        assert!(rows[usize::from(helped) + 2].contains("  and tea"));
        assert!(shows(&rows, "  Walking"));
        assert!(shows(&rows, "  • Finished the draft"));
        assert!(shows(&rows, "  Pride 8/10"));
        // The Evening's next step comes last.
        assert!(position(&rows, "What's one small step I could take next?").0 > helped);
        let hidden = Preferences {
            show_scores: false,
            ..Preferences::default()
        };
        let mut app = app_with(&fixture, &hidden);
        press(&mut app, &[KeyCode::Char('e')], &fixture);
        let rows = render(&app, COLOR, 120, 40).rows;
        assert!(!shows(&rows, "Pride") && !shows(&rows, "Mood"));
        assert!(shows(&rows, "Feeling calm · apaisée"));
    }
}
