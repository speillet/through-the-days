//! Drawing the terminal view: the date, the Morning and Evening slots, the entry, a status line
//! and the keys. Below 80×24 only a request for a larger window is drawn, never journal text.

use crate::{app::App, document, sanitize::inert, theme::Theme};
use journal_core::{Entry, Slot, document_text, emotion_vocabulary};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use serde_json::json;

/// The smallest window the view is drawn in.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

const KEYS: &str = "←/→ day · t today · Tab Morning/Evening · ↑/↓ scroll · ? keys · q quit";

/// Draws the view and returns how far its content can scroll.
pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) -> u16 {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        return 0;
    }
    let [header, tabs, body, status, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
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
    let lines = body_lines(app, content.width, theme);
    let rows = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let max_scroll = rows.saturating_sub(content.height);
    frame.render_widget(
        Paragraph::new(lines).scroll((app.scroll().min(max_scroll), 0)),
        content,
    );
    frame.render_widget(Paragraph::new(status_line(app, theme)), status);
    frame.render_widget(Paragraph::new(Line::styled(KEYS, theme.hint())), footer);
    if app.help() {
        draw_help(frame, area, theme);
    }
    max_scroll
}

fn draw_too_small(frame: &mut Frame, area: Rect) {
    let message = Paragraph::new(vec![
        Line::from("Enlarge this window to at least 80 × 24 to read your journal."),
        Line::from("q quits."),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true });
    frame.render_widget(message, area);
}

fn header_line(app: &App, theme: &Theme) -> Line<'static> {
    let mut label = app.date().format("%A %-d %B %Y").to_string();
    if app.date() == app.today() {
        label.push_str(" · Today");
    }
    Line::from(vec![
        Span::styled(label, theme.heading()),
        Span::styled("  ·  diary, read only", theme.hint()),
    ])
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
            Line::styled(
                "This version of diary reads your journal; write in Through the Days.",
                theme.hint(),
            ),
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
    let summary = check_in_summary(entry, app.scores_hidden());
    if !summary.is_empty() {
        lines.push(Line::from(""));
        let paragraph = json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [{"type": "text", "text": summary}]}
        ]});
        lines.extend(document::lines(&paragraph, width, theme));
    }
    lines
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

fn status_line(app: &App, theme: &Theme) -> Line<'static> {
    if app.preferences_unreadable() {
        return Line::styled(
            "Display preferences could not be read; the defaults are shown.",
            theme.error(),
        );
    }
    match app.entry() {
        Some(entry) if !app.gentle() => Line::styled(
            if entry.complete { "Complete" } else { "Draft" },
            theme.hint(),
        ),
        _ => Line::from(""),
    }
}

