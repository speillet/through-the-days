//! Secrets kept in macOS Keychain: the optional backup passphrase (D-006) and the AI provider
//! keys (D-018).
//!
//! The store and the backup passphrase item come from `journal-host`, so every program that
//! backs up the journal reads the same item. The AI provider keys are the desktop's own.

pub use journal_host::keychain::*;

/// The person's Claude API key. It is read only by the native shell, never sent to the renderer.
pub const CLAUDE_KEY: Item = Item {
    service: AI_SERVICE,
    account: "claude-api-key",
};

/// OpenAI key, separate from Claude and from the backup passphrase.
pub const OPENAI_KEY: Item = Item {
    service: AI_SERVICE,
    account: "openai-api-key",
};

/// OpenRouter never reuses a direct provider credential.
pub const OPENROUTER_KEY: Item = Item {
    service: AI_SERVICE,
    account: "openrouter-api-key",
};

#[cfg(not(debug_assertions))]
const AI_SERVICE: &str = "com.throughthedays.app.ai";
#[cfg(debug_assertions)]
const AI_SERVICE: &str = "com.throughthedays.app.dev.ai";

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::{BACKUP_PASSPHRASE, CLAUDE_KEY, Item, OPENAI_KEY, OPENROUTER_KEY};

    #[test]
    fn development_builds_use_their_own_keychain_items() {
        assert_eq!(OPENROUTER_KEY.service, "com.throughthedays.app.dev.ai");
        assert_ne!(OPENROUTER_KEY, CLAUDE_KEY);
        assert_ne!(OPENROUTER_KEY, OPENAI_KEY);
        // Tests are debug builds: they must never read or write the release items.
        assert_eq!(
            BACKUP_PASSPHRASE,
            Item {
                service: "com.throughthedays.app.dev.backup",
                account: "backup-passphrase"
            }
        );
        assert_eq!(
            CLAUDE_KEY,
            Item {
                service: "com.throughthedays.app.dev.ai",
                account: "claude-api-key"
            }
        );
    }
}
