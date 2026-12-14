//! The single error shape every command rejects with: `{ code, message }`.
//!
//! Codes match `ErrorCode` in `apps/desktop/src/api/types.ts`. Messages are fixed English
//! sentences, so they never carry journal text, paths or secrets. The shell's own messages are
//! identical to those of the browser preview in `apps/desktop/src/api/memory.ts`.

use serde::Serialize;

/// A rejected command, serialised as `{ "code": ErrorCode, "message": English }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommandError {
    pub code: &'static str,
    pub message: String,
}

impl CommandError {
    fn shell(code: &'static str, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
        }
    }

    /// The journal is not open: it needs a migration, is unsupported or failed to open.
    pub fn not_ready() -> Self {
        Self::shell(
            "notReady",
            "The journal is not open yet. Finish the step on screen first.",
        )
    }

    pub fn needs_folder() -> Self {
        Self::shell("needsFolder", "Choose a backup folder first.")
    }

    pub fn needs_passphrase() -> Self {
        Self::shell("needsPassphrase", "Enter your backup passphrase first.")
    }

    pub fn keychain() -> Self {
        Self::shell(
            "keychain",
            "macOS Keychain could not store or read the backup passphrase. You can still type it when needed.",
        )
    }

    pub fn confirmation() -> Self {
        Self::shell("confirmation", "Type ERASE in capital letters to confirm.")
    }

    /// The backup chosen for a restore could not be found or read, for example because its drive
    /// is disconnected or the file was moved since it was chosen.
    pub fn backup_unavailable() -> Self {
        Self::shell(
            "backupUnavailable",
            "The backup is not available. Reconnect the drive that holds it or choose another backup. Your current journal is unchanged.",
        )
    }

    /// A restore stopped because the current journal could not be read for a safety backup.
    pub fn safety_backup_failed() -> Self {
        Self::shell(
            "safetyBackupFailed",
            "A safety backup of your current journal could not be made, so nothing was restored. If your current journal is damaged, you can restore without a safety backup.",
        )
    }

    /// The chosen backup folder is the application data folder or a folder inside it.
    pub fn data_folder_chosen() -> Self {
        Self::shell(
            "backupFolder",
            "Choose a folder outside the app's own data folder.",
        )
    }

    /// A pasted API key that is empty, too long or holds spaces or other characters no key has.
    pub fn ai_key_format() -> Self {
        Self::shell(
            "aiKeyFormat",
            "Paste the whole API key, without spaces or line breaks.",
        )
    }

    /// macOS Keychain could not store, read or remove the API key.
    pub fn ai_keychain() -> Self {
        Self::shell(
            "aiKeychain",
            "macOS Keychain could not store, read or remove the API key. Try again.",
        )
    }

    /// A model that is not one of the tested models offered for the saved key.
    pub fn ai_model() -> Self {
        Self::shell(
            "aiModel",
            "Choose one of the tested models listed in Settings.",
        )
    }

    /// No API key is saved.
    pub fn ai_no_key() -> Self {
        Self::shell("aiNoKey", "Save an API key in Settings first.")
    }

    /// A correction request while no key and tested model are ready, or for another model than
    /// the chosen one.
    pub fn ai_not_ready() -> Self {
        Self::shell(
            "aiNotReady",
            "AI assistance is not ready. Check the provider and model in Settings; nothing was sent.",
        )
    }

    pub fn ai_unavailable() -> Self {
        Self::shell(
            "aiUnavailable",
            "The AI provider could not be reached. Check your connection and try again; your text is unchanged.",
        )
    }

    pub fn ai_key_rejected() -> Self {
        Self::shell(
            "aiKeyRejected",
            "The AI provider did not accept the saved API key. Replace it in Settings; your text is unchanged.",
        )
    }

    pub fn ai_request_failed() -> Self {
        Self::shell(
            "aiRequestFailed",
            "The AI provider could not process this request. Your text is unchanged.",
        )
    }

    pub fn ai_repeated() -> Self {
        Self::shell(
            "aiRepeated",
            "There is no new information in these inputs. You can continue manually, choose an exercise, pause or return to your journal.",
        )
    }

    pub fn ai_refused() -> Self {
        Self::shell(
            "aiRefused",
            "The AI provider declined this request. Your text is unchanged.",
        )
    }

    pub fn ai_invalid_output() -> Self {
        Self::shell(
            "aiInvalidOutput",
            "The AI response could not be checked, so no result is shown. Your text is unchanged.",
        )
    }

    pub fn ai_cancelled() -> Self {
        Self::shell(
            "aiCancelled",
            "The request was cancelled. Your text is unchanged.",
        )
    }

    pub fn ai_timed_out() -> Self {
        Self::shell(
            "aiTimedOut",
            "The AI provider took too long to answer. Your text is unchanged; you can try again.",
        )
    }

    pub fn ai_model_unavailable() -> Self {
        Self::shell(
            "aiModelUnavailable",
            "The chosen model is no longer available. Choose another model in Settings; nothing was sent.",
        )
    }

    pub fn ai_too_long() -> Self {
        Self::shell(
            "aiTooLong",
            "This writing is longer than the chosen model can take, so nothing was sent.",
        )
    }

    /// An unexpected internal failure, such as a background task that could not finish.
    pub fn unknown() -> Self {
        Self::shell("unknown", "Something went wrong. Please try again.")
    }
}

