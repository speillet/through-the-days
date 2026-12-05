//! The writing document, drawn read-only for the terminal.
//!
//! The document is the editor's JSON (paragraphs, headings, lists, quotations, code, rules and
//! line breaks, with bold, italic, underline, strike and code marks). Each block becomes one or
//! more lines wrapped to the view's width: a list item's or quotation's later rows keep its
//! indentation, and every character passes through [`inert`] first.

use crate::{sanitize::inert, theme::Theme};
use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span},
};
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Drawn for a horizontal rule.
const RULE: &str = "────────────────────────";

/// The document of an entry as lines no wider than `width` columns.
pub fn lines(document: &Value, width: u16, theme: &Theme) -> Vec<Line<'static>> {
    let mut logical = Vec::new();
    let mut prefix = Prefix::default();
    blocks(children(document), &mut prefix, theme, &mut logical, true);
    wrap(logical, usize::from(width), theme)
}

/// Plain text, such as a check-in answer, as lines no wider than `width` columns. Each of its
/// lines, and every row it wraps onto, starts with `indent`; every character passes through
/// [`inert`].
pub fn text_lines(
    text: &str,
    indent: &str,
    style: Style,
    width: u16,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let logical = text
        .split('\n')
        .map(|line| Logical {
            first: indent.to_owned(),
            rest: indent.to_owned(),
            pieces: vec![(inert(line).into_owned(), style)],
        })
        .collect();
    wrap(logical, usize::from(width), theme)
}

/// One line of the document before wrapping: the prefix on its first row, the prefix of the
/// rows it wraps onto, and its styled text.
struct Logical {
    first: String,
    rest: String,
    pieces: Vec<(String, Style)>,
}

/// The indentation and markers in front of the lines of a block. A list item's marker appears
/// on its first line only; later lines, and the rows they wrap onto, align under its text.
#[derive(Default)]
struct Prefix {
    first: String,
    rest: String,
    started: bool,
}

impl Prefix {
    /// The prefix of the next line of this block.
    fn next(&mut self) -> String {
        if self.started {
            self.rest.clone()
        } else {
            self.started = true;
            self.first.clone()
        }
    }

    /// The prefix of a nested block: `marker` on its first line, `continuation` on the others.
    fn nested(&mut self, marker: &str, continuation: &str) -> Prefix {
        Prefix {
            first: format!("{}{marker}", self.next()),
            rest: format!("{}{continuation}", self.rest),
            started: false,
        }
    }

    fn line(&mut self, pieces: Vec<(String, Style)>) -> Logical {
        Logical {
            first: self.next(),
            rest: self.rest.clone(),
            pieces,
        }
    }

    fn blank(&self) -> Logical {
        Logical {
            first: self.rest.clone(),
            rest: self.rest.clone(),
            pieces: Vec::new(),
        }
    }
}

