//! Styles that work in light and dark terminal themes.
//!
//! Only the terminal's own sixteen colours and its default colours are used, so the person's
//! colour scheme decides how they look. Colour never carries meaning alone: selection, focus
//! and errors also use text, bold, underline or reverse video. With `NO_COLOR` set to a
//! non-empty value, no colour is used at all.

use ratatui::style::{Color, Modifier, Style};

/// How the interface is styled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Whether colours may be used.
    pub color: bool,
}

impl Theme {
    /// The theme for this terminal, following the `NO_COLOR` convention.
    pub fn from_environment() -> Self {
        Self::for_no_color(std::env::var_os("NO_COLOR"))
    }

    /// The theme for a `NO_COLOR` value: any non-empty value turns colour off.
    pub fn for_no_color(no_color: Option<std::ffi::OsString>) -> Self {
        Self {
            color: no_color.is_none_or(|value| value.is_empty()),
        }
    }

    /// The app's name and the date being read.
    pub fn heading(&self) -> Style {
        self.colored(Color::Cyan).add_modifier(Modifier::BOLD)
    }

    /// The selected slot.
    pub fn selected(&self) -> Style {
        self.colored(Color::Cyan)
            .add_modifier(Modifier::BOLD | Modifier::REVERSED)
    }

    /// Markers, rules and indentation in front of the writing.
    pub fn muted(&self) -> Style {
        Style::default()
    }

    /// Code in the writing.
    pub fn code(&self) -> Style {
        self.colored(Color::Yellow)
    }

    /// A refusal or a failure to read.
    pub fn error(&self) -> Style {
        self.colored(Color::Red).add_modifier(Modifier::BOLD)
    }

    /// Key hints and other secondary text.
    pub fn hint(&self) -> Style {
        Style::default().add_modifier(Modifier::ITALIC)
    }

    fn colored(&self, color: Color) -> Style {
        if self.color {
            Style::default().fg(color)
        } else {
            Style::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Theme;
    use ratatui::style::Modifier;

    /// terminal-journal — Terminal display and input / No colour.
    #[test]
    fn no_color_turns_every_colour_off_but_keeps_text_styles() {
        assert!(Theme::for_no_color(None).color);
        assert!(Theme::for_no_color(Some("".into())).color);
        let plain = Theme::for_no_color(Some("1".into()));
        assert!(!plain.color);
        for style in [
            plain.heading(),
            plain.selected(),
            plain.code(),
            plain.error(),
        ] {
            assert_eq!(style.fg, None);
            assert_eq!(style.bg, None);
        }
        assert!(plain.selected().add_modifier.contains(Modifier::REVERSED));
        assert!(plain.error().add_modifier.contains(Modifier::BOLD));
    }
}
