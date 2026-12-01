//! Secrets kept in macOS Keychain: the optional backup passphrase (D-006) and the AI provider
//! key (D-018).
//!
//! Each secret is a generic password item ([`Item`]): a service, separate for development
//! builds so they never read the release items, and an account. Other platforms have no store:
//! a passphrase lives for the session and no provider key can be saved.
//!
//! Any operation can wait for the person to answer a macOS prompt, for example after a rebuild
//! changed the app's signature, so callers never hold the journal while they use the store. The
//! launch reads the store while a passphrase change may store or delete, so it is shared between
//! threads.

use zeroize::Zeroizing;

/// A generic password item in the login Keychain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub service: &'static str,
    pub account: &'static str,
}

/// The remembered backup passphrase.
pub const BACKUP_PASSPHRASE: Item = Item {
    service: BACKUP_SERVICE,
    account: "backup-passphrase",
};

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

#[cfg(not(debug_assertions))]
const BACKUP_SERVICE: &str = "com.throughthedays.app.backup";
#[cfg(debug_assertions)]
const BACKUP_SERVICE: &str = "com.throughthedays.app.dev.backup";
#[cfg(not(debug_assertions))]
const AI_SERVICE: &str = "com.throughthedays.app.ai";
#[cfg(debug_assertions)]
const AI_SERVICE: &str = "com.throughthedays.app.dev.ai";

/// The secret store could not complete the operation. It never carries the secret or details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeychainError;

/// Where one secret is kept between sessions.
pub trait SecretStore: Send + Sync {
    /// The stored secret, or `None` when nothing is stored.
    fn read(&self) -> Result<Option<Zeroizing<String>>, KeychainError>;
    /// Stores `secret`, replacing any earlier one.
    fn store(&self, secret: &str) -> Result<(), KeychainError>;
    /// Removes the stored secret; succeeds when nothing is stored.
    fn delete(&self) -> Result<(), KeychainError>;
}

/// The store of `item` on this platform: macOS Keychain, or no store elsewhere.
pub fn platform_store(item: Item) -> Box<dyn SecretStore> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::Keychain(item))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = item;
        Box::new(Unavailable)
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::{Item, KeychainError, SecretStore};
    use security_framework::passwords::{
        PasswordOptions, delete_generic_password, generic_password, set_generic_password,
    };
    use zeroize::Zeroizing;

    /// `errSecItemNotFound` from the Security framework.
    const ITEM_NOT_FOUND: i32 = -25300;

    /// One item in the login Keychain of the person's macOS account.
    pub struct Keychain(pub Item);

    impl SecretStore for Keychain {
        fn read(&self) -> Result<Option<Zeroizing<String>>, KeychainError> {
            let Item { service, account } = self.0;
            match generic_password(PasswordOptions::new_generic_password(service, account)) {
                Ok(bytes) => {
                    let bytes = Zeroizing::new(bytes);
                    let text = std::str::from_utf8(&bytes).map_err(|_| KeychainError)?;
                    Ok(Some(Zeroizing::new(text.to_owned())))
                }
                Err(error) if error.code() == ITEM_NOT_FOUND => Ok(None),
                Err(_) => Err(KeychainError),
            }
        }

        fn store(&self, secret: &str) -> Result<(), KeychainError> {
            set_generic_password(self.0.service, self.0.account, secret.as_bytes())
                .map_err(|_| KeychainError)
        }

        fn delete(&self) -> Result<(), KeychainError> {
            match delete_generic_password(self.0.service, self.0.account) {
                Ok(()) => Ok(()),
                Err(error) if error.code() == ITEM_NOT_FOUND => Ok(()),
                Err(_) => Err(KeychainError),
            }
        }
    }
}

/// No secret store: nothing is ever remembered.
#[cfg(not(target_os = "macos"))]
pub struct Unavailable;

#[cfg(not(target_os = "macos"))]
impl SecretStore for Unavailable {
    fn read(&self) -> Result<Option<Zeroizing<String>>, KeychainError> {
        Ok(None)
    }

    fn store(&self, _secret: &str) -> Result<(), KeychainError> {
        Err(KeychainError)
    }

    fn delete(&self) -> Result<(), KeychainError> {
        Ok(())
    }
}