fn children(node: &Value) -> &[Value] {
    node.get("content")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn kind(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or_default()
}

/// Draws sibling blocks, separated by a blank line when `separated`.
fn blocks(
    nodes: &[Value],
    prefix: &mut Prefix,
    theme: &Theme,
    out: &mut Vec<Logical>,
    separated: bool,
) {
    for (index, node) in nodes.iter().enumerate() {
        if index > 0 && separated {
            out.push(prefix.blank());
        }
        block(node, prefix, theme, out);
    }
}

fn block(node: &Value, prefix: &mut Prefix, theme: &Theme, out: &mut Vec<Logical>) {
    match kind(node) {
        "paragraph" => inline(node, prefix, Style::default(), theme, out),
        "heading" => {
            let level = node
                .pointer("/attrs/level")
                .and_then(Value::as_i64)
                .unwrap_or(1);
            let mut style = Style::default().add_modifier(Modifier::BOLD);
            if level <= 2 {
                style = style.add_modifier(Modifier::UNDERLINED);
            }
            inline(node, prefix, style, theme, out);
        }
        "bulletList" => {
            for item in children(node) {
                let mut item_prefix = prefix.nested("• ", "  ");
                blocks(children(item), &mut item_prefix, theme, out, false);
            }
        }
        "orderedList" => {
            let start = node
                .pointer("/attrs/start")
                .and_then(Value::as_i64)
                .unwrap_or(1);
            let items = children(node);
            let count = i64::try_from(items.len()).unwrap_or(i64::MAX);
            let last = start.saturating_add(count.saturating_sub(1));
            let digits = last.to_string().len().max(start.to_string().len());
            for (number, item) in (start..).zip(items) {
                let marker = format!("{:<width$}", format!("{number}."), width = digits + 1);
                let mut item_prefix = prefix.nested(&format!("{marker} "), &" ".repeat(digits + 2));
                blocks(children(item), &mut item_prefix, theme, out, false);
            }
        }
        "blockquote" => {
            let mut quote = prefix.nested("│ ", "│ ");
            blocks(children(node), &mut quote, theme, out, true);
        }
        "codeBlock" => {
            let mut code = prefix.nested("    ", "    ");
            let text: String = children(node)
                .iter()
                .filter_map(|child| child.get("text").and_then(Value::as_str))
                .collect();
            for line in text.split('\n') {
                let line = code.line(vec![(inert(line).into_owned(), theme.code())]);
                out.push(line);
            }
        }
        "horizontalRule" => out.push(prefix.line(vec![(RULE.to_owned(), theme.muted())])),
        "listItem" => blocks(children(node), prefix, theme, out, false),
        // The journal admits only the types above; anything else keeps its text readable.
        _ if !children(node).is_empty() => blocks(children(node), prefix, theme, out, true),
        _ => inline(node, prefix, Style::default(), theme, out),
    }
}

/// The text of a paragraph or heading, split at its line breaks.
fn inline(node: &Value, prefix: &mut Prefix, base: Style, theme: &Theme, out: &mut Vec<Logical>) {
    let mut pieces = Vec::new();
    let mut texts: Vec<&Value> = children(node).iter().collect();
    if texts.is_empty() && node.get("text").is_some() {
        texts.push(node);
    }
    for child in texts {
        match kind(child) {
            "hardBreak" => {
                let line = prefix.line(std::mem::take(&mut pieces));
                out.push(line);
            }
            _ => {
                let style = marked(child, base, theme);
                let text = child
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                // The editor uses line-break nodes, but a newline in text still breaks the line.
                for (index, part) in text.split('\n').enumerate() {
                    if index > 0 {
                        let line = prefix.line(std::mem::take(&mut pieces));
                        out.push(line);
                    }
                    if !part.is_empty() {
                        pieces.push((inert(part).into_owned(), style));
                    }
                }
            }
        }
    }
    let line = prefix.line(pieces);
    out.push(line);
}

/// The style of a text node from its marks.
fn marked(node: &Value, base: Style, theme: &Theme) -> Style {
    let marks = node
        .get("marks")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    marks.iter().fold(base, |style, mark| match kind(mark) {
        "bold" => style.add_modifier(Modifier::BOLD),
        "italic" => style.add_modifier(Modifier::ITALIC),
        "underline" => style.add_modifier(Modifier::UNDERLINED),
        "strike" => style.add_modifier(Modifier::CROSSED_OUT),
        "code" => style.patch(theme.code()),
        _ => style,
    })
}

/// Wraps each line to `width` columns at word boundaries, splitting a word only when it is
/// wider than a whole row. Rows a line wraps onto start with its continuation prefix.
fn wrap(logical: Vec<Logical>, width: usize, theme: &Theme) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    for line in logical {
        let (first, rest) = fitting_prefixes(line.first, line.rest, width);
        let mut row = Row::new(first, theme);
        for (text, style) in line.pieces {
            for token in text.split_word_bounds() {
                let token_width = token.width();
                if row.width + token_width > width && row.has_text {
                    if token.trim().is_empty() {
                        continue;
                    }
                    rows.push(row.finish());
                    row = Row::new(rest.clone(), theme);
                }
                if row.width + token_width <= width || token.trim().is_empty() {
                    row.push(token, style);
                    continue;
                }
                // A word wider than the row is split between characters.
                for grapheme in token.graphemes(true) {
                    if row.width + grapheme.width() > width && row.has_text {
                        rows.push(row.finish());
                        row = Row::new(rest.clone(), theme);
                    }
                    row.push(grapheme, style);
                }
            }
        }
        rows.push(row.finish());
    }
    rows
}

