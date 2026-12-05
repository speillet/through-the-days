//! Light Markdown for writing in the terminal (D-036, ADR 0008).
//!
//! The entry's document stays the authority. [`editable_text`] writes it as light Markdown only
//! when [`parse`] reads that text back as the same document; otherwise the writing stays
//! read-only in the terminal. [`parse`] turns what the person typed into a document that
//! journal-core and the desktop editor both accept.
//!
//! The dialect, within each container (the document, a quotation or a list item):
//! - Blocks are separated by one blank line; each further blank line is an empty paragraph.
//! - In a paragraph, a new line is a line break; `<br>` is a line break within a line.
//! - `# ` to `###### ` start a heading, `---` alone is a rule, `> ` quotes and a line of three
//!   or more backticks fences code.
//! - `- ` starts a bulleted item and `1. ` a numbered one. An item's later lines are indented
//!   under its text, and the items of one list follow each other without a blank line.
//! - `**bold**`, `*italic*`, `~~strike~~`, `<u>underline</u>` and `` `code` ``. A bold, italic
//!   or strike mark starts before text and ends after text, never next to a space, and marks
//!   end at each line break. A backslash before punctuation or a space keeps that character as
//!   typed.
//!
//! Anything else, links and other HTML included, is kept as text.

use serde_json::{Map, Value, json};

/// The deepest document the journal accepts. The document counts as one level, a paragraph,
/// heading or code block as two, and each list, item or quotation around it as one more.
pub const MAX_DEPTH: usize = 32;

/// Why typed text cannot become the entry's writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownError {
    /// Lists or quotations nested more deeply than the journal accepts.
    TooDeep,
}

impl MarkdownError {
    /// The English explanation shown next to the unsaved text.
    pub fn message(self) -> &'static str {
        match self {
            Self::TooDeep => {
                "These lists or quotations are nested more deeply than your journal allows. Remove a level, then save again."
            }
        }
    }
}

/// The writing as light Markdown, when reading it back gives exactly this document.
pub fn editable_text(document: &Value) -> Option<String> {
    if kind(document) != "doc" {
        return None;
    }
    let text = render(document);
    let parsed = parse(&text).ok()?;
    (normal(&parsed) == normal(document)).then_some(text)
}

/// The document as light Markdown. Use [`editable_text`] to know whether it reads back the same.
pub fn render(document: &Value) -> String {
    render_blocks(children(&normal(document)), false).join("\n")
}

/// The document that `text` describes.
pub fn parse(text: &str) -> Result<Value, MarkdownError> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let content = blocks(&lines, 1)?;
    let document = json!({"type": "doc", "content": content});
    if levels(&document) > MAX_DEPTH {
        return Err(MarkdownError::TooDeep);
    }
    Ok(document)
}

// ---------------------------------------------------------------------------------------------
// Shared shape helpers