/// An in-memory secret store for tests, so they never touch the real Keychain.
#[cfg(test)]
pub mod fake {
    use super::{KeychainError, SecretStore};
    use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
    use zeroize::Zeroizing;

    #[derive(Debug, Default)]
    pub struct Contents {
        pub item: Option<String>,
        /// Every operation fails while this is set, like a denied Keychain prompt.
        pub failing: bool,
    }

    /// What waits, like a Keychain prompt nobody has answered yet.
    #[derive(Debug, Default)]
    struct Prompt {
        /// Reads wait for the prompt.
        reads: bool,
        /// Stores and deletes wait for the prompt.
        changes: bool,
        /// Operations waiting for the prompt to be answered.
        waiting: usize,
    }

    impl Prompt {
        fn holds(&self, reading: bool) -> bool {
            if reading { self.reads } else { self.changes }
        }
    }

    /// A shared handle: the test keeps one clone to inspect what the shell stored.
    #[derive(Debug, Clone, Default)]
    pub struct FakeKeychain {
        contents: Arc<Mutex<Contents>>,
        prompt: Arc<(Mutex<Prompt>, Condvar)>,
    }

    impl FakeKeychain {
        pub fn holding(passphrase: &str) -> Self {
            let keychain = Self::default();
            keychain.contents().item = Some(passphrase.to_owned());
            keychain
        }

        pub fn contents(&self) -> MutexGuard<'_, Contents> {
            self.contents.lock().unwrap_or_else(PoisonError::into_inner)
        }

        /// Makes every later operation wait, as if macOS showed a prompt, until [`Self::answer`].
        pub fn show_prompt(&self) {
            let mut prompt = self.prompt();
            prompt.reads = true;
            prompt.changes = true;
        }

        /// Makes later reads wait until [`Self::answer`] while stores and deletes go through, as
        /// a prompt that only reading the item asks for.
        pub fn show_read_prompt(&self) {
            let mut prompt = self.prompt();
            prompt.reads = true;
            prompt.changes = false;
        }

        /// Answers the prompt: waiting operations continue.
        pub fn answer(&self) {
            let mut prompt = self.prompt();
            prompt.reads = false;
            prompt.changes = false;
            self.prompt.1.notify_all();
        }

        /// Answers the prompt that reads wait for: waiting reads continue, while stores and
        /// deletes keep waiting until [`Self::answer`].
        pub fn answer_read(&self) {
            self.prompt().reads = false;
            self.prompt.1.notify_all();
        }

        /// Waits until an operation is waiting for the prompt.
        pub fn wait_for_prompt(&self) {
            self.wait_for_prompts(1);
        }

        /// Waits until `count` operations are waiting for the prompt.
        pub fn wait_for_prompts(&self, count: usize) {
            let mut prompt = self.prompt();
            while prompt.waiting < count {
                prompt = self
                    .prompt
                    .1
                    .wait(prompt)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }

        fn prompt(&self) -> MutexGuard<'_, Prompt> {
            self.prompt.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn pass_prompt(&self, reading: bool) {
            let mut prompt = self.prompt();
            if !prompt.holds(reading) {
                return;
            }
            prompt.waiting += 1;
            self.prompt.1.notify_all();
            while prompt.holds(reading) {
                prompt = self
                    .prompt
                    .1
                    .wait(prompt)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            prompt.waiting -= 1;
        }
    }

    impl SecretStore for FakeKeychain {
        fn read(&self) -> Result<Option<Zeroizing<String>>, KeychainError> {
            self.pass_prompt(true);
            let contents = self.contents();
            if contents.failing {
                return Err(KeychainError);
            }
            Ok(contents.item.clone().map(Zeroizing::new))
        }

        fn store(&self, secret: &str) -> Result<(), KeychainError> {
            self.pass_prompt(false);
            let mut contents = self.contents();
            if contents.failing {
                return Err(KeychainError);
            }
            contents.item = Some(secret.to_owned());
            Ok(())
        }

        fn delete(&self) -> Result<(), KeychainError> {
            self.pass_prompt(false);
            let mut contents = self.contents();
            if contents.failing {
                return Err(KeychainError);
            }
            contents.item = None;
            Ok(())
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::{BACKUP_PASSPHRASE, CLAUDE_KEY, Item};

    #[test]
    fn development_builds_use_their_own_keychain_items() {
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
