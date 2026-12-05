//! Drawing the check-in: its steps, then the stage shown and its questions, scrolled so that the
//! focused question is on screen, with the terminal's cursor in the field being typed.
//!
//! The focused question is marked with › and its label underlined, a chosen value is shown in
//! words and in reverse video, and a pressed activity with a check mark, so colour is never the
//! only signal. Every saved text passes through `inert`.

use crate::{
    checkin::{CheckIn, Field, Score, is_blank},
    document::text_lines,
    rules::{ACTION_CATEGORIES, StageId, quadrant_for},
    sanitize::inert,
    theme::Theme,
    view::caret_position,
};
use journal_core::emotion_vocabulary;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use unicode_width::UnicodeWidthStr;

/// Rows of a focused written answer.
const ANSWER_ROWS: u16 = 3;

/// Emotion results shown at once.
const RESULT_ROWS: usize = 5;

/// Where a question's contents start, under its label.
const INDENT: &str = "    ";

/// The label of the emotion search field.
const SEARCH_LABEL: &str = "Search: ";

pub const CHECK_IN_HINT: &str = "Every question is optional. Answers are saved as you go.";

/// Draws the check-in in `area`.
pub fn draw(frame: &mut Frame, area: Rect, check_in: &CheckIn, theme: &Theme) {
    let header = header_lines(check_in, area.width, theme);
    let rows = u16::try_from(header.len())
        .unwrap_or(u16::MAX)
        .min(area.height);
    let [top, body] = Layout::vertical([Constraint::Length(rows), Constraint::Min(0)]).areas(area);
    frame.render_widget(Paragraph::new(header), top);
    let page = page(check_in, body.width, theme);
    let height = usize::from(body.height);
    let scroll = page.scroll(height);
    let editor = page.editor;
    frame.render_widget(
        Paragraph::new(page.lines).scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0)),
        body,
    );
    // The field being typed, and the terminal's cursor at its caret.
    let (Some(field), Some(slot)) = (check_in.editor(), editor) else {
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
    let rect = Rect {
        x: body.x + slot.column,
        y: body.y + row,
        width: body.width.saturating_sub(slot.column),
        height: slot.height.min(body.height - row),
    };
    frame.render_widget(field, rect);
    if let Some(position) = caret_position(rect, field.caret()) {
        frame.set_cursor_position(position);
    }
}

/// The title and hint, then the steps with the current one in reverse video.
fn header_lines(check_in: &CheckIn, width: u16, theme: &Theme) -> Vec<Line<'static>> {
    if check_in.is_quick() {
        return vec![
            Line::styled("How am I feeling?", theme.heading()),
            Line::styled(
                "Optional. A sentence or two on the page is plenty.",
                theme.hint(),
            ),
            Line::from(""),
        ];
    }
    let mut lines = vec![Line::from(vec![
        Span::styled("Check-in", theme.heading()),
        Span::raw("  "),
        Span::styled(CHECK_IN_HINT, theme.hint()),
    ])];
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    for (index, stage) in check_in.stages().iter().enumerate() {
        let label = format!(" {} ", stage.title);
        let separator = usize::from(!spans.is_empty());
        if !spans.is_empty() && used + separator + label.width() > usize::from(width) {
            lines.push(Line::from(std::mem::take(&mut spans)));
            used = 0;
        } else if !spans.is_empty() {
            spans.push(Span::raw("·"));
            used += 1;
        }
        used += label.width();
        let style = if index == check_in.stage_index() {
            theme.selected()
        } else {
            Style::default()
        };
        spans.push(Span::styled(label, style));
    }
    lines.push(Line::from(spans));
    lines.push(Line::from(""));
    lines
}

/// Where the field being typed is drawn among the page's rows.
#[derive(Debug, Clone, Copy)]
struct EditorSlot {
    row: usize,
    column: u16,
    height: u16,
}

/// The stage's rows.
struct Page {
    lines: Vec<Line<'static>>,
    /// The first row of the focused question and the row after its last.
    focus: Option<(usize, usize)>,
    editor: Option<EditorSlot>,
}

impl Page {
    /// The first row shown: as near the top as possible with the whole focused question on
    /// screen, or its start when it is taller than the screen.
    fn scroll(&self, height: usize) -> usize {
        self.focus
            .map_or(0, |(start, end)| end.saturating_sub(height).min(start))
    }
}

struct Builder<'a> {
    check_in: &'a CheckIn,
    theme: &'a Theme,
    width: u16,
    lines: Vec<Line<'static>>,
    focus: Option<(usize, usize)>,
    editor: Option<EditorSlot>,
}