/// Prefixes no wider than half the row, so deep nesting still leaves room for the text.
fn fitting_prefixes(first: String, rest: String, width: usize) -> (String, String) {
    let limit = (width / 2).max(2);
    let shorten = |prefix: String| {
        if prefix.width() <= limit {
            return prefix;
        }
        let kept: String = prefix
            .chars()
            .rev()
            .take(limit)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        kept
    };
    (shorten(first), shorten(rest))
}

/// A row being filled: its spans, how many of them are the prefix, its width so far and whether
/// it holds text beyond its prefix.
struct Row {
    spans: Vec<Span<'static>>,
    prefix_spans: usize,
    width: usize,
    has_text: bool,
}

impl Row {
    fn new(prefix: String, theme: &Theme) -> Self {
        let width = prefix.width();
        let spans = if prefix.is_empty() {
            Vec::new()
        } else {
            vec![Span::styled(prefix, theme.muted())]
        };
        Self {
            prefix_spans: spans.len(),
            spans,
            width,
            has_text: false,
        }
    }

    fn push(&mut self, text: &str, style: Style) {
        self.width += text.width();
        self.has_text |= !text.trim().is_empty();
        let joins = self.spans.len() > self.prefix_spans
            && self.spans.last().is_some_and(|last| last.style == style);
        match self.spans.last_mut() {
            Some(last) if joins => last.content.to_mut().push_str(text),
            _ => self.spans.push(Span::styled(text.to_owned(), style)),
        }
    }

    /// The finished row, without the spaces left at its end by wrapping.
    fn finish(mut self) -> Line<'static> {
        while self.spans.len() > self.prefix_spans {
            let Some(last) = self.spans.last_mut() else {
                break;
            };
            let kept = last.content.trim_end().len();
            if kept == 0 {
                self.spans.pop();
                continue;
            }
            last.content.to_mut().truncate(kept);
            break;
        }
        Line::from(self.spans)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::lines;
    use crate::theme::Theme;
    use ratatui::style::Modifier;
    use serde_json::{Value, json};

