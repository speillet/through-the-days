//! A pseudo-terminal that runs the development `diary` binary on a temporary data folder, for
//! the tests that drive it as a person would.

#![allow(dead_code, reason = "each test file uses the helpers it needs")]

use journal_host::paths::{DATA_DIR_OVERRIDE, DataPaths};
use std::{
    fs::File,
    io::{self, ErrorKind, Read},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::process::CommandExt,
    },
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

/// How long `diary` may take to draw, to answer a key, or to end after its terminal closed.
pub const PATIENCE: Duration = Duration::from_secs(20);

pub const ROWS: u16 = 30;
pub const COLUMNS: u16 = 100;

/// The controlling side of a pseudo-terminal of 100 × 30, read without blocking, and the
/// terminal side that `diary` uses.
pub fn pseudo_terminal() -> (File, OwnedFd) {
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
pub fn start(data: &DataPaths, terminal: OwnedFd, leader: bool) -> Child {
    start_with(data, terminal, leader, &[])
}

/// [`start`], with these environment variables set too, such as `NO_COLOR`.
pub fn start_with(
    data: &DataPaths,
    terminal: OwnedFd,
    leader: bool,
    variables: &[(&str, &str)],
) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_diary"));
    command
        .env(DATA_DIR_OVERRIDE, &data.data_dir)
        .env("TERM", "xterm-256color")
        .env_remove("NO_COLOR")
        .envs(variables.iter().copied())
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
pub fn screen(output: &[u8]) -> String {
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
pub fn wait_for(controller: &mut File, output: &mut Vec<u8>, expected: &str) {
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

pub fn wait_for_exit(child: &mut Child) -> ExitStatus {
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

/// Waits for `diary` to end while reading everything it draws and prints into `output`, so it
/// never blocks writing to a full terminal, then reads what is left once it has ended.
pub fn wait_for_exit_reading(
    child: &mut Child,
    controller: &mut File,
    output: &mut Vec<u8>,
) -> ExitStatus {
    let started = Instant::now();
    let mut chunk = [0; 4096];
    let mut drain = |output: &mut Vec<u8>| loop {
        match controller.read(&mut chunk) {
            Ok(read) if read > 0 => output.extend_from_slice(&chunk[..read]),
            // Nothing more for now, or the terminal closed with diary.
            _ => break,
        }
    };
    loop {
        drain(output);
        if let Some(status) = child.try_wait().unwrap() {
            drain(output);
            return status;
        }
        if started.elapsed() > PATIENCE {
            child.kill().unwrap();
            drain(output);
            child.wait().unwrap();
            panic!(
                "diary kept running; the terminal shows:\n{}",
                screen(output)
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Changes the terminal's size, as resizing its window does; the kernel tells the session's
/// foreground process with SIGWINCH.
pub fn resize(controller: &File, rows: u16, columns: u16) {
    let size = libc::winsize {
        ws_row: rows,
        ws_col: columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCSWINSZ reads the size given on a descriptor owned by the caller.
    let set = unsafe { libc::ioctl(controller.as_raw_fd(), libc::TIOCSWINSZ, &raw const size) };
    assert_ne!(set, -1, "TIOCSWINSZ: {}", io::Error::last_os_error());
}

/// Writes `bytes` to diary, reading what it draws meanwhile into `output`, so neither side
/// waits on a full terminal.
pub fn write_reading(controller: &mut File, bytes: &[u8], output: &mut Vec<u8>) {
    use std::io::Write;
    let started = Instant::now();
    let mut chunk = [0; 4096];
    let mut written = 0;
    while written < bytes.len() {
        assert!(
            started.elapsed() < PATIENCE,
            "diary stopped reading its input"
        );
        match controller.write(&bytes[written..]) {
            Ok(count) => written += count,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(error) => panic!("writing to the terminal failed: {error}"),
        }
        match controller.read(&mut chunk) {
            Ok(read) => output.extend_from_slice(&chunk[..read]),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => panic!("reading the terminal failed: {error}"),
        }
    }
}
