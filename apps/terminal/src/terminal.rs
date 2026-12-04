//! The terminal session: the alternate screen, raw keys, and a clean exit.
//!
//! Journal text is drawn only on the alternate screen, so the terminal's normal screen and its
//! scrollback never receive it: quitting returns the window to what it showed before. The
//! screen is restored on every exit path: quit, an error, a panic, or a termination or hang-up
//! signal. The journal closes, and the data folder's ownership is released, only after that.

use crate::{
    app::{App, Control},
    launch::Session,
    report,
    theme::Theme,
    view,
};
use chrono::Utc;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        cursor::{Hide, Show},
        event::{self, Event},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::{
    io::{self, Stdout, Write, stdout},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// How long the session waits for a key before checking signals and the date again.
const POLL: Duration = Duration::from_millis(250);

/// Shows the journal until the person quits.
pub fn run(session: Session) -> io::Result<()> {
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
    let mut app = App::new(
        session.preferences(),
        session.preferences_unreadable(),
        Utc::now(),
    );
    app.load(session.journal());
    let mut screen = Screen::enter()?;
    while !stop.load(Ordering::Relaxed) {
        let mut max_scroll = 0;
        screen.terminal.draw(|frame| {
            max_scroll = view::draw(frame, &app, &theme);
        })?;
        app.set_max_scroll(max_scroll);
        if event::poll(POLL)?
            && let Event::Key(key) = event::read()?
            && app.handle(key, session.journal()) == Control::Quit
        {
            break;
        }
        app.tick(Utc::now(), session.preferences(), session.journal());
    }
    // The screen is restored before the journal closes and the folder is released.
    drop(screen);
    drop(session);
    Ok(())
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

/// Switches `out` to the alternate screen and hides the cursor.
pub fn enter_screen(out: &mut impl Write) -> io::Result<()> {
    execute!(out, EnterAlternateScreen, Hide)
}

/// Shows the cursor and returns `out` to its normal screen.
pub fn leave_screen(out: &mut impl Write) -> io::Result<()> {
    execute!(out, Show, LeaveAlternateScreen)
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
        assert_eq!(entered, b"\x1b[?1049h\x1b[?25l");
        let mut left = Vec::new();
        leave_screen(&mut left).unwrap();
        assert_eq!(left, b"\x1b[?25h\x1b[?1049l");
    }
}
