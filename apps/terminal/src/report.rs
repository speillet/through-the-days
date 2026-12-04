//! Everything `diary` prints outside its full-screen view. None of it is journal content: only
//! refusals, help, the version and fixed status lines.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use crate::launch::Refusal;

const HELP: &str = "\
diary: your Through the Days journal in the terminal.

Usage: diary [--help | --version]

diary opens the same journal as the Through the Days app while the app is closed. This
version reads your entries: ←/→ change the day, t returns to today, Tab switches between
Morning and Evening, ↑/↓ scroll, ? lists the keys and q quits.";

const DEVELOPMENT_NOTE: &str = "\
This is a development build: it reads TTD_DATA_DIR, or the com.throughthedays.app.dev
folder, never the installed app's journal.";

pub fn help() {
    println!("{HELP}");
    if cfg!(debug_assertions) {
        println!("\n{DEVELOPMENT_NOTE}");
    }
}

pub fn version() {
    println!("diary {}", env!("CARGO_PKG_VERSION"));
}

/// Anything on the command line other than `--help` or `--version`.
pub fn usage_error() {
    eprintln!(
        "diary accepts only --help or --version. Write in diary itself, never on the command line."
    );
}

pub fn refusal(refusal: Refusal) {
    eprintln!("{}", refusal.message());
}

/// Printed after the session ended normally.
pub fn closed() {
    println!("diary closed your journal.");
}

/// The terminal could not be prepared or drawn on.
pub fn terminal_failure() {
    eprintln!("diary could not use this terminal window. Your journal was not changed.");
}

/// A panic, reported without its message, which could quote journal text.
pub fn unexpected_failure(location: Option<&str>) {
    match location {
        Some(location) => eprintln!(
            "diary stopped unexpectedly ({location}). Your journal was not changed, and no journal text is shown here."
        ),
        None => eprintln!(
            "diary stopped unexpectedly. Your journal was not changed, and no journal text is shown here."
        ),
    }
}
