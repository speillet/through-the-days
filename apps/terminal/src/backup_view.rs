//! Drawing a backup under way: why it is made, the passphrase fields, the wait for macOS
//! Keychain, the backup being made, or why it failed. The passphrase itself is never drawn,
//! only one • per character; the backup folder is named by its last part, as the desktop
//! shows it.

use crate::{
    backup::{Backups, Flow, PassphraseField, Purpose, Stage},
    document,
    theme::Theme,
    view::caret_position,
};
use journal_core::Error;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

/// The desktop's words while macOS Keychain is asked for the remembered passphrase.
pub const KEYCHAIN_PENDING: &str = "Waiting for macOS Keychain: answer its prompt, which may be behind this window, to use your remembered backup passphrase.";
/// The desktop's request for a due backup's passphrase, said by diary.
pub const PASSPHRASE_DUE: &str = "A backup is due. Enter your backup passphrase so diary can make today’s encrypted backup before it closes.";
pub const PASSPHRASE_NOW: &str =
    "Enter your backup passphrase so diary can make an encrypted backup now.";
/// What happens to a passphrase typed in diary (O-013).
pub const SESSION_ONLY: &str =
    "diary uses it for this session only and never stores it in macOS Keychain or a file.";
/// The desktop's words while a backup is made, and why it takes a moment.
pub const BACKING_UP: &str = "Backing up your journal… It is encrypted, checked and registered in the backup folder, which takes a few seconds.";

const PASSPHRASE_LABEL: &str = "Backup passphrase";
const CONFIRMATION_LABEL: &str = "Confirm passphrase";
/// Columns a field's label takes, after its two-column marker.
const LABEL_WIDTH: usize = 20;

/// The header's title.
pub fn title(flow: &Flow) -> &'static str {
    match flow.purpose() {
        Purpose::Quit => "Today’s backup",
        Purpose::Now => "Back up now",
    }
}

/// The footer for the backup under way.
pub fn keys(flow: &Flow) -> &'static str {
    let quit = flow.purpose() == Purpose::Quit;
    match flow.stage() {
        Stage::Publishing { .. } => "Control-Q quit without waiting",
        Stage::Keychain(_) if quit => "Esc enter it instead · Control-Q quit without a backup",
        Stage::Keychain(_) => "Esc enter it instead · Control-Q quit",
        Stage::Passphrase(_) if quit => {
            "Enter next · Tab field · Esc back · Control-Q quit without a backup"
        }
        Stage::Passphrase(_) => "Enter next · Tab field · Esc back · Control-Q quit",
        Stage::Failed(Error::Passphrase) if quit => {
            "Enter type a passphrase · Esc back · Control-Q quit without a backup"
        }
        Stage::Failed(Error::Passphrase) => "Enter type a passphrase · Esc back · Control-Q quit",
        Stage::Failed(_) if quit => "Enter try again · Esc back · Control-Q quit without a backup",
        Stage::Failed(_) => "Enter try again · Esc back · Control-Q quit",
    }
}

/// The status row: the backup folder.
pub fn status_line(backups: &Backups, theme: &Theme) -> Line<'static> {
    match backups.folder_name() {
        Some(name) => Line::from(vec![
            Span::raw("Backup folder: "),
            Span::styled(crate::sanitize::inert(&name).into_owned(), theme.hint()),
        ]),
        None => Line::from(""),
    }
}

/// Draws the backup under way in `area`, with the terminal's cursor in the focused field.
pub fn draw(frame: &mut Frame, area: Rect, backups: &Backups, theme: &Theme) {
    let Some(flow) = backups.flow() else {
        return;
    };
    let width = area.width;
    let text = |text: &str, style: Style| document::text_lines(text, "", style, width, theme);
    let mut lines = Vec::new();
    let mut caret = None;
    match flow.stage() {
        Stage::Keychain(_) => lines.extend(text(KEYCHAIN_PENDING, Style::default())),
        Stage::Publishing { .. } => lines.extend(text(BACKING_UP, Style::default())),
        Stage::Failed(error) => {
            lines.push(Line::styled("Backup failed", theme.error()));
            lines.push(Line::from(""));
            lines.extend(text(
                &format!("{error} Earlier backups are not affected."),
                Style::default(),
            ));
        }
        Stage::Passphrase(form) => {
            let intro = match flow.purpose() {
                Purpose::Quit => PASSPHRASE_DUE,
                Purpose::Now => PASSPHRASE_NOW,
            };
            lines.extend(text(intro, Style::default()));
            if let Some(note) = form.note() {
                lines.push(Line::from(""));
                lines.extend(text(note, theme.error()));
            }
            lines.push(Line::from(""));
            let (passphrase, confirmation) = form.lengths();
            for (field, label, length) in [
                (PassphraseField::Passphrase, PASSPHRASE_LABEL, passphrase),
                (
                    PassphraseField::Confirmation,
                    CONFIRMATION_LABEL,
                    confirmation,
                ),
            ] {
                let focused = form.focus() == field;
                let room = usize::from(width).saturating_sub(2 + LABEL_WIDTH + 1);
                let shown = length.min(room);
                let label_style = if focused {
                    Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                } else {
                    Style::default().add_modifier(Modifier::BOLD)
                };
                if focused {
                    caret = Some((lines.len(), 2 + LABEL_WIDTH + shown));
                }
                lines.push(Line::from(vec![
                    Span::raw(if focused { "› " } else { "  " }),
                    Span::styled(format!("{label:<LABEL_WIDTH$}"), label_style),
                    Span::raw("•".repeat(shown)),
                ]));
                if let Some((wrong, message)) = form.problem()
                    && wrong == field
                {
                    lines.push(Line::styled(
                        format!("{}{message}", " ".repeat(2 + LABEL_WIDTH)),
                        theme.error(),
                    ));
                }
            }
            lines.push(Line::from(""));
            lines.extend(text(SESSION_ONLY, theme.hint()));
        }
    }
    frame.render_widget(Paragraph::new(lines), area);
    if let Some(position) = caret.and_then(|caret| caret_position(area, caret)) {
        frame.set_cursor_position(position);
    }
}
