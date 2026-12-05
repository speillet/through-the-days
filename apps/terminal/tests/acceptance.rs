//! The automated part of the terminal journal's acceptance (task 8.1 of add-terminal-journal):
//! the real development `diary` on a pseudo-terminal, with temporary data folders and synthetic
//! journals. Covered here: Terminal display and input (small window and resizing, `NO_COLOR`,
//! accents, joined emoji, committed Japanese text and a long paste) and Exclusive ownership at
//! launch (refusal in both directions). The parts a person must check, such as the terminal
//! apps themselves, dead keys and input methods as typed, Keychain dialogs, SSH and VoiceOver,
//! are in docs/terminal-acceptance.md.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod pty;

use journal_core::{Journal, document_text};
use journal_host::{ownership::lock_data_folder, paths::DataPaths};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

/// A data folder holding an empty synthetic journal.
fn data_folder() -> (tempfile::TempDir, DataPaths) {
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().to_path_buf());
    drop(Journal::open(&paths.journal).unwrap());
    (directory, paths)
}

/// The writing of every entry, once diary has released the folder.
fn saved_writing(paths: &DataPaths) -> Vec<String> {
    Journal::open(&paths.journal)
        .unwrap()
        .list()
        .unwrap()
        .iter()
        .map(|entry| document_text(&entry.document))
        .collect()
}

/// Every file of `folder` and its bytes.
fn snapshot(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .map(|item| {
            let path = item.unwrap().path();
            let bytes = if path.is_file() {
                fs::read(&path).unwrap()
            } else {
                Vec::new()
            };
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                bytes,
            )
        })
        .collect()
}

/// Quits with Control-Q and waits for diary to end, reading what it prints.
fn quit(child: &mut std::process::Child, controller: &mut fs::File, output: &mut Vec<u8>) {
    controller.write_all(b"\x11").unwrap();
    let status = pty::wait_for_exit_reading(child, controller, output);
    assert!(status.success(), "{status}");
}

/// terminal-journal — Terminal display and input / Small window: below 80×24 diary asks for a
/// larger window and shows no journal text, keeps the text being typed, and goes on once the
/// window is enlarged again.
#[test]
fn a_window_made_too_small_and_enlarged_again_keeps_the_text_being_typed() {
    let (_directory, paths) = data_folder();
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
    controller.write_all(b"\r").unwrap();
    pty::wait_for(&mut controller, &mut output, "Write here.");
    controller.write_all("Pending words".as_bytes()).unwrap();
    pty::wait_for(&mut controller, &mut output, "Pending words");
    let drawn = output.len();
    pty::resize(&controller, 24, 79);
    pty::wait_for(&mut controller, &mut output, "Enlarge this window");
    let small = pty::screen(&output[drawn..]);
    assert!(!small.contains("Pending words"), "{small}");
    let drawn = output.len();
    pty::resize(&controller, 30, 100);
    let mut enlarged = Vec::new();
    pty::wait_for(&mut controller, &mut enlarged, "Pending words");
    output.extend_from_slice(&enlarged);
    assert!(pty::screen(&output[drawn..]).contains("Writing"));
    controller.write_all(b" kept\x1b").unwrap();
    pty::wait_for(&mut controller, &mut output, "Saved");
    quit(&mut child, &mut controller, &mut output);
    assert_eq!(saved_writing(&paths), ["Pending words kept"]);
}

/// The colour parameters of every SGR sequence in `output`: foreground and background
/// colours, but not the terminal's default colours (39 and 49).
fn colours(output: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(output);
    let mut found = Vec::new();
    for sequence in text.split("\x1b[").skip(1) {
        let Some(end) = sequence.find(|character: char| ('\x40'..='\x7e').contains(&character))
        else {
            continue;
        };
        if !sequence[end..].starts_with('m') {
            continue;
        }
        for parameter in sequence[..end].split(';') {
            if let Ok(number) = parameter.parse::<u16>()
                && matches!(number, 30..=38 | 40..=48 | 90..=97 | 100..=107)
            {
                found.push(parameter.to_owned());
            }
        }
    }
    found
}