fn draw_help(frame: &mut Frame, area: Rect, theme: &Theme) {
    let lines = vec![
        Line::from("←  →  or  h  l    previous or next day"),
        Line::from("t                 today"),
        Line::from("Tab, m, e         Morning or Evening"),
        Line::from("↑  ↓  or  k  j    scroll"),
        Line::from("Page Up, Page Down, Home, End"),
        Line::from("?  or  Esc        close this list"),
        Line::from("q  or  Control-C  quit"),
        Line::from(""),
        Line::styled(
            "diary reads the journal while Through the Days is closed.",
            theme.hint(),
        ),
    ];
    let width = 62.min(area.width);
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
    use super::draw;
    use crate::{
        app::{App, Entries},
        theme::Theme,
    };
    use chrono::{DateTime, Utc};
    use journal_core::{Entry, Error, Preferences, Slot};
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color};
    use serde_json::json;

    struct Fixture(Vec<Entry>);

    impl Entries for Fixture {
        fn entries_on(&self, date: &str) -> Result<Vec<Entry>, Error> {
            Ok(self
                .0
                .iter()
                .filter(|entry| entry.date == date)
                .cloned()
                .collect())
        }
    }

    fn now() -> DateTime<Utc> {
        "2026-12-03T09:00:00Z".parse().unwrap()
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
        entry
    }

    fn render(app: &App, theme: Theme, width: u16, height: u16) -> (Vec<String>, Buffer) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                draw(frame, app, &theme);
            })
            .unwrap();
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
        (rows, buffer)
    }

    fn app_with(entries: Vec<Entry>, preferences: &Preferences) -> App {
        let mut app = App::new(preferences, false, now());
        app.load(&Fixture(entries));
        app
    }

    const COLOR: Theme = Theme { color: true };

    #[test]
    fn the_writing_appears_under_the_date_and_slots_at_the_smallest_size() {
        let app = app_with(
            vec![morning("Coffee on the balcony.")],
            &Preferences::default(),
        );
        let (rows, _) = render(&app, COLOR, 80, 24);
        assert_eq!(
            rows[0],
            "Thursday 3 December 2026 · Today  ·  diary, read only"
        );
        assert!(rows[1].starts_with(" Morning •    Evening"));
        let writing = rows
            .iter()
            .position(|row| row.contains("Coffee on the balcony."))
            .unwrap();
        assert!(writing > 1);
        assert!(rows[writing + 2].contains("• call Léa"));
        assert!(
            rows.iter()
                .any(|row| row.contains("Mood 6/10 · Energy 4/10"))
        );
        assert_eq!(rows[22].trim(), "Draft");
        assert!(rows[23].starts_with("←/→ day"));
    }

    #[test]
    fn a_larger_window_shows_the_same_entry() {
        let app = app_with(
            vec![morning("Coffee on the balcony.")],
            &Preferences::default(),
        );
        let (rows, _) = render(&app, COLOR, 120, 40);
        assert!(
            rows.iter()
                .any(|row| row.contains("Coffee on the balcony."))
        );
        assert!(rows[39].starts_with("←/→ day"));
    }

    #[test]
    fn gentle_view_hides_scores_and_the_completion_state() {
        let gentle = Preferences {
            gentle: true,
            ..Preferences::default()
        };
        let app = app_with(vec![morning("Coffee on the balcony.")], &gentle);
        let (rows, _) = render(&app, COLOR, 80, 24);
        assert!(
            rows.iter()
                .any(|row| row.contains("Coffee on the balcony."))
        );
        assert!(
            !rows
                .iter()
                .any(|row| row.contains("Mood") || row.contains("Draft"))
        );
    }

    #[test]
    fn an_empty_slot_is_described_neutrally() {
        let app = app_with(Vec::new(), &Preferences::default());
        let (rows, _) = render(&app, COLOR, 80, 24);
        assert!(
            rows.iter()
                .any(|row| row.contains("No morning entry on this date."))
        );
        assert!(rows[1].starts_with(" Morning    Evening"));
    }

    /// terminal-journal — Terminal display and input / Small window.
    #[test]
    fn a_small_window_shows_no_journal_text() {
        let app = app_with(
            vec![morning("Coffee on the balcony.")],
            &Preferences::default(),
        );
        for (width, height) in [(79, 24), (80, 23)] {
            let (rows, _) = render(&app, COLOR, width, height);
            let shown = rows.concat();
            assert!(shown.contains("Enlarge this window to at least 80 × 24"));
            assert!(!shown.contains("Coffee"));
            assert!(!shown.contains("Mood"));
        }
    }

    /// terminal-journal — Terminal display and input / No colour.
    #[test]
    fn no_colour_draws_every_cell_in_the_terminal_default_colours() {
        let app = app_with(
            vec![morning("Coffee on the balcony.")],
            &Preferences::default(),
        );
        let (_, buffer) = render(&app, Theme { color: false }, 80, 24);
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
    }

    #[test]
    fn control_characters_and_the_keys_list_are_drawn_safely() {
        let app = app_with(
            vec![morning("before\u{1b}[2Jafter")],
            &Preferences::default(),
        );
        let (rows, _) = render(&app, COLOR, 80, 24);
        assert!(rows.iter().any(|row| row.contains("before␛[2Jafter")));
        let mut app = app;
        app.handle(
            ratatui::crossterm::event::KeyEvent::new(
                ratatui::crossterm::event::KeyCode::Char('?'),
                ratatui::crossterm::event::KeyModifiers::NONE,
            ),
            &Fixture(Vec::new()),
        );
        let (rows, _) = render(&app, COLOR, 80, 24);
        assert!(rows.iter().any(|row| row.contains("Keys")));
        assert!(
            rows.iter()
                .any(|row| row.contains("q  or  Control-C  quit"))
        );
    }
}
