use std::collections::{BTreeMap, BTreeSet};

type Commands = BTreeMap<String, BTreeSet<String>>;

fn renderer_calls() -> Commands {
    let source = concat!(
        include_str!("../../../src/api/tauri/shared.ts"),
        include_str!("../../../src/api/tauri/journal.ts"),
        include_str!("../../../src/api/tauri/reading.ts"),
        include_str!("../../../src/api/tauri/exploration.ts"),
        include_str!("../../../src/api/tauri/keywords.ts"),
        include_str!("../../../src/api/tauri/goals.ts"),
        include_str!("../../../src/api/tauri/semantic.ts"),
        include_str!("../../../src/api/tauri/memories.ts"),
        include_str!("../../../src/api/tauri/questions.ts"),
        include_str!("../../../src/api/tauri/patterns.ts"),
        include_str!("../../../src/api/tauri/topic-recall.ts"),
        include_str!("../../../src/api/tauri/preservation.ts"),
        include_str!("../../../src/api/tauri/practice.ts"),
        include_str!("../../../src/api/tauri/ai.ts"),
        include_str!("../../../src/api/tauri/desktop.ts")
    );
    let mut calls = Commands::new();
    for (index, _) in source.match_indices("call<") {
        let rest = &source[index..];
        let paren = rest.find('(').unwrap();
        if !rest[..paren].ends_with('>') {
            continue;
        }
        let after_open = rest[paren + 1..].trim_start();
        let quote = match after_open.as_bytes().first() {
            Some(b'\'') => '\'',
            Some(b'"') => '"',
            _ => continue,
        };
        let open = rest.len() - after_open.len() + 1;
        let close = open + rest[open..].find(quote).unwrap();
        let after = rest[close + 1..].trim_start();
        let arguments = match after.strip_prefix(',') {
            Some(object) => {
                let object = object.trim_start().strip_prefix('{').unwrap();
                object[..object.find('}').unwrap()]
                    .split(',')
                    .filter_map(|argument| argument.split(':').next())
                    .map(str::trim)
                    .filter(|argument| !argument.is_empty())
                    .map(str::to_owned)
                    .collect()
            }
            None => BTreeSet::new(),
        };
        calls.insert(rest[open..close].to_owned(), arguments);
    }
    calls
}

fn native_commands() -> Commands {
    [
        include_str!("ai.rs"),
        include_str!("journal.rs"),
        include_str!("lifecycle.rs"),
        include_str!("practice.rs"),
        include_str!("preservation.rs"),
        include_str!("reading.rs"),
        include_str!("exploration.rs"),
        include_str!("goals.rs"),
        include_str!("semantic.rs"),
        include_str!("memories.rs"),
        include_str!("questions.rs"),
        include_str!("patterns.rs"),
        include_str!("topic_recall.rs"),
        include_str!("../practice_commands.rs"),
    ]
    .into_iter()
    .flat_map(|source| source.split(concat!("#[tauri::", "command]")).skip(1))
    .map(|segment| {
        let start = segment.find("fn ").unwrap() + 3;
        let open = start + segment[start..].find('(').unwrap();
        let close = open + segment[open..].find(')').unwrap();
        let arguments = segment[open + 1..close]
            .split(',')
            .filter_map(|parameter| parameter.split(':').next())
            .map(str::trim)
            .filter(|parameter| !parameter.is_empty() && *parameter != "app")
            .map(camel_case)
            .collect();
        (segment[start..open].trim().to_owned(), arguments)
    })
    .collect()
}

fn registered() -> BTreeSet<String> {
    let source = include_str!("../lib.rs");
    let start = source.find("generate_handler![").unwrap();
    let end = start + source[start..].find(']').unwrap();
    source[start..end]
        .split("commands::")
        .skip(1)
        .map(|item| {
            item.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
}

fn camel_case(name: &str) -> String {
    let mut words = name.split('_');
    let first = words.next().unwrap_or_default().to_owned();
    words.fold(first, |mut key, word| {
        let mut letters = word.chars();
        if let Some(initial) = letters.next() {
            key.extend(initial.to_uppercase());
            key.push_str(letters.as_str());
        }
        key
    })
}

#[test]
fn every_command_is_registered_and_called_with_its_argument_names() {
    let native = native_commands();
    assert!(native.contains_key("startup_status"));
    assert_eq!(registered(), native.keys().cloned().collect());
    assert_eq!(renderer_calls(), native);
}

#[test]
fn parameters_map_to_camel_case_keys() {
    assert_eq!(camel_case("passphrase"), "passphrase");
    assert_eq!(camel_case("without_safety_backup"), "withoutSafetyBackup");
}
