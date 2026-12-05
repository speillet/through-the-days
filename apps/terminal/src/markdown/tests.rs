#![allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use super::{MAX_DEPTH, MarkdownError, editable_text, levels, normal, parse, render};
use proptest::prelude::*;
use serde_json::{Value, json};

fn doc(content: Value) -> Value {
    json!({"type": "doc", "content": content})
}

fn text(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn marked(text: &str, marks: &[&str]) -> Value {
    let marks: Vec<Value> = marks.iter().map(|mark| json!({"type": mark})).collect();
    json!({"type": "text", "text": text, "marks": marks})
}

fn paragraph(content: Value) -> Value {
    json!({"type": "paragraph", "content": content})
}

/// The text and document read back from it, which must give the same document again.
fn round_trip(text: &str) -> Value {
    let document = parse(text).unwrap();
    assert_eq!(
        editable_text(&document).as_deref(),
        Some(render(&document).as_str()),
        "{text:?} did not read back the same"
    );
    document
}

#[test]
fn plain_paragraphs_and_breaks() {
    let document = round_trip("Coffee on the balcony.\nThen two calls.\n\nA second paragraph.");
    assert_eq!(
        document,
        doc(json!([
            paragraph(
                json!([text("Coffee on the balcony."), {"type": "hardBreak"}, text("Then two calls.")])
            ),
            paragraph(json!([text("A second paragraph.")])),
        ]))
    );
}

#[test]
fn blank_lines_are_empty_paragraphs() {
    assert_eq!(parse("").unwrap(), doc(json!([{"type": "paragraph"}])));
    assert_eq!(
        parse("\na\n\n\nb\n").unwrap(),
        doc(json!([
            {"type": "paragraph"},
            paragraph(json!([text("a")])),
            {"type": "paragraph"},
            paragraph(json!([text("b")])),
            {"type": "paragraph"},
        ]))
    );
    for document in [
        doc(json!([{"type": "paragraph"}])),
        doc(json!([{"type": "paragraph"}, {"type": "paragraph"}, paragraph(json!([text("a")]))])),
        doc(json!([paragraph(json!([text("a")])), {"type": "paragraph"}, {"type": "paragraph"}])),
    ] {
        assert!(editable_text(&document).is_some(), "{document}");
    }
}

#[test]
fn every_block_reads_back() {
    let text = "# A slow start\n\n- finish the report\n- call Léa\n  0. zero\n  1. one\n\n> Small steps count.\n>\n> Twice.\n\n```rust\nlet a = 1;\n\nlet b = 2;\n```\n\n---\n\n9. nine\n10. ten";
    let document = round_trip(text);
    assert_eq!(render(&document), text);
    let kinds: Vec<&str> = document["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "heading",
            "bulletList",
            "blockquote",
            "codeBlock",
            "horizontalRule",
            "orderedList"
        ]
    );
    assert_eq!(
        document["content"][1]["content"][1]["content"][1]["attrs"]["start"],
        0
    );
    assert_eq!(document["content"][5]["attrs"]["start"], 9);
    assert_eq!(document["content"][3]["attrs"]["language"], "rust");
}

#[test]
fn list_items_hold_several_blocks() {
    let text = "- first\n\n  second paragraph\n- next\n-\n  - nested under an empty item";
    let document = round_trip(text);
    let items = document["content"][0]["content"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["content"].as_array().unwrap().len(), 2);
    assert_eq!(items[2]["content"][0], json!({"type": "paragraph"}));
    assert_eq!(items[2]["content"][1]["type"], "bulletList");
}

#[test]
fn marks_read_back() {
    let document = round_trip("**bold** *italic* ~~gone~~ <u>under</u> `code` ***both***");
    let content = document["content"][0]["content"].as_array().unwrap();
    assert_eq!(content[0], marked("bold", &["bold"]));
    assert_eq!(content[2], marked("italic", &["italic"]));
    assert_eq!(content[4], marked("gone", &["strike"]));
    assert_eq!(content[6], marked("under", &["underline"]));
    assert_eq!(content[8], marked("code", &["code"]));
    assert_eq!(content[10], marked("both", &["bold", "italic"]));
}

#[test]
fn adjacent_and_overlapping_marks_write_and_read_back() {
    let document = doc(json!([paragraph(json!([
        marked("a", &["italic"]),
        marked("b", &["bold"]),
        marked("c", &["bold", "italic", "strike"]),
        text(" "),
        marked(" spaced underline ", &["underline"]),
        marked("x`y", &["code"]),
        marked("`edge", &["code"]),
    ]))]));
    let text = editable_text(&document).unwrap();
    assert_eq!(normal(&parse(&text).unwrap()), normal(&document));
}

