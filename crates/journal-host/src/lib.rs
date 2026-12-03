//! What a program that opens the journal needs around it, outside the journal itself: the
//! application data folder, its exclusive owner, and the backup passphrase kept in macOS
//! Keychain.
//!
//! The desktop shell and the planned terminal journal share this code so they resolve the same
//! folder, honour the same ownership lock and read the same Keychain item. `journal-core` stays
//! the journal authority; this crate has no Tauri or interface dependency.

pub mod keychain;
pub mod ownership;
pub mod paths;