impl From<journal_core::Error> for CommandError {
    fn from(error: journal_core::Error) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::CommandError;
    use journal_core::Error;

    fn shell_errors() -> Vec<CommandError> {
        vec![
            CommandError::not_ready(),
            CommandError::needs_folder(),
            CommandError::needs_passphrase(),
            CommandError::keychain(),
            CommandError::confirmation(),
            CommandError::backup_unavailable(),
            CommandError::safety_backup_failed(),
            CommandError::data_folder_chosen(),
            CommandError::ai_key_format(),
            CommandError::ai_keychain(),
            CommandError::ai_model(),
            CommandError::ai_no_key(),
            CommandError::ai_not_ready(),
            CommandError::ai_unavailable(),
            CommandError::ai_key_rejected(),
            CommandError::ai_request_failed(),
            CommandError::ai_repeated(),
            CommandError::ai_refused(),
            CommandError::ai_invalid_output(),
            CommandError::ai_cancelled(),
            CommandError::ai_timed_out(),
            CommandError::ai_model_unavailable(),
            CommandError::ai_too_long(),
            CommandError::unknown(),
        ]
    }

    /// Every journal-core error, each naming the next. The match is exhaustive, so an error added
    /// to journal-core fails to compile here until it is listed.
    fn core_errors() -> Vec<CommandError> {
        let next = |error: &Error| match error {
            Error::Storage => Some(Error::Conflict),
            Error::Conflict => Some(Error::Occupied),
            Error::Occupied => Some(Error::NotFound),
            Error::NotFound => Some(Error::Date),
            Error::Date => Some(Error::Document),
            Error::Document => Some(Error::MigrationRequired),
            Error::MigrationRequired => Some(Error::Unsupported),
            Error::Unsupported => Some(Error::Damaged),
            Error::Damaged => Some(Error::Score),
            Error::Score => Some(Error::Completion),
            Error::Completion => Some(Error::Reflection),
            Error::Reflection => Some(Error::Emotion),
            Error::Emotion => Some(Error::Backup),
            Error::Backup => Some(Error::BackupValidation),
            Error::BackupValidation => Some(Error::BackupRegistry),
            Error::BackupRegistry => Some(Error::BackupFolder),
            Error::BackupFolder => Some(Error::Restore),
            Error::Restore => Some(Error::Passphrase),
            Error::Passphrase => Some(Error::Cbt),
            Error::Cbt => Some(Error::Goal),
            Error::Goal => Some(Error::Semantic),
            Error::Semantic => Some(Error::Memory),
            Error::Memory => Some(Error::Question),
            Error::Question => None,
        };
        std::iter::successors(Some(Error::Storage), next)
            .map(CommandError::from)
            .collect()
    }

    /// Codes are only useful to the renderer if its `ErrorCode` union knows them.
    #[test]
    fn every_shell_and_core_code_is_part_of_the_renderer_contract() {
        let types = include_str!("../../../../packages/journal-contracts/src/types.ts");
        for error in shell_errors().into_iter().chain(core_errors()) {
            assert!(
                types.contains(&format!("| '{}'", error.code)),
                "ErrorCode in types.ts is missing {}",
                error.code
            );
            // A full sentence, or one that ends with the action it names ("Choose a backup file…").
            assert!(
                error.message.ends_with('.') || error.message.ends_with('…'),
                "{}",
                error.message
            );
        }
    }

    /// The browser preview reproduces the native errors, so both show the same English text.
    #[test]
    fn every_message_is_the_one_the_browser_preview_shows() {
        let preview = concat!(
            include_str!("../../src/api/memory.ts"),
            include_str!("../../src/api/client.ts"),
            include_str!("../../../../packages/journal-contracts/src/errors.ts")
        );
        for error in shell_errors().into_iter().chain(core_errors()) {
            // The preview has no data folder that could be chosen as the backup folder.
            if error == CommandError::data_folder_chosen() {
                continue;
            }
            assert!(
                preview.contains(&error.message),
                "the browser preview does not show the message of {}",
                error.code
            );
        }
    }

    #[test]
    fn core_errors_keep_their_code_and_english_message() {
        let error = CommandError::from(Error::Occupied);
        assert_eq!(error.code, "occupied");
        assert_eq!(
            error.message,
            "This date and slot already contain an entry. Choose a free slot."
        );
    }

    #[test]
    fn errors_serialise_as_code_and_message_only() {
        let value = serde_json::to_value(CommandError::needs_folder()).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"code": "needsFolder", "message": "Choose a backup folder first."})
        );
    }
}