/// terminal-journal — Light Markdown writing / Characters typed as text.
#[test]
fn characters_that_are_not_this_dialect_stay_text() {
    for typed in [
        "Café & co <3",
        "[a link](https://example.invalid) and <b>bold?</b> <br/> <script>",
        "2 * 3 * 4 = 24, and ~5 minutes",
        "snake_case_words and #hashtag",
        "a lone ` backtick and ** spaced ** stars",
    ] {
        let document = round_trip(typed);
        assert_eq!(
            document,
            doc(json!([paragraph(json!([text(typed)]))])),
            "{typed}"
        );
    }
}

#[test]
fn text_that_looks_like_markup_is_written_escaped() {
    let document = doc(json!([
        paragraph(json!([text("# not a heading")])),
        paragraph(json!([text("- not a list"), {"type": "hardBreak"}, text("12. not numbered")])),
        paragraph(json!([text("> not quoted")])),
        paragraph(json!([text("---")])),
        paragraph(json!([text("```")])),
        paragraph(json!([text("**stars** and ~~tildes~~ and a \\ backslash")])),
        paragraph(json!([text("literal <u> and <br> tags")])),
    ]));
    let text = editable_text(&document).unwrap();
    assert!(text.contains("\\# not a heading"));
    assert!(text.contains("\\- not a list\n12\\. not numbered"));
    assert!(text.contains("\\<u>"));
    assert_eq!(parse(&text).unwrap(), document);
}

#[test]
fn breaks_next_to_empty_lines_use_br() {
    let document = doc(json!([
        paragraph(json!([{"type": "hardBreak"}, text("after a leading break")])),
        paragraph(json!([text("a"), {"type": "hardBreak"}, {"type": "hardBreak"}, text("b")])),
        paragraph(json!([text("ends with a break"), {"type": "hardBreak"}])),
        paragraph(
            json!([text("a"), {"type": "hardBreak"}, text("   "), {"type": "hardBreak"}, text("b")])
        ),
        json!({"type": "heading", "attrs": {"level": 3}, "content": [text("two"), {"type": "hardBreak"}, text("lines")]}),
    ]));
    let text = editable_text(&document).unwrap();
    assert!(text.starts_with("<br>after a leading break"));
    assert!(text.contains("### two<br>lines"));
    assert_eq!(parse(&text).unwrap(), document);
}

/// terminal-journal — Light Markdown writing / Writing the terminal cannot reproduce.
#[test]
fn documents_the_dialect_cannot_reproduce_are_not_editable() {
    for document in [
        // Bold that starts with a space.
        doc(json!([paragraph(json!([
            text("a"),
            marked(" b", &["bold"])
        ]))])),
        // A link mark, which the journal does not allow but a crafted document may hold.
        doc(json!([paragraph(
            json!([{"type": "text", "text": "x", "marks": [{"type": "link", "attrs": {"href": "https://example.invalid"}}]}])
        )])),
        // A heading level outside 1 to 6.
        doc(json!([{"type": "heading", "attrs": {"level": 7}, "content": [text("deep")]}])),
        // A numbered list by letters.
        doc(
            json!([{"type": "orderedList", "attrs": {"start": 1, "type": "a"}, "content": [{"type": "listItem", "content": [paragraph(json!([text("x")]))]}]}]),
        ),
        // A paragraph of spaces only.
        doc(json!([paragraph(json!([text("   ")]))])),
        // A list item ending with an empty paragraph.
        doc(
            json!([{"type": "bulletList", "content": [{"type": "listItem", "content": [paragraph(json!([text("x")])), {"type": "paragraph"}]}]}]),
        ),
        // An unknown node.
        doc(json!([{"type": "table"}])),
    ] {
        assert_eq!(editable_text(&document), None, "{document}");
    }
}

#[test]
fn stored_defaults_and_split_text_do_not_prevent_editing() {
    let stored = doc(json!([
        {"type": "paragraph", "attrs": {"textAlign": null}, "content": [text("split "), text("text"), {"type": "hardBreak", "marks": [{"type": "bold"}]}, text("x")]},
        {"type": "orderedList", "attrs": {"start": 1, "type": null}, "content": [{"type": "listItem", "content": [paragraph(json!([text("one")]))]}]},
        {"type": "codeBlock", "attrs": {"language": null}, "content": [text("code")]},
        {"type": "paragraph", "content": [{"type": "text", "text": "both", "marks": [{"type": "italic"}, {"type": "bold"}]}]},
    ]));
    let text = editable_text(&stored).unwrap();
    assert_eq!(
        text,
        "split text\nx\n\n1. one\n\n```\ncode\n```\n\n***both***"
    );
}

