//! The `diary` binary itself: its command line and its refusal without an interactive terminal.
//! Tests run a development build, so `TTD_DATA_DIR` points it at a temporary folder.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use journal_core::Journal;
use journal_host::paths::{DATA_DIR_OVERRIDE, DataPaths};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::{Command, Output, Stdio},
};
use through_the_days_terminal::launch::Refusal;

fn diary(data: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_diary"))
        .args(arguments)
        .env(DATA_DIR_OVERRIDE, data)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn snapshot(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .map(Result::unwrap)
        .map(|entry| {
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
            )
        })
        .collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn help_and_version_need_no_journal() {
    let directory = tempfile::tempdir().unwrap();
    let data = directory.path().join("data");
    let version = diary(&data, &["--version"]);
    assert!(version.status.success());
    assert_eq!(text(&version.stdout), "diary 0.1.0\n");
    let help = diary(&data, &["--help"]);
    assert!(help.status.success());
    assert!(text(&help.stdout).contains("Usage: diary [--help | --version]"));
    assert!(text(&help.stdout).contains("com.throughthedays.app.dev"));
    assert!(!data.exists());
}

/// terminal-journal — Terminal privacy / Command-line text.
#[test]
fn any_other_argument_is_refused_before_the_data_folder_is_used() {
    let directory = tempfile::tempdir().unwrap();
    let data = directory.path().join("data");
    let refused = diary(&data, &["Dear diary, a synthetic sentence."]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(refused.stdout.is_empty());
    assert!(text(&refused.stderr).contains("only --help or --version"));
    assert!(!text(&refused.stderr).contains("Dear diary"));
    assert!(!data.exists());
}

/// terminal-journal — Refusal instead of repair / Not an interactive terminal.
#[test]
fn without_an_interactive_terminal_it_refuses_before_reading_the_journal() {
    let directory = tempfile::tempdir().unwrap();
    let paths = DataPaths::new(directory.path().to_path_buf());
    drop(Journal::open(&paths.journal).unwrap());
    let before = snapshot(directory.path());
    let refused = diary(directory.path(), &[]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(refused.stdout.is_empty());
    assert_eq!(
        text(&refused.stderr),
        format!("{}\n", Refusal::NotInteractive.message())
    );
    assert_eq!(snapshot(directory.path()), before);
}