fn page(check_in: &CheckIn, width: u16, theme: &Theme) -> Page {
    let mut page = Builder {
        check_in,
        theme,
        width,
        lines: Vec::new(),
        focus: None,
        editor: None,
    };
    match check_in.stage() {
        None => {
            page.line(Line::styled(
                "Check-in finished",
                Style::default().add_modifier(Modifier::BOLD),
            ));
            page.blank();
            page.text(
                "You can revisit any step with Page Up or Control-P, or press Enter to start writing.",
                theme.hint(),
            );
        }
        Some(stage) => {
            if !check_in.is_quick() {
                page.line(Line::styled(
                    stage.title,
                    Style::default().add_modifier(Modifier::BOLD),
                ));
                page.blank();
            }
            let fields = check_in.fields();
            for (index, field) in fields.iter().enumerate() {
                let previous = index.checked_sub(1).and_then(|before| fields.get(before));
                page.before(stage.id, *field, previous.copied());
                let start = page.lines.len();
                let focused = check_in.focus() == Some(*field);
                page.field(stage.id, *field, focused);
                if focused {
                    page.focus = Some((start, page.lines.len()));
                }
                // The three controls of a small win stay together.
                if !matches!(field, Field::Win(_) | Field::WinInsights(_)) {
                    page.blank();
                }
            }
        }
    }
    Page {
        lines: page.lines,
        focus: page.focus,
        editor: page.editor,
    }
}

