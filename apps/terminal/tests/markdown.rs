//! terminal-journal — Light Markdown writing, and journal-editor — Portable document fidelity:
//! the shared fixture of documents written in the terminal dialect.
//!
//! Each case keeps the canonical text and the document it reads as. These tests check that the
//! text reads back exactly and that journal-core saves every document; the desktop's
//! `terminal-markdown.test.ts` checks that its editor opens every document exactly. Run with
//! `TTD_UPDATE_MARKDOWN_FIXTURES=1` to write the fixture again from the inputs below.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use journal_core::{Entry, Journal, Slot};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::PathBuf};
use through_the_days_terminal::markdown::{editable_text, parse};

/// What a person might type, by case name.
const INPUTS: &[(&str, &str)] = &[
    (
        "paragraphs and line breaks",
        "Coffee on the balcony.\nThen two calls.\n\nA second paragraph.",
    ),
    (
        "blank lines as empty paragraphs",
        "\nAfter one empty paragraph.\n\n\n\nAfter two more.\n",
    ),
    (
        "headings",
        "# One\n\n## Two\n\n### Three<br>with a break\n\n#### Four\n\n##### Five\n\n###### Six\n\n#",
    ),
    (
        "bulleted list with a numbered list from zero",
        "- finish the report\n- call Léa\n  0. zero\n  1. one",
    ),
    ("numbered list from nine", "9. nine\n10. ten\n11. eleven"),
    (
        "items with several blocks",
        "- first\n\n  second paragraph\n- next\n-\n  - nested under an empty item",
    ),
    (
        "quotation",
        "> Small steps count.\n>\n> - even in a list\n>\n> > and quoted again",
    ),
    (
        "code blocks",
        "```rust\nlet a = 1;\n\nlet b = 2;\n```\n\n````\na line of ``` inside\n````\n\n```\n```",
    ),
    ("rule", "Before\n\n---\n\nAfter"),
    (
        "marks",
        "**bold** *italic* ~~gone~~ <u>under</u> `code` ***both*** *a***b** <u>**mixed**</u> ``a`b``",
    ),
    (
        "markup kept as text",
        "\\# not a heading\n\\- not a list\n12\\. not numbered\n\\> not quoted\n\\*not italic\\* and \\~\\~not struck\\~\\~ and a \\\\ backslash and \\<u> literal",
    ),
    (
        "links, HTML and symbols stay text",
        "Café & co <3, [a link](https://example.invalid), <b>bold?</b>, 2 * 3 * 4, ~5 minutes, snake_case",
    ),
    (
        "a paragraph starting with spaces after a list",
        "- item\n\n\\   indented text",
    ),
    (
        "languages and emoji",
        "Une journée paisible 🌿 — 平和な一日 — 👩‍💻\n¡Hola! Привет",
    ),
    (
        "breaks next to empty lines",
        "<br>after a leading break\n\na<br>\nb\n\nends with a break<br>",
    ),
];

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/markdown.json")
}

fn cases() -> Vec<Value> {
    if std::env::var_os("TTD_UPDATE_MARKDOWN_FIXTURES").is_some() {
        let cases: Vec<Value> = INPUTS
            .iter()
            .map(|(name, input)| {
                let document = parse(input).unwrap();
                let text = editable_text(&document).expect(name);
                json!({"name": name, "text": text, "document": document})
            })
            .collect();
        let path = fixture_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            format!("{}\n", serde_json::to_string_pretty(&cases).unwrap()),
        )
        .unwrap();
    }
    serde_json::from_str(&fs::read_to_string(fixture_path()).unwrap()).unwrap()
}

#[test]
fn every_fixture_text_reads_back_as_its_document() {
    let cases = cases();
    assert_eq!(cases.len(), INPUTS.len());
    for (case, (name, input)) in cases.iter().zip(INPUTS) {
        assert_eq!(case["name"], *name);
        let text = case["text"].as_str().unwrap();
        assert_eq!(parse(text).unwrap(), case["document"], "{name}");
        assert_eq!(
            editable_text(&case["document"]).as_deref(),
            Some(text),
            "{name}"
        );
        // The typed input and the canonical text describe the same document.
        assert_eq!(parse(input).unwrap(), case["document"], "{name}");
    }
}

#[test]
fn the_fixture_covers_every_node_and_mark() {
    fn collect(node: &Value, kinds: &mut BTreeSet<String>) {
        if let Some(kind) = node["type"].as_str() {
            kinds.insert(kind.to_owned());
        }
        for mark in node["marks"].as_array().into_iter().flatten() {
            kinds.insert(format!("mark:{}", mark["type"].as_str().unwrap()));
        }
        for child in node["content"].as_array().into_iter().flatten() {
            collect(child, kinds);
        }
    }
    let mut kinds = BTreeSet::new();
    for case in cases() {
        collect(&case["document"], &mut kinds);
    }
    for expected in [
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
        "horizontalRule",
        "mark:bold",
        "mark:italic",
        "mark:strike",
        "mark:underline",
        "mark:code",
    ] {
        assert!(kinds.contains(expected), "{expected}");
    }
}

/// journal-core validates and saves every document the dialect produces.
#[test]
fn the_journal_saves_every_fixture_document() {
    let directory = tempfile::tempdir().unwrap();
    let journal = Journal::open(&directory.path().join("journal.sqlite")).unwrap();
    for (day, case) in cases().iter().enumerate() {
        let mut entry = Entry::draft_in(
            &format!("2026-11-{:02}", day + 1),
            Slot::Morning,
            "Europe/Paris",
            journal_core::Depth::Daily,
        );
        entry.document = case["document"].clone();
        let name = case["name"].as_str().unwrap();
        let saved = journal
            .save(entry)
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(saved.document, case["document"]);
    }
}
