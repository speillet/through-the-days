//! The terminal session: the alternate screen, raw keys and pastes, and a clean exit.
//!
//! Journal text is drawn only on the alternate screen, so the terminal's normal screen and its
//! scrollback never receive it: quitting returns the window to what it showed before. The
//! screen is restored on every exit path: quit, a termination or hang-up signal, a terminal that
//! went away, an error, or a panic. Except after quitting with a key, which saves on its own,
//! diary first saves pending writing when it can. The journal closes, and the data folder's
//! ownership is released, only after that. A paste arrives whole, as bracketed paste, so its
//! line breaks do not act as keys.
//!
//! Terminal events are read on their own thread. After a terminal hangs up, for example when
//! its window closes, crossterm can keep rereading it without ever returning; the loop that
//! saves and exits therefore never waits inside crossterm, only on a channel with a timeout.

use crate::{
    app::{App, Control},
    backup::{BackupNote, Backups, PASSPHRASE_ITEM},
    launch::Session,
    report,
    theme::Theme,
    view,
};
use chrono::Utc;
use journal_host::keychain::platform_store;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        cursor::{Hide, Show},
        event::{self, DisableBracketedPaste, EnableBracketedPaste, Event},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::{
    io::{self, Stdout, Write, stdout},
    panic::{self, AssertUnwindSafe},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

/// How long the session waits for a key before checking signals and the date again.
const POLL: Duration = Duration::from_millis(250);

/// How the session loop ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ending {
    /// The person quit with a key, after their writing was saved or they chose to leave it.
    Quit,
    /// A termination, hang-up or interrupt signal arrived.
    Signal,
}

/// Shows the journal until the person quits, and returns what to say about backups when
/// they quit with a key. Any other ending makes no backup.
pub fn run(session: Session) -> io::Result<Option<BackupNote>> {
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGHUP,
        signal_hook::consts::SIGINT,
    ] {
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }
    install_panic_hook();
    let theme = Theme::from_environment();
    let backups = Backups::new(
        session.backup_plan().cloned(),
        session.plan_path().to_path_buf(),
        Some(Arc::from(platform_store(PASSPHRASE_ITEM))),
    );
    let mut app = App::new(
        session.preferences(),
        session.preferences_unreadable(),
        Utc::now(),
    )
    .with_backups(backups);
    app.load(session.journal());
    let mut screen = Screen::enter()?;
    let events = read_events()?;
    // A panic has already restored the terminal and reported itself through the hook; catching
    // it here lets the writing be saved before the journal closes.
    let ended = panic::catch_unwind(AssertUnwindSafe(|| {
        session_loop(&mut screen, &mut app, &session, &theme, &stop, &events)
    }));
    if !matches!(ended, Ok(Ok(Ending::Quit))) {
        // A signal, a terminal that went away or a failure ends the session: pending writing is
        // saved when possible. Quitting with a key already saved it, or the person chose to
        // leave without it.
        app.flush(session.journal());
    }
    // The screen is restored before the journal closes and the folder is released. The event
    // thread may still be reading a terminal that hung up; it ends with the process.
    drop(screen);
    drop(session);
    match ended {
        Ok(Ok(Ending::Quit)) => Ok(app.closing().cloned()),
        Ok(Ok(Ending::Signal)) => Ok(None),
        Ok(Err(error)) => Err(error),
        Err(payload) => panic::resume_unwind(payload),
    }
}

/// Draws and handles events until the person quits or a signal arrives. Drawing or reading
/// fails when the terminal goes away, for example when its window closes.
fn session_loop(
    screen: &mut Screen,
    app: &mut App,
    session: &Session,
    theme: &Theme,
    stop: &AtomicBool,
    events: &Receiver<io::Result<Event>>,
) -> io::Result<Ending> {
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(Ending::Signal);
        }
        let mut max_scroll = 0;
        screen.terminal.draw(|frame| {
            max_scroll = view::draw(frame, app, theme);
        })?;
        app.set_max_scroll(max_scroll);
        match events.recv_timeout(POLL) {
            Ok(Ok(Event::Key(key))) => match app.handle(key, Utc::now(), session.journal()) {
                Control::Quit => return Ok(Ending::Quit),
                Control::Redraw => screen.terminal.clear()?,
                Control::Continue => {}
            },
            Ok(Ok(Event::Paste(text))) => app.paste(&text, Utc::now()),
            Ok(Ok(_)) | Err(RecvTimeoutError::Timeout) => {}
            Ok(Err(error)) => return Err(error),
            Err(RecvTimeoutError::Disconnected) => {
                return Err(io::Error::other("terminal events stopped"));
            }
        }
        // A backup made as diary quits ends the session once it is done.
        if app.tick(Utc::now(), session.preferences(), session.journal()) == Control::Quit {
            return Ok(Ending::Quit);
        }
    }
}

/// Reads terminal events on a thread of their own and passes them on, until reading fails or
/// the session no longer listens.
fn read_events() -> io::Result<Receiver<io::Result<Event>>> {
    let (sender, events) = mpsc::channel();
    thread::Builder::new()
        .name("terminal events".into())
        .spawn(move || {
            loop {
                let event = event::read();
                let failed = event.is_err();
                if sender.send(event).is_err() || failed {
                    break;
                }
            }
        })?;
    Ok(events)
}

/// The alternate screen in raw mode, restored when dropped.
struct Screen {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl Screen {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let entered = enter_screen(&mut stdout())
            .and_then(|()| Terminal::new(CrosstermBackend::new(stdout())));
        match entered {
            Ok(terminal) => Ok(Self { terminal }),
            Err(error) => {
                restore();
                Err(error)
            }
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        restore();
    }
}

/// Switches `out` to the alternate screen, hides the cursor and asks for pastes as one event.
pub fn enter_screen(out: &mut impl Write) -> io::Result<()> {
    execute!(out, EnterAlternateScreen, Hide, EnableBracketedPaste)
}

/// Ends bracketed paste, shows the cursor and returns `out` to its normal screen.
pub fn leave_screen(out: &mut impl Write) -> io::Result<()> {
    execute!(out, DisableBracketedPaste, Show, LeaveAlternateScreen)
}

/// Returns the terminal to normal use. Safe to call more than once.
pub fn restore() {
    let _ = leave_screen(&mut stdout());
    let _ = disable_raw_mode();
}

/// A panic restores the terminal and reports only where it happened: a panic message can quote
/// the text being drawn.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        restore();
        let location = info
            .location()
            .map(|location| format!("{}:{}", location.file(), location.line()));
        report::unexpected_failure(location.as_deref());
    }));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{enter_screen, leave_screen};

    /// terminal-journal — Terminal privacy / Quit leaves no journal text behind: everything is
    /// drawn on the alternate screen, which quitting leaves.
    #[test]
    fn the_session_draws_on_the_alternate_screen_and_leaves_it() {
        let mut entered = Vec::new();
        enter_screen(&mut entered).unwrap();
        assert_eq!(entered, b"\x1b[?1049h\x1b[?25l\x1b[?2004h");
        let mut left = Vec::new();
        leave_screen(&mut left).unwrap();
        assert_eq!(left, b"\x1b[?2004l\x1b[?25h\x1b[?1049l");
    }
}
