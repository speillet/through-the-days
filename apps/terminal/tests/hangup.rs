//! terminal-journal — Window closed without quitting: closing the terminal while writing saves
//! the pending text, ends `diary` and releases the data folder.
//!
//! Each test runs the development `diary` on a pseudo-terminal with a temporary data folder and
//! a synthetic journal, types, then closes the terminal before the autosave delay has passed.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod pty;

use journal_core::Journal;
use journal_host::paths::DataPaths;
use pty::{pseudo_terminal, start, wait_for, wait_for_exit};
use std::{io::Write, process::ExitStatus};
use through_the_days_terminal::launch;

/// Opens the slot's editor, types `words`, closes the terminal as soon as they are drawn, and
/// returns how `diary` ended.
fn close_while_writing(data: &DataPaths, words: &str, leader: bool) -> ExitStatus {
    let (mut controller, terminal) = pseudo_terminal();
    let mut child = start(data, terminal, leader);
    let mut output = Vec::new();
    wait_for(&mut controller, &mut output, "Press Enter to write.");
    controller.write_all(b"\r").unwrap();
    wait_for(&mut controller, &mut output, "Write here.");
    controller.write_all(words.as_bytes()).unwrap();
    // Each key is drawn as it is handled, so the whole text on screen means all were handled.
    wait_for(&mut controller, &mut output, words);
    // Closing the only controlling descriptor closes the terminal, as closing its window does.
    drop(controller);
    wait_for_exit(&mut child)
}

/// A data folder holding an empty synthetic journal.
fn data_folder() -> (tempfile::TempDir, DataPaths) {
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().to_path_buf());
    drop(Journal::open(&paths.journal).unwrap());
    (directory, paths)
}

/// The saved writing of every entry, once the folder can be opened again.
fn saved_writing(paths: &DataPaths) -> Vec<String> {
    let session = match launch::open(paths) {
        Ok(session) => session,
        Err(refusal) => panic!("the data folder was not released: {refusal:?}"),
    };
    session
        .journal()
        .list()
        .unwrap()
        .into_iter()
        .map(|entry| entry.document.to_string())
        .collect()
}

#[test]
fn closing_the_window_while_writing_saves_the_text_and_releases_the_folder() {
    let (_directory, paths) = data_folder();
    let status = close_while_writing(&paths, "Typed just before the window closed", true);
    assert!(status.code().is_some(), "diary was killed: {status}");
    let writing = saved_writing(&paths);
    assert_eq!(writing.len(), 1, "{writing:?}");
    assert!(
        writing[0].contains("Typed just before the window closed"),
        "{writing:?}"
    );
}

#[test]
fn a_terminal_that_goes_away_without_a_hang_up_signal_still_saves_the_text() {
    let (_directory, paths) = data_folder();
    let status = close_while_writing(&paths, "Typed while the terminal went away", false);
    assert!(status.code().is_some(), "diary was killed: {status}");
    let writing = saved_writing(&paths);
    assert_eq!(writing.len(), 1, "{writing:?}");
    assert!(
        writing[0].contains("Typed while the terminal went away"),
        "{writing:?}"
    );
}