/// terminal-journal — Light Markdown writing / Nesting beyond the limit.
#[test]
fn nesting_beyond_the_journal_limit_is_refused() {
    let quoted = format!("{}deep", "> ".repeat(MAX_DEPTH));
    assert_eq!(parse(&quoted), Err(MarkdownError::TooDeep));
    let fitting = format!("{}deep", "> ".repeat(MAX_DEPTH - 3));
    let document = parse(&fitting).unwrap();
    assert!(levels(&document) <= MAX_DEPTH);
    assert!(editable_text(&document).is_some());
}

/// Reading long writing back takes time in proportion to its length: four times the paragraphs
/// take far less than the sixteen times a quadratic step would. A fixed time limit would depend on
/// how busy the machine is, so each size keeps the fastest of three runs and only the ratio counts.
#[test]
fn long_writing_reads_back_in_linear_time() {
    let paragraph =
        "Une journée paisible, avec **un peu** de *travail* et ~~rien~~ d'autre. ".repeat(10);
    let fastest = |paragraphs: usize| {
        let text = vec![paragraph.as_str(); paragraphs].join("\n\n");
        (0..3)
            .map(|_| {
                let started = std::time::Instant::now();
                let document = parse(&text).unwrap();
                assert!(editable_text(&document).is_some());
                started.elapsed()
            })
            .min()
            .unwrap()
    };
    let shorter = fastest(250);
    let longer = fastest(1_000);
    assert!(
        longer < shorter * 10,
        "{shorter:?} for 250 paragraphs, {longer:?} for 1,000"
    );
}

/// Shapes the journal and the desktop editor accept.
fn assert_valid(node: &Value) {
    let kind = node["type"].as_str().unwrap();
    assert!(
        [
            "doc",
            "paragraph",
            "text",
            "heading",
            "bulletList",
            "orderedList",
            "listItem",
            "blockquote",
            "codeBlock",
            "hardBreak",
            "horizontalRule"
        ]
        .contains(&kind),
        "{kind}"
    );
    if kind == "text" {
        assert!(!node["text"].as_str().unwrap().is_empty());
    }
    if let Some(marks) = node.get("marks").and_then(Value::as_array) {
        for mark in marks {
            assert!(
                ["bold", "italic", "strike", "code", "underline"]
                    .contains(&mark["type"].as_str().unwrap())
            );
        }
        if marks.iter().any(|mark| mark["type"] == "code") {
            assert_eq!(marks.len(), 1, "code excludes other marks");
        }
    }
    let content = node.get("content").and_then(Value::as_array);
    match kind {
        "listItem" => assert_eq!(content.unwrap()[0]["type"], "paragraph"),
        "doc" | "blockquote" | "bulletList" | "orderedList" => {
            assert!(!content.unwrap().is_empty())
        }
        _ => {}
    }
    for child in content.into_iter().flatten() {
        assert_valid(child);
    }
}

const FRAGMENTS: &[&str] = &[
    "a", "b", "é", "🌿", " ", "  ", "\n", "\n\n", "-", "- ", "1", "2.", ". ", "#", "# ", ">", "> ",
    "*", "**", "~", "~~", "`", "``", "```", "\\", "<", "<u>", "</u>", "<br>", "---", "[", "]", "_",
    "\t", "    ", "10. ", "9.", "\r\n", "> > ", "- - ", "```rust", "\u{a0}", "&",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// Whatever the person types becomes a valid document that reopens for editing as typed:
    /// writing it again and reading it back gives the same document.
    #[test]
    fn typed_text_becomes_a_document_that_reopens_the_same(
        parts in prop::collection::vec(prop::sample::select(FRAGMENTS), 0..60)
    ) {
        let typed = parts.concat();
        if let Ok(document) = parse(&typed) {
            assert_valid(&document);
            prop_assert!(levels(&document) <= MAX_DEPTH);
            let text = editable_text(&document);
            prop_assert!(text.is_some(), "{typed:?} -> {document}");
            let text = text.unwrap_or_default();
            prop_assert_eq!(normal(&parse(&text).unwrap()), normal(&document));
        }
    }

    #[test]
    fn any_text_reads_without_panicking(typed in ".{0,200}") {
        let _ = parse(&typed).map(|document| editable_text(&document));
    }
}
