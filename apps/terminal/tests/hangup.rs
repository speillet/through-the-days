//! terminal-journal — Window closed without quitting: closing the terminal while writing saves
//! the pending text, ends `diary` and releases the data folder.
//!
//! Each test runs the development `diary` on a pseudo-terminal with a temporary data folder and
//! a synthetic journal, types, then closes the terminal before the autosave delay has passed.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use journal_core::Journal;
use journal_host::paths::{DATA_DIR_OVERRIDE, DataPaths};
use std::{
    fs::File,
    io::{self, ErrorKind, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::process::CommandExt,
    },
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};
use through_the_days_terminal::launch;

/// How long `diary` may take to draw, to answer a key, or to end after its terminal closed.
const PATIENCE: Duration = Duration::from_secs(20);

const ROWS: u16 = 30;
const COLUMNS: u16 = 100;

/// The controlling side of a pseudo-terminal of 100 × 30, read without blocking, and the
/// terminal side that `diary` uses.
fn pseudo_terminal() -> (File, OwnedFd) {
    let mut controller = -1;
    let mut terminal = -1;
    let mut size = libc::winsize {
        ws_row: ROWS,
        ws_col: COLUMNS,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: openpty only writes the two descriptors it opens, which are owned from here on.
    let opened = unsafe {
        libc::openpty(
            &raw mut controller,
            &raw mut terminal,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut size,
        )
    };
    assert_eq!(opened, 0, "openpty: {}", io::Error::last_os_error());
    // SAFETY: both descriptors were just opened and nothing else owns them.
    let (controller, terminal) = unsafe {
        (
            OwnedFd::from_raw_fd(controller),
            OwnedFd::from_raw_fd(terminal),
        )
    };
    // Neither descriptor may leak into diary: a controlling side it held itself would keep its
    // terminal open after the test closes it.
    for descriptor in [&controller, &terminal] {
        // SAFETY: fcntl on a descriptor owned here.
        let set = unsafe { libc::fcntl(descriptor.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
        assert_ne!(set, -1, "fcntl: {}", io::Error::last_os_error());
    }
    // SAFETY: as above.
    let flags = unsafe { libc::fcntl(controller.as_raw_fd(), libc::F_GETFL) };
    // SAFETY: as above.
    let set = unsafe {
        libc::fcntl(
            controller.as_raw_fd(),
            libc::F_SETFL,
            flags | libc::O_NONBLOCK,
        )
    };
    assert_ne!(set, -1, "fcntl: {}", io::Error::last_os_error());
    (File::from(controller), terminal)
}

/// Starts `diary` on `terminal`. As the leader of a new session controlled by that terminal,
/// it receives the hang-up signal when the terminal closes; otherwise it only finds the
/// terminal gone.
fn start(data: &DataPaths, terminal: OwnedFd, leader: bool) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_diary"));
    command
        .env(DATA_DIR_OVERRIDE, &data.data_dir)
        .env("TERM", "xterm-256color")
        .env_remove("NO_COLOR")
        .stdin(Stdio::from(terminal.try_clone().unwrap()))
        .stdout(Stdio::from(terminal.try_clone().unwrap()))
        .stderr(Stdio::from(terminal));
    if leader {
        // SAFETY: setsid and ioctl are async-signal-safe, as the child requires before exec.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(io::Error::last_os_error());
                }
                // TIOCSCTTY: make the terminal, now standard input, control the new session.
                if libc::ioctl(0, 0x2000_7461, 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    command.spawn().unwrap()
}

/// The rows of text a terminal shows after receiving `output`. Only what places text matters
/// here: characters, cursor positions and clearing; colours and modes are left out.
fn screen(output: &[u8]) -> String {
    let blank = || vec![vec![' '; usize::from(COLUMNS)]; usize::from(ROWS)];
    let mut rows = blank();
    let (mut row, mut column) = (0, 0);
    let text = String::from_utf8_lossy(output);
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character == '\x1b' {
            if characters.next() != Some('[') {
                continue;
            }
            let mut parameters = String::new();
            let end = characters.by_ref().find(|&character| {
                let end = ('\x40'..='\x7e').contains(&character);
                if !end {
                    parameters.push(character);
                }
                end
            });
            match end {
                Some('H') => {
                    let mut position = parameters
                        .split(';')
                        .map(|number| number.parse::<usize>().unwrap_or(1).max(1) - 1);
                    row = position.next().unwrap_or(0);
                    column = position.next().unwrap_or(0);
                }
                Some('J') if parameters == "2" => rows = blank(),
                _ => {}
            }
        } else if !character.is_control() {
            if let Some(cell) = rows.get_mut(row).and_then(|cells| cells.get_mut(column)) {
                *cell = character;
            }
            column += 1;
        }
    }
    rows.into_iter()
        .map(|cells| cells.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Reads what `diary` draws until the screen shows `expected`.
fn wait_for(controller: &mut File, output: &mut Vec<u8>, expected: &str) {
    let started = Instant::now();
    let mut chunk = [0; 4096];
    while !screen(output).contains(expected) {
        assert!(
            started.elapsed() < PATIENCE,
            "{expected:?} was never drawn; the terminal shows:\n{}",
            screen(output)
        );
        match controller.read(&mut chunk) {
            Ok(0) => panic!("the terminal closed before {expected:?} was drawn"),
            Ok(read) => output.extend_from_slice(&chunk[..read]),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("reading the terminal failed: {error}"),
        }
    }
}

fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if started.elapsed() > PATIENCE {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("diary kept running after its terminal closed");
        }
        thread::sleep(Duration::from_millis(20));
    }
}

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
