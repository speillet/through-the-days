//! Saved text shown on the terminal must never act on it.
//!
//! A terminal interprets control characters: an escape character in a journal entry could
//! move the cursor, change the window title or write to the clipboard. Every control character
//! is therefore shown as an inert placeholder: the Unicode control pictures for the C0 range
//! and DEL, and the replacement character for the C1 range. A tab becomes spaces.

use std::borrow::Cow;

/// Spaces that stand for a tab in saved text.
const TAB: &str = "    ";

/// `text` with every control character replaced by an inert placeholder.
pub fn inert(text: &str) -> Cow<'_, str> {
    if !text.chars().any(char::is_control) {
        return Cow::Borrowed(text);
    }
    let mut shown = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\t' => shown.push_str(TAB),
            // The control pictures U+2400–U+241F name C0 characters; U+2421 names DEL.
            '\u{0}'..='\u{1f}' => {
                shown.push(char::from_u32(0x2400 + u32::from(character)).unwrap_or('\u{fffd}'));
            }
            '\u{7f}' => shown.push('\u{2421}'),
            character if character.is_control() => shown.push('\u{fffd}'),
            character => shown.push(character),
        }
    }
    Cow::Owned(shown)
}

#[cfg(test)]
mod tests {
    use super::inert;

    #[test]
    fn ordinary_text_is_shown_as_saved() {
        let text = "Une journée paisible 🌿 — 平和な一日";
        assert_eq!(inert(text), text);
    }

    /// terminal-journal — Terminal privacy / Control characters in saved text.
    #[test]
    fn control_characters_become_inert_placeholders() {
        assert_eq!(inert("a\u{1b}]52;c;secret\u{7}b"), "a␛]52;c;secret␇b");
        assert_eq!(inert("\u{1b}[2J"), "␛[2J");
        assert_eq!(inert("del\u{7f}"), "del␡");
        assert_eq!(inert("csi\u{9b}31m"), "csi\u{fffd}31m");
        assert_eq!(inert("cr\r"), "cr␍");
        assert_eq!(inert("a\tb"), "a    b");
        assert!(
            !inert("\u{0}\u{1b}\u{9b}\u{7f}")
                .chars()
                .any(char::is_control)
        );
    }
}