/// terminal-journal — Terminal display and input / No colour: with `NO_COLOR` set, diary
/// draws no colour at all, and the selected slot is still marked, in reverse video.
#[test]
fn no_color_draws_no_colour_and_keeps_the_marks() {
    for (no_color, coloured) in [(None, true), (Some("1"), false)] {
        let (_directory, paths) = data_folder();
        let (mut controller, terminal) = pty::pseudo_terminal();
        let variables: Vec<(&str, &str)> = no_color
            .map(|value| ("NO_COLOR", value))
            .into_iter()
            .collect();
        let mut child = pty::start_with(&paths, terminal, true, &variables);
        let mut output = Vec::new();
        pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
        // Open the check-in too, whose choices are marked.
        controller.write_all(b"i7").unwrap();
        pty::wait_for(&mut controller, &mut output, "Selected: 7");
        assert_eq!(
            !colours(&output).is_empty(),
            coloured,
            "{:?}",
            colours(&output)
        );
        let text = String::from_utf8_lossy(&output);
        assert!(
            text.contains("\x1b[7m") || text.contains(";7m") || text.contains("[7;"),
            "reverse video marks the selection"
        );
        controller.write_all(b"\x1b").unwrap();
        pty::wait_for(&mut controller, &mut output, "Saved");
        quit(&mut child, &mut controller, &mut output);
    }
}

/// terminal-journal — Terminal display and input / Accents and emoji, and Terminal front end
/// for the same journal / Journal text in another language: accented letters, a joined emoji
/// and Japanese text as an input method commits it are saved exactly as typed.
#[test]
fn accents_joined_emoji_and_committed_japanese_are_saved_exactly() {
    let typed = "Une journée à la mer, ça va. Été 👩\u{200d}💻 公園を散歩した。";
    let (_directory, paths) = data_folder();
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
    controller.write_all(b"\r").unwrap();
    pty::wait_for(&mut controller, &mut output, "Write here.");
    controller.write_all(typed.as_bytes()).unwrap();
    pty::wait_for(&mut controller, &mut output, "ça va. Été");
    controller.write_all(b"\x1b").unwrap();
    pty::wait_for(&mut controller, &mut output, "Saved");
    quit(&mut child, &mut controller, &mut output);
    assert_eq!(saved_writing(&paths), [typed]);
}

/// terminal-journal — Terminal display and input / Accents and emoji: a long paste of 1,500
/// lines arrives whole, through bracketed paste, and is saved as pasted.
#[test]
fn a_long_paste_arrives_whole_and_is_saved_as_pasted() {
    let pasted = (1..=1500)
        .map(|number| format!("Line {number}: quiet words about a long and ordinary day"))
        .collect::<Vec<_>>()
        .join("\n");
    let (_directory, paths) = data_folder();
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
    controller.write_all(b"\r").unwrap();
    pty::wait_for(&mut controller, &mut output, "Write here.");
    let mut paste = b"\x1b[200~".to_vec();
    paste.extend_from_slice(pasted.as_bytes());
    paste.extend_from_slice(b"\x1b[201~");
    pty::write_reading(&mut controller, &paste, &mut output);
    // The editor follows the caret to the last line.
    pty::wait_for(&mut controller, &mut output, "Line 1500: quiet words");
    controller.write_all(b"\x1b").unwrap();
    pty::wait_for(&mut controller, &mut output, "Saved");
    quit(&mut child, &mut controller, &mut output);
    assert_eq!(saved_writing(&paths), [pasted]);
}

/// terminal-journal — Exclusive ownership at launch / Desktop app is open, and desktop-shell
/// One running copy, in both directions with separate processes: diary refuses a folder
/// another program holds and changes nothing; while diary holds it, another program cannot
/// claim it, until diary has quit.
#[test]
fn diary_and_another_program_refuse_each_others_folder() {
    let (_directory, paths) = data_folder();
    // Another program, such as Through the Days, holds the folder.
    let other = lock_data_folder(&paths.data_dir).unwrap();
    let before = snapshot(&paths.data_dir);
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    let status = pty::wait_for_exit_reading(&mut child, &mut controller, &mut output);
    assert_eq!(status.code(), Some(1));
    let printed = String::from_utf8_lossy(&output);
    assert!(
        printed.contains(
            "Your journal is already open in Through the Days or diary. Quit the other program, then run diary again."
        ),
        "{printed:?}"
    );
    assert_eq!(snapshot(&paths.data_dir), before);
    drop(other);

    // diary holds the folder: another program is refused until diary has quit.
    let (mut controller, terminal) = pty::pseudo_terminal();
    let mut child = pty::start(&paths, terminal, true);
    let mut output = Vec::new();
    pty::wait_for(&mut controller, &mut output, "Press Enter to write.");
    let refused = lock_data_folder(&paths.data_dir).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::WouldBlock);
    quit(&mut child, &mut controller, &mut output);
    assert!(lock_data_folder(&paths.data_dir).is_ok());
}