impl Builder<'_> {
    fn line(&mut self, line: Line<'static>) {
        self.lines.push(line);
    }

    fn blank(&mut self) {
        self.lines.push(Line::from(""));
    }

    /// Text under a question, wrapped and indented.
    fn text(&mut self, text: &str, style: Style) {
        let lines = text_lines(text, INDENT, style, self.width, self.theme);
        self.lines.extend(lines);
    }

    fn hint(&mut self, text: &str) {
        self.text(text, self.theme.hint());
    }

    /// A question's label, marked when it has the keyboard.
    fn label(&mut self, text: &str, focused: bool) {
        self.line(Line::from(vec![
            Span::raw(if focused { "› " } else { "  " }),
            Span::styled(
                text.to_owned(),
                if focused {
                    Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                } else {
                    Style::default().add_modifier(Modifier::BOLD)
                },
            ),
        ]));
    }

    /// A control such as a button or a toggle: one line, marked when it has the keyboard.
    fn control(&mut self, spans: Vec<Span<'static>>, focused: bool) {
        let mut line = vec![Span::raw(if focused { "› " } else { "  " })];
        if focused {
            line.extend(
                spans.into_iter().map(|span| {
                    span.patch_style(Style::default().add_modifier(Modifier::UNDERLINED))
                }),
            );
        } else {
            line.extend(spans);
        }
        self.line(Line::from(line));
    }

    /// Room for the field being typed, `prefix` after the indentation.
    fn editor_rows(&mut self, prefix: &str, height: u16) {
        let column = u16::try_from(INDENT.width() + prefix.width()).unwrap_or(u16::MAX);
        self.editor = Some(EditorSlot {
            row: self.lines.len(),
            column,
            height,
        });
        self.line(Line::from(format!("{INDENT}{prefix}")));
        for _ in 1..height {
            self.blank();
        }
    }

    /// A text answer: its field when focused, otherwise its text, or a dash when unanswered.
    fn answer(&mut self, field: Field, text: &str, focused: bool, height: u16) {
        if self.check_in.is_locked(field) {
            self.text(text, Style::default());
            if focused {
                self.text(
                    "This answer has characters diary cannot show. Change it in Through the Days.",
                    self.theme.hint(),
                );
            }
        } else if focused && self.check_in.editor().is_some() {
            self.editor_rows("", height);
        } else if is_blank(text) {
            self.text("—", self.theme.hint());
        } else {
            self.text(text, Style::default());
        }
    }

    /// What comes before a field without being one: the explanation of a list of controls.
    fn before(&mut self, stage: StageId, field: Field, previous: Option<Field>) {
        let wins_start = matches!(field, Field::Win(0))
            || (field == Field::NewWin && !matches!(previous, Some(Field::WinRemove(_))));
        if stage == StageId::Wins && wins_start {
            self.label("What did I manage to do, even if it felt small?", false);
            self.hint(
                "Optional. Only what you add here counts as a small win. Turn off “Include in insights” to keep one out of future summaries.",
            );
            self.blank();
        }
    }

    fn field(&mut self, stage: StageId, field: Field, focused: bool) {
        let values = self.check_in.values();
        match field {
            Field::Score(score) => self.score(score, focused),
            Field::EmotionSearch => self.emotion_search(focused),
            Field::EmotionChosen => {
                let label = emotion_vocabulary()
                    .emotion(&values.emotion)
                    .map(|emotion| emotion.label.clone())
                    .unwrap_or_default();
                self.control(
                    vec![
                        Span::raw("Chosen: "),
                        Span::styled(label, Style::default().add_modifier(Modifier::BOLD)),
                    ],
                    focused,
                );
                if focused {
                    self.hint("Enter or Delete clears it; scores and your own word stay.");
                }
            }
            Field::AnotherEmotion => {
                self.label("Another emotion", focused);
                self.hint("In your own words, in any language.");
                let text = values.another_emotion.clone();
                self.answer(field, &text, focused, 1);
            }
            Field::Answer(question) => {
                self.label(question.label(self.check_in.slot()), focused);
                if let Some(hint) = question.hint() {
                    self.hint(hint);
                }
                let text = question.answer(values).to_owned();
                self.answer(field, &text, focused, ANSWER_ROWS);
            }
            Field::Activities => self.activities(stage, focused),
            Field::OwnActivity(index) => {
                let text = self
                    .check_in
                    .own_activities()
                    .get(index)
                    .map(|action| inert(&action.text).into_owned())
                    .unwrap_or_default();
                self.control(vec![Span::raw(format!("  • {text}"))], focused);
                if focused {
                    self.hint("Enter or Delete removes it.");
                }
            }
            Field::NewActivity => {
                self.label("Something else", focused);
                self.add_field(focused);
            }
            Field::Win(index) => self.win(field, index, focused),
            Field::WinInsights(index) => {
                let included = self
                    .check_in
                    .listed_wins()
                    .get(index)
                    .is_some_and(|win| win.include_in_insights);
                let mark = if included { "[x]" } else { "[ ]" };
                self.control(
                    vec![Span::raw(format!("  {mark} Include in insights"))],
                    focused,
                );
                if focused {
                    self.hint("Space or Enter turns it on or off.");
                }
            }
            Field::WinRemove(index) => {
                self.control(
                    vec![Span::raw(format!("  Remove small win {}", index + 1))],
                    focused,
                );
                if focused {
                    self.hint("Enter or Delete removes it.");
                }
            }
            Field::NewWin => {
                self.label("Add a small win", focused);
                self.add_field(focused);
            }
            Field::NothingToAdd => {
                if self.check_in.nothing_to_add() {
                    self.control(
                        vec![Span::raw("✓ Nothing to add today. That's fine.")],
                        focused,
                    );
                } else {
                    self.control(vec![Span::raw("Nothing to add today")], focused);
                    if focused {
                        self.hint("Press Enter if there is nothing to add. That's fine.");
                    }
                }
            }
            Field::PromotePride => self.promote_pride(focused),
        }
    }

    fn score(&mut self, score: Score, focused: bool) {
        let scale = score.scale();
        let values = self.check_in.values();
        let value = score.value(values);
        self.label(scale.legend, focused);
        let mut spans = vec![Span::raw(INDENT)];
        for option in scale.min..=scale.max {
            spans.push(if Some(option) == value {
                Span::styled(format!("[{option}]"), self.theme.selected())
            } else {
                Span::raw(format!(" {option} "))
            });
        }
        spans.push(Span::raw("   "));
        spans.push(match value {
            Some(value) => Span::raw(format!("Selected: {}", scale.summary(value))),
            None => Span::styled("Not recorded", self.theme.hint()),
        });
        self.line(Line::from(spans));
        if focused {
            self.hint(&format!(
                "{} Type a number or use ← and →; Delete clears.",
                scale.hint
            ));
        }
        if score == Score::Energy {
            let (mood, energy) = (values.mood, values.energy);
            if mood.is_some() && energy.is_some() {
                let note = match quadrant_for(mood, energy) {
                    None => "A score of 5 is neutral, so no feeling area is suggested.".to_owned(),
                    Some(family) => format!(
                        "These scores sit with “{}” feelings. Any word you choose stays as you chose it.",
                        family_label(family).to_lowercase()
                    ),
                };
                self.text(&note, Style::default());
            }
        }
    }

    fn emotion_search(&mut self, focused: bool) {
        self.label("Which word fits?", focused);
        self.hint(
            "Optional. Choose the word that feels closest, even if it doesn't match your scores.",
        );
        let query = self.check_in.query();
        if focused && self.check_in.editor().is_some() {
            self.editor_rows(SEARCH_LABEL, 1);
        } else {
            self.line(Line::from(vec![
                Span::raw(format!("{INDENT}{SEARCH_LABEL}")),
                Span::raw(inert(query).into_owned()),
            ]));
        }
        if !focused {
            return;
        }
        let results = self.check_in.results();
        if query.trim().is_empty() {
            self.hint("Type part of a word, or browse every word with ↑ and ↓.");
        } else if results.is_empty() {
            self.hint("No emotions match. Try another word or clear your search.");
            return;
        } else {
            let count = results.len();
            let noun = if count == 1 {
                "emotion matches"
            } else {
                "emotions match"
            };
            self.hint(&format!(
                "{count} {noun}. ↑ and ↓ pick a word; Enter chooses it."
            ));
        }
        let highlight = self.check_in.highlight().min(results.len() - 1);
        let first = highlight
            .saturating_sub(RESULT_ROWS / 2)
            .min(results.len().saturating_sub(RESULT_ROWS));
        let chosen = &self.check_in.values().emotion;
        for (index, emotion) in results.iter().enumerate().skip(first).take(RESULT_ROWS) {
            let marker = if index == highlight { "▸ " } else { "  " };
            let check = if emotion.id == *chosen { "✓ " } else { "  " };
            let style = if index == highlight {
                self.theme.selected()
            } else {
                Style::default()
            };
            self.line(Line::from(vec![
                Span::raw(format!("{INDENT}{marker}{check}")),
                Span::styled(format!("{:<14}", emotion.label), style),
                Span::styled(family_label(&emotion.family), self.theme.hint()),
            ]));
        }
        if let Some(emotion) = results.get(highlight) {
            let description = format!("{}: {}", emotion.label, emotion.description);
            self.text(&description, Style::default());
        }
    }

    fn activities(&mut self, stage: StageId, focused: bool) {
        let (legend, hint) = if stage == StageId::Intention {
            (
                "Anything already done today?",
                "Optional. Only what you record here counts as done.",
            )
        } else {
            (
                "What have I done since my last check-in?",
                "Optional. Rest counts as an activity if you record it.",
            )
        };
        self.label(legend, focused);
        self.hint(hint);
        let actions = &self.check_in.values().actions;
        let mut spans = vec![Span::raw(INDENT)];
        let mut used = INDENT.width();
        for (index, category) in ACTION_CATEGORIES.iter().enumerate() {
            let pressed = actions.iter().any(|action| action.category == category.id);
            let label = format!(" {} {} ", if pressed { "✓" } else { "+" }, category.label);
            if used + label.width() > usize::from(self.width) {
                self.line(Line::from(std::mem::replace(
                    &mut spans,
                    vec![Span::raw(INDENT)],
                )));
                used = INDENT.width();
            }
            used += label.width() + 1;
            let style = if focused && index == self.check_in.chip() {
                self.theme.selected()
            } else if pressed {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            spans.push(Span::styled(label, style));
            spans.push(Span::raw(" "));
        }
        self.line(Line::from(spans));
        if focused {
            self.hint("← and → move; Space or Enter adds or removes the activity.");
        }
    }

    /// An add field: the item typed is kept from its first character.
    fn add_field(&mut self, focused: bool) {
        if focused && self.check_in.editor().is_some() {
            self.editor_rows("", 1);
            self.hint("Enter adds it; leaving the field keeps it too.");
        } else {
            self.text("—", self.theme.hint());
        }
    }

    fn win(&mut self, field: Field, index: usize, focused: bool) {
        let wins = self.check_in.listed_wins();
        let Some(win) = wins.get(index) else {
            return;
        };
        let mut label = vec![Span::styled(
            format!("Small win {}", index + 1),
            Style::default().add_modifier(Modifier::BOLD),
        )];
        if win.origin == "pride" {
            label.push(Span::styled("  From what I'm proud of", self.theme.hint()));
        }
        let text = win.text.clone();
        self.control(label, focused);
        self.answer(field, &text, focused, ANSWER_ROWS);
        if focused && self.check_in.blank_win() {
            self.text(
                "A small win needs some words. Remove it if you prefer.",
                self.theme.error(),
            );
        }
    }

    fn promote_pride(&mut self, focused: bool) {
        if self.check_in.pride_promoted() {
            self.control(vec![Span::raw("✓ Added as a small win")], focused);
            self.text(
                "Added to your small wins. It counts once.",
                Style::default(),
            );
            return;
        }
        let available = !is_blank(&self.check_in.values().reflection.proud_of);
        let style = if available {
            Style::default()
        } else {
            self.theme.hint()
        };
        self.control(vec![Span::styled("+ Add as a small win", style)], focused);
        if focused {
            self.hint(if available {
                "Enter adds your answer as a small win."
            } else {
                "Write what you are proud of first; then Enter adds it as a small win."
            });
        }
    }
}

/// The catalogue's label of an emotion family.
fn family_label(id: &str) -> String {
    emotion_vocabulary()
        .families
        .iter()
        .find(|family| family.id == id)
        .map(|family| family.label.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::Page;

    #[test]
    fn a_tall_question_scrolls_to_its_start_and_a_short_one_into_view() {
        let page = |focus| Page {
            lines: Vec::new(),
            focus,
            editor: None,
        };
        assert_eq!(page(None).scroll(10), 0);
        assert_eq!(page(Some((2, 5))).scroll(10), 0);
        assert_eq!(page(Some((12, 15))).scroll(10), 5);
        assert_eq!(page(Some((12, 30))).scroll(10), 12);
    }
}
