//! Everything `diary` prints outside its full-screen view. None of it is journal content: only
//! refusals, help, the version and fixed status lines.
//!
//! A line that cannot be printed, for example because the terminal window has closed, is
//! dropped rather than stopping diary.

use crate::launch::Refusal;
use std::io::{self, Write};

fn out(line: std::fmt::Arguments<'_>) {
    let _ = writeln!(io::stdout(), "{line}");
}

fn err(line: std::fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}

const HELP: &str = "\
diary: your Through the Days journal in the terminal.

Usage: diary [--help | --version]

diary opens the same journal as the Through the Days app while the app is closed. ←/→
change the day, t returns to today, Tab switches between Morning and Evening, ↑/↓ scroll,
? lists the keys and q quits. Enter writes in the slot shown, in light Markdown, and i
opens its check-in; what you type is saved after a short pause, and Escape saves it and
returns to reading. r rereads the journal: recent entries, the month calendar, search
and the week with its notes. b backs up now, and quitting with q makes today's backup
when it is due, in the folder chosen in Through the Days.";

const DEVELOPMENT_NOTE: &str = "\
This is a development build: it reads TTD_DATA_DIR, or the com.throughthedays.app.dev
folder, never the installed app's journal.";

pub fn help() {
    out(format_args!("{HELP}"));
    if cfg!(debug_assertions) {
        out(format_args!("\n{DEVELOPMENT_NOTE}"));
    }
}

pub fn version() {
    out(format_args!("diary {}", env!("CARGO_PKG_VERSION")));
}

/// Anything on the command line other than `--help` or `--version`.
pub fn usage_error() {
    err(format_args!(
        "diary accepts only --help or --version. Write in diary itself, never on the command line."
    ));
}

pub fn refusal(refusal: Refusal) {
    err(format_args!("{}", refusal.message()));
}

/// Printed after the session ended normally.
pub fn closed() {
    out(format_args!("diary closed your journal."));
}

/// What happened to today's backup, printed after the session ended with a key. It names no
/// folder and quotes no journal text or passphrase (`backup::BackupNote::message`).
pub fn backup(message: &str) {
    out(format_args!("{message}"));
}

/// The terminal could not be prepared or drawn on, or went away during the session.
pub fn terminal_failure() {
    err(format_args!(
        "diary could not use this terminal window and closed your journal. Writing not saved yet was saved if possible."
    ));
}

/// A panic, reported without its message, which could quote journal text. diary then saves
/// pending writing if it can before closing the journal.
pub fn unexpected_failure(location: Option<&str>) {
    match location {
        Some(location) => err(format_args!(
            "diary stopped unexpectedly ({location}). Writing not saved yet is saved if possible, and no journal text is shown here."
        )),
        None => err(format_args!(
            "diary stopped unexpectedly. Writing not saved yet is saved if possible, and no journal text is shown here."
        )),
    }
}