    fn text(lines: &[ratatui::text::Line<'_>]) -> Vec<String> {
        lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect()
            })
            .collect()
    }

    fn paragraph(text: &str) -> Value {
        json!({"type": "paragraph", "content": [{"type": "text", "text": text}]})
    }

    fn doc(content: Vec<Value>) -> Value {
        json!({"type": "doc", "content": content})
    }

    const PLAIN: Theme = Theme { color: false };

    #[test]
    fn paragraphs_are_separated_by_a_blank_line_and_breaks_start_a_line() {
        let document = doc(vec![
            paragraph("Coffee on the balcony."),
            json!({"type": "paragraph", "content": [
                {"type": "text", "text": "First line"},
                {"type": "hardBreak"},
                {"type": "text", "text": "second line"}
            ]}),
            json!({"type": "paragraph"}),
        ]);
        assert_eq!(
            text(&lines(&document, 80, &PLAIN)),
            [
                "Coffee on the balcony.",
                "",
                "First line",
                "second line",
                "",
                ""
            ]
        );
    }

    #[test]
    fn lists_quotes_code_and_rules_keep_their_structure() {
        let document = doc(vec![
            json!({"type": "heading", "attrs": {"level": 2}, "content": [{"type": "text", "text": "A slow start"}]}),
            json!({"type": "bulletList", "content": [
                {"type": "listItem", "content": [paragraph("finish the report")]},
                {"type": "listItem", "content": [paragraph("call Léa"), {"type": "orderedList", "attrs": {"start": 0}, "content": [
                    {"type": "listItem", "content": [paragraph("zero")]},
                    {"type": "listItem", "content": [paragraph("one")]}
                ]}]}
            ]}),
            json!({"type": "blockquote", "content": [paragraph("Small steps count.")]}),
            json!({"type": "codeBlock", "content": [{"type": "text", "text": "let a = 1;\nlet b = 2;"}]}),
            json!({"type": "horizontalRule"}),
        ]);
        let shown = lines(&document, 80, &PLAIN);
        assert_eq!(
            text(&shown),
            [
                "A slow start",
                "",
                "• finish the report",
                "• call Léa",
                "  0. zero",
                "  1. one",
                "",
                "│ Small steps count.",
                "",
                "    let a = 1;",
                "    let b = 2;",
                "",
                super::RULE,
            ]
        );
        let heading = &shown[0].spans[0];
        assert!(heading.style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn marks_become_text_styles() {
        let document = doc(vec![json!({"type": "paragraph", "content": [
            {"type": "text", "text": "bold", "marks": [{"type": "bold"}]},
            {"type": "text", "text": " "},
            {"type": "text", "text": "both", "marks": [{"type": "italic"}, {"type": "underline"}]},
            {"type": "text", "text": " "},
            {"type": "text", "text": "gone", "marks": [{"type": "strike"}]}
        ]})]);
        let shown = lines(&document, 80, &PLAIN);
        let style_of = |word: &str| {
            shown[0]
                .spans
                .iter()
                .find(|span| span.content.contains(word))
                .unwrap()
                .style
        };
        assert!(style_of("bold").add_modifier.contains(Modifier::BOLD));
        let both = style_of("both").add_modifier;
        assert!(both.contains(Modifier::ITALIC) && both.contains(Modifier::UNDERLINED));
        assert!(
            style_of("gone")
                .add_modifier
                .contains(Modifier::CROSSED_OUT)
        );
    }

    #[test]
    fn wrapped_rows_keep_the_indentation_of_their_list_item_and_quote() {
        let document = doc(vec![
            json!({"type": "bulletList", "content": [{"type": "listItem", "content": [
                paragraph("one two three four five six seven")
            ]}]}),
            json!({"type": "blockquote", "content": [paragraph("eight nine ten eleven twelve")]}),
        ]);
        let shown = text(&lines(&document, 16, &PLAIN));
        assert_eq!(
            shown,
            [
                "• one two three",
                "  four five six",
                "  seven",
                "",
                "│ eight nine ten",
                "│ eleven twelve",
            ]
        );
        assert!(
            shown
                .iter()
                .all(|row| unicode_width::UnicodeWidthStr::width(row.as_str()) <= 16)
        );
    }

    #[test]
    fn text_without_spaces_and_long_words_wrap_within_the_width() {
        let document = doc(vec![
            paragraph("平和な一日でした。とても静かな朝。"),
            paragraph("Supercalifragilisticexpialidocious"),
        ]);
        let shown = text(&lines(&document, 10, &PLAIN));
        assert!(
            shown
                .iter()
                .all(|row| unicode_width::UnicodeWidthStr::width(row.as_str()) <= 10)
        );
        assert_eq!(
            shown.concat(),
            "平和な一日でした。とても静かな朝。Supercalifragilisticexpialidocious"
        );
    }

    /// terminal-journal — Terminal privacy / Control characters in saved text.
    #[test]
    fn control_characters_in_saved_text_are_drawn_inert() {
        let document = doc(vec![paragraph("before\u{1b}]0;title\u{7}after")]);
        let shown = text(&lines(&document, 80, &PLAIN));
        assert_eq!(shown, ["before␛]0;title␇after"]);
    }
}