fn children(node: &Value) -> &[Value] {
    node.get("content")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn kind(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or_default()
}

fn text_of(node: &Value) -> &str {
    node.get("text").and_then(Value::as_str).unwrap_or_default()
}

/// Marks in the order the dialect opens them.
const MARK_ORDER: [&str; 5] = ["underline", "strike", "bold", "italic", "code"];

fn mark_types(node: &Value) -> Vec<&str> {
    node.get("marks")
        .and_then(Value::as_array)
        .map(|marks| marks.iter().map(kind).collect())
        .unwrap_or_default()
}

/// Levels a node takes, counting itself, as the desktop editor counts them: a text block always
/// counts its text, even while empty.
fn levels(node: &Value) -> usize {
    match kind(node) {
        "paragraph" | "heading" | "codeBlock" => 2,
        "text" | "hardBreak" | "horizontalRule" => 1,
        _ => 1 + children(node).iter().map(levels).max().unwrap_or(0),
    }
}

/// The document with what does not change its meaning removed: attributes left at their
/// defaults, marks on line breaks, the order of marks and the split of text between nodes.
fn normal(node: &Value) -> Value {
    let Some(object) = node.as_object() else {
        return node.clone();
    };
    let node_kind = kind(node);
    let mut out = Map::new();
    for (key, value) in object {
        match key.as_str() {
            "marks" => {
                if node_kind != "text" {
                    continue;
                }
                let mut marks: Vec<Value> = value
                    .as_array()
                    .map(|marks| marks.iter().map(normal_mark).collect())
                    .unwrap_or_else(|| vec![value.clone()]);
                marks.sort_by_key(|mark| mark.to_string());
                marks.dedup();
                if !marks.is_empty() {
                    out.insert(key.clone(), Value::Array(marks));
                }
            }
            "attrs" => {
                let attrs = meaningful_attrs(node_kind, value);
                if !attrs.is_empty() {
                    out.insert(key.clone(), Value::Object(attrs));
                }
            }
            "content" => {
                let content = joined(
                    value
                        .as_array()
                        .map(|content| content.iter().map(normal).collect())
                        .unwrap_or_else(|| vec![value.clone()]),
                );
                if !content.is_empty() {
                    out.insert(key.clone(), Value::Array(content));
                }
            }
            _ => {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    Value::Object(out)
}

fn normal_mark(mark: &Value) -> Value {
    match mark.get("attrs").and_then(Value::as_object) {
        Some(attrs) if attrs.values().any(|value| !value.is_null()) => mark.clone(),
        _ => json!({"type": kind(mark)}),
    }
}

/// Attributes that change what the node shows: null values and defaults are left out.
fn meaningful_attrs(node_kind: &str, attrs: &Value) -> Map<String, Value> {
    let Some(attrs) = attrs.as_object() else {
        return Map::new();
    };
    attrs
        .iter()
        .filter(|(key, value)| {
            !value.is_null()
                && !matches!(
                    (node_kind, key.as_str(), value.as_str(), value.as_u64()),
                    ("orderedList", "start", _, Some(1))
                        | ("orderedList", "type", Some("1"), _)
                        | ("codeBlock", "language", Some(""), _)
                )
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// Adjacent text nodes with the same marks, as one node.
fn joined(nodes: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for node in nodes {
        if let Some(last) = out.last_mut()
            && kind(last) == "text"
            && kind(&node) == "text"
            && last.get("marks") == node.get("marks")
            && last.as_object().map(Map::len) == node.as_object().map(Map::len)
        {
            let text = format!("{}{}", text_of(last), text_of(&node));
            if let Some(object) = last.as_object_mut() {
                object.insert("text".into(), Value::String(text));
            }
            continue;
        }
        out.push(node);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Writing a document as light Markdown

fn is_empty_paragraph(node: &Value) -> bool {
    kind(node) == "paragraph" && children(node).is_empty()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// Blocks separated by one blank line, plus one per empty paragraph. In a list item, a list that
/// directly follows the item's paragraph starts on the next line, as it reads more naturally.
fn render_blocks(blocks: &[Value], in_item: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut blank = 0;
    let mut started = false;
    let mut previous = "";
    for block in blocks {
        if is_empty_paragraph(block) {
            blank += 1;
            previous = "";
            continue;
        }
        let tight = in_item
            && previous == "paragraph"
            && matches!(kind(block), "bulletList" | "orderedList");
        if started && !tight {
            blank += 1;
        }
        lines.extend(std::iter::repeat_n(String::new(), blank));
        blank = 0;
        lines.extend(render_block(block));
        started = true;
        previous = kind(block);
    }
    lines.extend(std::iter::repeat_n(String::new(), blank));
    lines
}

fn render_block(block: &Value) -> Vec<String> {
    match kind(block) {
        "paragraph" => paragraph_lines(children(block)),
        "heading" => {
            let level = block
                .pointer("/attrs/level")
                .and_then(Value::as_u64)
                .and_then(|level| usize::try_from(level).ok())
                .unwrap_or(1)
                .clamp(1, 6);
            let hashes = "#".repeat(level);
            let text = segments(children(block))
                .iter()
                .map(|segment| inline_segment(segment))
                .collect::<Vec<_>>()
                .join("<br>");
            vec![if text.is_empty() {
                hashes
            } else {
                format!("{hashes} {text}")
            }]
        }
        "bulletList" => list_lines(block, None),
        "orderedList" => {
            let start = block
                .pointer("/attrs/start")
                .and_then(Value::as_u64)
                .unwrap_or(1);
            list_lines(block, Some(start))
        }
        "blockquote" => render_blocks(children(block), false)
            .into_iter()
            .map(|line| {
                if line.is_empty() {
                    ">".to_owned()
                } else {
                    format!("> {line}")
                }
            })
            .collect(),
        "codeBlock" => code_lines(block),
        "horizontalRule" => vec!["---".to_owned()],
        _ => Vec::new(),
    }
}

fn list_lines(list: &Value, start: Option<u64>) -> Vec<String> {
    let mut lines = Vec::new();
    for (index, item) in children(list).iter().enumerate() {
        let marker = match start {
            Some(start) => format!(
                "{}. ",
                start.saturating_add(u64::try_from(index).unwrap_or(u64::MAX))
            ),
            None => "- ".to_owned(),
        };
        let indent = " ".repeat(marker.len());
        let mut inner = render_blocks(children(item), true).into_iter();
        let first = inner.next().unwrap_or_default();
        lines.push(if first.is_empty() {
            marker.trim_end().to_owned()
        } else {
            format!("{marker}{first}")
        });
        for line in inner {
            lines.push(if line.is_empty() {
                line
            } else {
                format!("{indent}{line}")
            });
        }
    }
    lines
}

fn code_lines(block: &Value) -> Vec<String> {
    let code: String = children(block).iter().map(text_of).collect();
    let fence = "`".repeat((longest_run(&code, '`') + 1).max(3));
    let language = block
        .pointer("/attrs/language")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut lines = vec![format!("{fence}{language}")];
    if !code.is_empty() {
        lines.extend(code.split('\n').map(str::to_owned));
    }
    lines.push(fence);
    lines
}

fn longest_run(text: &str, character: char) -> usize {
    let mut longest = 0;
    let mut current = 0;
    for next in text.chars() {
        current = if next == character { current + 1 } else { 0 };
        longest = longest.max(current);
    }
    longest
}

/// Inline content split at its line breaks.
fn segments(inline: &[Value]) -> Vec<Vec<&Value>> {
    let mut segments = vec![Vec::new()];
    for node in inline {
        if kind(node) == "hardBreak" {
            segments.push(Vec::new());
        } else if let Some(last) = segments.last_mut() {
            last.push(node);
        }
    }
    segments
}

/// A paragraph's lines. A break between two lines of text is a new line; a break next to an
/// empty or blank line is `<br>`, since a blank line would end the paragraph.
fn paragraph_lines(inline: &[Value]) -> Vec<String> {
    let rendered: Vec<String> = segments(inline)
        .iter()
        .map(|segment| inline_segment(segment))
        .collect();
    let mut rendered = rendered.into_iter();
    let mut lines = Vec::new();
    let mut current = rendered.next().unwrap_or_default();
    for next in rendered {
        if is_blank(&current) || is_blank(&next) {
            current.push_str("<br>");
            current.push_str(&next);
        } else {
            lines.push(std::mem::replace(&mut current, next));
        }
    }
    lines.push(current);
    let mut lines: Vec<String> = lines.into_iter().map(escape_line_start).collect();
    // A first line starting with a space after a list would continue the list's last item.
    if let Some(first) = lines.first_mut()
        && first.starts_with(' ')
    {
        first.insert(0, '\\');
    }
    lines
}

fn opening(mark: &str) -> &'static str {
    match mark {
        "underline" => "<u>",
        "strike" => "~~",
        "bold" => "**",
        _ => "*",
    }
}

fn closing(mark: &str) -> &'static str {
    match mark {
        "underline" => "</u>",
        other => opening(other),
    }
}

/// Text between two line breaks, with its marks opened and closed around it.
fn inline_segment(nodes: &[&Value]) -> String {
    let mut out = String::new();
    let mut active: Vec<&str> = Vec::new();
    for node in nodes {
        let marks = mark_types(node);
        if marks.contains(&"code") {
            for mark in active.drain(..).rev() {
                out.push_str(closing(mark));
            }
            out.push_str(&code_span(text_of(node)));
            continue;
        }
        let wanted: Vec<&str> = MARK_ORDER
            .iter()
            .copied()
            .filter(|mark| marks.contains(mark))
            .collect();
        for mark in active.iter().rev() {
            if !wanted.contains(mark) {
                out.push_str(closing(mark));
            }
        }
        for mark in &wanted {
            if !active.contains(mark) {
                out.push_str(opening(mark));
            }
        }
        active = wanted;
        out.push_str(&escape_text(text_of(node)));
    }
    for mark in active.iter().rev() {
        out.push_str(closing(mark));
    }
    out
}

fn code_span(code: &str) -> String {
    let fence = "`".repeat(longest_run(code, '`') + 1);
    let padded = code.starts_with('`')
        || code.ends_with('`')
        || (code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty());
    if padded {
        format!("{fence} {code} {fence}")
    } else {
        format!("{fence}{code}{fence}")
    }
}

/// Text with what the dialect would read as markup kept as typed.
fn escape_text(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (index, &character) in characters.iter().enumerate() {
        let rest: String = characters[index..].iter().take(4).collect();
        let escaped = match character {
            '\\' | '*' | '`' => true,
            // A tilde next to another tilde, or at an edge where markup may meet it.
            '~' => {
                index == 0
                    || index + 1 == characters.len()
                    || characters.get(index + 1) == Some(&'~')
                    || characters[index - 1] == '~'
            }
            '<' => rest.starts_with("<br>") || rest.starts_with("<u>") || rest.starts_with("</u>"),
            _ => false,
        };
        if escaped {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// A paragraph line that would open a block keeps its first character as typed.
fn escape_line_start(line: String) -> String {
    if !opens_block(&line) {
        return line;
    }
    if let Some((digits, _, _)) = ordered_marker(&line) {
        return format!("{digits}\\{}", &line[digits.len()..]);
    }
    format!("\\{line}")
}

// ---------------------------------------------------------------------------------------------
// Reading light Markdown

fn empty_paragraphs(count: usize) -> impl Iterator<Item = Value> {
    std::iter::repeat_n(json!({"type": "paragraph"}), count)
}

fn count_blank(lines: &[&str], from: usize) -> usize {
    lines
        .iter()
        .skip(from)
        .take_while(|line| is_blank(line))
        .count()
}

/// The blocks of a container. `depth` is the number of levels its ancestors take.
fn blocks(lines: &[&str], depth: usize) -> Result<Vec<Value>, MarkdownError> {
    if depth + 2 > MAX_DEPTH {
        return Err(MarkdownError::TooDeep);
    }
    let mut out = Vec::new();
    let mut index = count_blank(lines, 0);
    out.extend(empty_paragraphs(index));
    while index < lines.len() {
        let (block, next) = block_at(lines, index, depth)?;
        out.push(block);
        let blank = count_blank(lines, next);
        index = next + blank;
        if index >= lines.len() {
            out.extend(empty_paragraphs(blank));
        } else {
            out.extend(empty_paragraphs(blank.saturating_sub(1)));
        }
    }
    Ok(out)
}

fn block_at(lines: &[&str], index: usize, depth: usize) -> Result<(Value, usize), MarkdownError> {
    let line = lines[index];
    if let Some((fence, language)) = fence_open(line) {
        let end = lines[index + 1..]
            .iter()
            .position(|candidate| *candidate == fence)
            .map(|offset| index + 1 + offset);
        let code_end = end.unwrap_or(lines.len());
        let code = lines[index + 1..code_end].join("\n");
        let mut block = json!({"type": "codeBlock", "attrs": {"language": if language.is_empty() { Value::Null } else { Value::String(language.to_owned()) }}});
        if !code.is_empty() {
            block["content"] = json!([{"type": "text", "text": code}]);
        }
        return Ok((block, end.map_or(lines.len(), |end| end + 1)));
    }
    if line == "---" {
        return Ok((json!({"type": "horizontalRule"}), index + 1));
    }
    if let Some((level, content)) = heading(line) {
        let mut block = json!({"type": "heading", "attrs": {"level": level}});
        let inline = inline(content);
        if !inline.is_empty() {
            block["content"] = Value::Array(inline);
        }
        return Ok((block, index + 1));
    }
    if line.starts_with('>') {
        let end = lines[index..]
            .iter()
            .position(|candidate| !candidate.starts_with('>'))
            .map_or(lines.len(), |offset| index + offset);
        let inner: Vec<&str> = lines[index..end]
            .iter()
            .map(|line| {
                line.strip_prefix("> ")
                    .or_else(|| line.strip_prefix('>'))
                    .unwrap_or(line)
            })
            .collect();
        let content = blocks(&inner, depth + 1)?;
        return Ok((json!({"type": "blockquote", "content": content}), end));
    }
    if bullet_marker(line).is_some() || ordered_marker(line).is_some() {
        return list_at(lines, index, depth);
    }
    let end = lines[index + 1..]
        .iter()
        .position(|candidate| is_blank(candidate) || opens_block(candidate))
        .map_or(lines.len(), |offset| index + 1 + offset);
    let mut content = Vec::new();
    for (number, line) in lines[index..end].iter().enumerate() {
        if number > 0 {
            content.push(json!({"type": "hardBreak"}));
        }
        content.extend(inline(line));
    }
    // A paragraph of white space alone reads as a blank line, as it would be written.
    let blank_text = content.iter().all(|node| {
        kind(node) == "text"
            && !mark_types(node).contains(&"code")
            && text_of(node).trim().is_empty()
    });
    let mut block = json!({"type": "paragraph"});
    if !content.is_empty() && !blank_text {
        block["content"] = Value::Array(content);
    }
    Ok((block, end))
}

/// A list of items of one kind, from `index`.
fn list_at(lines: &[&str], index: usize, depth: usize) -> Result<(Value, usize), MarkdownError> {
    let ordered = ordered_marker(lines[index]);
    let mut items = Vec::new();
    let mut next = index;
    while next < lines.len() {
        let (width, first) = match (&ordered, item_marker(lines[next])) {
            (None, Some(Marker::Bullet(first))) => (2, first),
            (Some(_), Some(Marker::Ordered(width, first))) => (width, first),
            _ => break,
        };
        let mut item_lines = vec![first];
        next += 1;
        loop {
            if next < lines.len() && indented(lines[next], width) {
                item_lines.push(&lines[next][width..]);
                next += 1;
            } else if next < lines.len() && is_blank(lines[next]) {
                let blank = count_blank(lines, next);
                if next + blank < lines.len() && indented(lines[next + blank], width) {
                    item_lines.extend(std::iter::repeat_n("", blank));
                    next += blank;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        let mut content = blocks(&item_lines, depth + 2)?;
        if content
            .first()
            .is_none_or(|first| kind(first) != "paragraph")
        {
            content.insert(0, json!({"type": "paragraph"}));
        }
        items.push(json!({"type": "listItem", "content": content}));
    }
    let list = match ordered {
        Some((_, start, _)) => {
            json!({"type": "orderedList", "attrs": {"start": start}, "content": items})
        }
        None => json!({"type": "bulletList", "content": items}),
    };
    Ok((list, next))
}

enum Marker<'a> {
    Bullet(&'a str),
    Ordered(usize, &'a str),
}

fn item_marker(line: &str) -> Option<Marker<'_>> {
    if let Some(first) = bullet_marker(line) {
        return Some(Marker::Bullet(first));
    }
    ordered_marker(line).map(|(digits, _, first)| Marker::Ordered(digits.len() + 2, first))
}

fn bullet_marker(line: &str) -> Option<&str> {
    if line == "-" {
        Some("")
    } else {
        line.strip_prefix("- ")
    }
}

/// The digits, the number and the item's first line, for `12. text` or `12.`.
fn ordered_marker(line: &str) -> Option<(&str, u64, &str)> {
    let digits_end = line
        .char_indices()
        .find(|(_, character)| !character.is_ascii_digit())
        .map_or(line.len(), |(index, _)| index);
    if digits_end == 0 || digits_end > 9 {
        return None;
    }
    let digits = &line[..digits_end];
    let rest = line[digits_end..].strip_prefix('.')?;
    let first = if rest.is_empty() {
        ""
    } else {
        rest.strip_prefix(' ')?
    };
    Some((digits, digits.parse().ok()?, first))
}

/// A line indented by `width` spaces under an item's text, with something after them.
fn indented(line: &str, width: usize) -> bool {
    line.len() > width
        && line.as_bytes()[..width].iter().all(|byte| *byte == b' ')
        && !is_blank(line)
}

fn fence_open(line: &str) -> Option<(&str, &str)> {
    let run = line.len() - line.trim_start_matches('`').len();
    if run < 3 {
        return None;
    }
    let (fence, rest) = line.split_at(run);
    (!rest.contains('`')).then(|| (fence, rest.trim()))
}

fn heading(line: &str) -> Option<(u64, &str)> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &line[hashes..];
    let content = if rest.is_empty() {
        ""
    } else {
        rest.strip_prefix(' ')?
    };
    Some((u64::try_from(hashes).ok()?, content))
}

/// Whether a line starts a block other than a paragraph.
fn opens_block(line: &str) -> bool {
    fence_open(line).is_some()
        || line == "---"
        || heading(line).is_some()
        || line.starts_with('>')
        || bullet_marker(line).is_some()
        || ordered_marker(line).is_some()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Bold,
    Italic,
    Strike,
}

impl Mark {
    fn literal(self) -> &'static str {
        match self {
            Self::Bold => "**",
            Self::Italic => "*",
            Self::Strike => "~~",
        }
    }
}

#[derive(Debug)]
enum Token {
    Text(String),
    /// A bold, italic or strike delimiter, with the characters around its run.
    Delimiter {
        mark: Mark,
        before: Option<char>,
        after: Option<char>,
    },
    UnderlineOpen,
    UnderlineClose,
    Break,
    Code(String),
}

fn tokens(line: &str) -> Vec<Token> {
    let characters: Vec<char> = line.chars().collect();
    let runs = backtick_runs(&characters);
    let mut out = Vec::new();
    let mut text = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        match character {
            '\\' if characters
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_punctuation() || *next == ' ') =>
            {
                text.push(characters[index + 1]);
                index += 2;
            }
            '`' => {
                let length = run_length(&characters, index, '`');
                let closing = runs
                    .iter()
                    .find(|(start, run)| *start >= index + length && *run == length)
                    .map(|(start, _)| *start);
                match closing {
                    Some(close) => {
                        flush_text(&mut text, &mut out);
                        let code: String = characters[index + length..close].iter().collect();
                        out.push(Token::Code(strip_code_padding(code)));
                        index = close + length;
                    }
                    None => {
                        text.extend(std::iter::repeat_n('`', length));
                        index += length;
                    }
                }
            }
            '*' | '~' => {
                let length = run_length(&characters, index, character);
                let before = index.checked_sub(1).map(|previous| characters[previous]);
                let after = characters.get(index + length).copied();
                let (pair, single) = if character == '*' {
                    (Mark::Bold, Some(Mark::Italic))
                } else {
                    (Mark::Strike, None)
                };
                flush_text(&mut text, &mut out);
                for _ in 0..length / 2 {
                    out.push(Token::Delimiter {
                        mark: pair,
                        before,
                        after,
                    });
                }
                if length % 2 == 1 {
                    match single {
                        Some(mark) => out.push(Token::Delimiter {
                            mark,
                            before,
                            after,
                        }),
                        None => text.push('~'),
                    }
                }
                index += length;
            }
            '<' => {
                let rest: String = characters[index..].iter().take(4).collect();
                let tag = if rest.starts_with("<br>") {
                    Some((Token::Break, 4))
                } else if rest.starts_with("<u>") {
                    Some((Token::UnderlineOpen, 3))
                } else if rest.starts_with("</u>") {
                    Some((Token::UnderlineClose, 4))
                } else {
                    None
                };
                match tag {
                    Some((token, length)) => {
                        flush_text(&mut text, &mut out);
                        out.push(token);
                        index += length;
                    }
                    None => {
                        text.push('<');
                        index += 1;
                    }
                }
            }
            _ => {
                text.push(character);
                index += 1;
            }
        }
    }
    flush_text(&mut text, &mut out);
    out
}

fn flush_text(text: &mut String, out: &mut Vec<Token>) {
    if !text.is_empty() {
        out.push(Token::Text(std::mem::take(text)));
    }
}

fn run_length(characters: &[char], from: usize, character: char) -> usize {
    characters[from..]
        .iter()
        .take_while(|next| **next == character)
        .count()
}

/// Every backtick run of a line, as (start, length). A backslash keeps a backtick from opening
/// code, but inside code a backslash is text, so any run can close it.
fn backtick_runs(characters: &[char]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        if characters[index] == '`' {
            let length = run_length(characters, index, '`');
            runs.push((index, length));
            index += length;
        } else {
            index += 1;
        }
    }
    runs
}

/// Code between backtick runs, without the one space each side that a padded span adds.
fn strip_code_padding(code: String) -> String {
    if code.len() >= 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
        code[1..code.len() - 1].to_owned()
    } else {
        code
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct Active {
    bold: bool,
    italic: bool,
    strike: bool,
    underline: bool,
}

impl Active {
    fn has(self, mark: Mark) -> bool {
        match mark {
            Mark::Bold => self.bold,
            Mark::Italic => self.italic,
            Mark::Strike => self.strike,
        }
    }

    fn set(&mut self, mark: Mark, on: bool) {
        match mark {
            Mark::Bold => self.bold = on,
            Mark::Italic => self.italic = on,
            Mark::Strike => self.strike = on,
        }
    }

    fn marks(self) -> Vec<Value> {
        [
            (self.underline, "underline"),
            (self.strike, "strike"),
            (self.bold, "bold"),
            (self.italic, "italic"),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| json!({"type": name}))
        .collect()
    }
}

fn text_node(text: String, marks: Vec<Value>) -> Value {
    if marks.is_empty() {
        json!({"type": "text", "text": text})
    } else {
        json!({"type": "text", "text": text, "marks": marks})
    }
}

fn is_closer(before: Option<char>) -> bool {
    before.is_some_and(|character| !character.is_whitespace())
}

/// A character of a line with its marks, or a node that is not text (a line break or code).
enum Piece {
    Character(char, Active),
    Node(Value),
}

/// The inline nodes of one line of a paragraph, or of a heading.
fn inline(line: &str) -> Vec<Value> {
    let tokens = tokens(line);
    // Whether a valid closing delimiter of each mark, or an underline end, follows a token
    // before the next line break.
    let mut closer_after = vec![[false; 4]; tokens.len() + 1];
    for index in (0..tokens.len()).rev() {
        let mut later = closer_after[index + 1];
        match &tokens[index] {
            Token::Break => later = [false; 4],
            Token::Delimiter { mark, before, .. } if is_closer(*before) => {
                later[*mark as usize] = true;
            }
            Token::UnderlineClose => later[3] = true,
            _ => {}
        }
        closer_after[index] = later;
    }
    let mut pieces = Vec::new();
    let mut active = Active::default();
    let push = |pieces: &mut Vec<Piece>, text: &str, active: Active| {
        pieces.extend(
            text.chars()
                .map(|character| Piece::Character(character, active)),
        );
    };
    for (index, token) in tokens.iter().enumerate() {
        let later = closer_after[index + 1];
        match token {
            Token::Text(part) => push(&mut pieces, part, active),
            Token::Delimiter {
                mark,
                before,
                after,
            } => {
                let toggles = if active.has(*mark) {
                    is_closer(*before)
                } else {
                    after.is_some_and(|character| !character.is_whitespace())
                        && later[*mark as usize]
                };
                if toggles {
                    active.set(*mark, !active.has(*mark));
                } else {
                    push(&mut pieces, mark.literal(), active);
                }
            }
            Token::UnderlineOpen if !active.underline && later[3] => active.underline = true,
            Token::UnderlineOpen => push(&mut pieces, "<u>", active),
            Token::UnderlineClose if active.underline => active.underline = false,
            Token::UnderlineClose => push(&mut pieces, "</u>", active),
            Token::Break => {
                pieces.push(Piece::Node(json!({"type": "hardBreak"})));
                active = Active::default();
            }
            Token::Code(code) => {
                if !code.is_empty() {
                    pieces.push(Piece::Node(text_node(
                        code.clone(),
                        vec![json!({"type": "code"})],
                    )));
                }
            }
        }
    }
    trim_mark_edges(&mut pieces);
    grouped(pieces)
}

/// Bold, italic and strike never start or end with white space, so that writing them again
/// gives the same text: white space at the edge of such a span leaves the mark.
fn trim_mark_edges(pieces: &mut [Piece]) {
    for mark in [Mark::Bold, Mark::Italic, Mark::Strike] {
        let marked =
            |piece: &Piece| matches!(piece, Piece::Character(_, active) if active.has(mark));
        let mut index = 0;
        while index < pieces.len() {
            if !marked(&pieces[index]) {
                index += 1;
                continue;
            }
            let start = index;
            while index < pieces.len() && marked(&pieces[index]) {
                index += 1;
            }
            let span = &mut pieces[start..index];
            for piece in span.iter_mut() {
                match piece {
                    Piece::Character(character, active) if character.is_whitespace() => {
                        active.set(mark, false);
                    }
                    _ => break,
                }
            }
            for piece in span.iter_mut().rev() {
                match piece {
                    Piece::Character(character, active) if character.is_whitespace() => {
                        active.set(mark, false);
                    }
                    _ => break,
                }
            }
        }
    }
}

/// Consecutive characters with the same marks, as text nodes.
fn grouped(pieces: Vec<Piece>) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut text = String::new();
    let mut marks = Active::default();
    for piece in pieces {
        match piece {
            Piece::Character(character, active) => {
                if active != marks && !text.is_empty() {
                    nodes.push(text_node(std::mem::take(&mut text), marks.marks()));
                }
                marks = active;
                text.push(character);
            }
            Piece::Node(node) => {
                if !text.is_empty() {
                    nodes.push(text_node(std::mem::take(&mut text), marks.marks()));
                }
                nodes.push(node);
            }
        }
    }
    if !text.is_empty() {
        nodes.push(text_node(text, marks.marks()));
    }
    nodes
}

#[cfg(test)]
mod tests;
