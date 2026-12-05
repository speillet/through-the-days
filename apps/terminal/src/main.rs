//! `diary`: the Through the Days journal in a terminal window.
//!
//! Only `--help` and `--version` are accepted on the command line, so journal text never lands
//! in shell history. Without an interactive terminal, `diary` refuses before it looks at the
//! journal; otherwise it opens the journal through `launch` and shows it until the person quits.

use journal_host::paths::{DATA_DIR_OVERRIDE, DataPaths, platform_data_dir, resolve_data_dir};
use std::{env, io::IsTerminal, process::ExitCode};
use through_the_days_terminal::{
    launch::{self, Refusal},
    report, terminal,
};

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    match arguments.as_slice() {
        [] => {}
        [only] if only == "--help" || only == "-h" => {
            report::help();
            return ExitCode::SUCCESS;
        }
        [only] if only == "--version" || only == "-V" => {
            report::version();
            return ExitCode::SUCCESS;
        }
        _ => {
            report::usage_error();
            return ExitCode::from(2);
        }
    }
    if !interactive() {
        return refuse(Refusal::NotInteractive);
    }
    let Some(folder) = resolve_data_dir(env::var_os(DATA_DIR_OVERRIDE), platform_data_dir) else {
        return refuse(Refusal::NoDataFolder);
    };
    let session = match launch::open(&DataPaths::new(folder)) {
        Ok(session) => session,
        Err(refusal) => return refuse(refusal),
    };
    match terminal::run(session) {
        Ok(backup) => {
            report::closed();
            if let Some(message) = backup.and_then(|note| note.message()) {
                report::backup(&message);
            }
            ExitCode::SUCCESS
        }
        Err(_) => {
            report::terminal_failure();
            ExitCode::from(3)
        }
    }
}

fn refuse(refusal: Refusal) -> ExitCode {
    report::refusal(refusal);
    ExitCode::from(1)
}

/// Both standard input and output are a terminal that can draw a full-screen view.
fn interactive() -> bool {
    std::io::stdin().is_terminal()
        && std::io::stdout().is_terminal()
        && env::var_os("TERM").is_none_or(|term| term != "dumb")
}
