//! Backups (D-037): today's daily backup when diary quits, and Back up now.
//!
//! diary makes the same encrypted backups as Through the Days, in the folder chosen there, and
//! records them in the shared backup plan, so a backup made here counts for the desktop app's
//! daily backup, and one made there counts here (`BackupPlan::is_due`). Nothing about backups is
//! set up in diary: a missing folder or an unreadable plan is explained, and the plan is then
//! never written.
//!
//! The passphrase comes from, in this order: the passphrase already used in this session; the
//! macOS Keychain item, read on a worker thread because macOS may ask the person first, when
//! the plan remembers it; or two hidden fields, checked like the desktop's ("Use at least 12
//! characters.", "The two passphrases don’t match."). A typed passphrase lasts for the session
//! only, zeroized when dropped, and is never written to Keychain or a file (O-013).
//!
//! The snapshot is taken on the main thread, and the backup is encrypted, verified, published
//! and registered on a worker, so the screen keeps answering. Success is recorded in the plan
//! only afterwards; a failure leaves the plan unchanged. Ending the session in any other way,
//! by a signal or a closed window, makes no backup.

use crate::app::Store;
use chrono::{DateTime, Utc};
use journal_core::{BackupInfo, BackupPlan, Error, validate_passphrase};
use journal_host::keychain::{BACKUP_PASSPHRASE, Item, KeychainError, SecretStore};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};
use zeroize::Zeroizing;

/// The Keychain item diary reads the remembered passphrase from: the desktop's, with its
/// separate development item in development builds.
pub const PASSPHRASE_ITEM: Item = BACKUP_PASSPHRASE;

/// Room reserved for a typed passphrase, so that typing never moves it in memory.
const PASSPHRASE_CAPACITY: usize = 256;

/// The desktop's passphrase rules, as `newPassphraseProblems` words them.
pub const TOO_SHORT: &str = "Use at least 12 characters.";
pub const DIFFERENT: &str = "The two passphrases don’t match.";

/// The desktop's words for a backup plan that cannot be read, adapted to diary, which sets
/// nothing up.
pub const SETTINGS_UNREADABLE: &str = "Backup settings on this Mac could not be read, so diary makes no backup. Open Through the Days to choose your backup folder and passphrase again; earlier backups are not affected.";
/// The desktop's words for backups that are not set up, adapted to diary.
pub const NOT_SET_UP: &str =
    "Backups are not set up yet. Choose a backup folder and a passphrase in Through the Days.";
/// The desktop's retention warning.
pub const RETENTION_WARNING: &str = "Some older backups could not be removed safely, so they were kept. Nothing was deleted. Check the backup folder in Finder, or choose another folder.";
/// Shown when macOS Keychain did not give the remembered passphrase.
pub const KEYCHAIN_UNAVAILABLE: &str =
    "macOS Keychain did not give diary the remembered passphrase. Enter it to make the backup.";

/// Why a backup is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Today's daily backup, as diary quits.
    Quit,
    /// Back up now, from the day view.
    Now,
}

/// The passphrase field that has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseField {
    Passphrase,
    Confirmation,
}

/// The two hidden passphrase fields, as the desktop's passphrase dialog.
pub struct PassphraseForm {
    passphrase: Zeroizing<String>,
    confirmation: Zeroizing<String>,
    focus: PassphraseField,
    /// A field and what is wrong with it, after Enter.
    problem: Option<(PassphraseField, &'static str)>,
    /// Why the remembered passphrase is not used.
    note: Option<&'static str>,
}

impl PassphraseForm {
    fn new(note: Option<&'static str>) -> Self {
        Self {
            passphrase: Zeroizing::new(String::with_capacity(PASSPHRASE_CAPACITY)),
            confirmation: Zeroizing::new(String::with_capacity(PASSPHRASE_CAPACITY)),
            focus: PassphraseField::Passphrase,
            problem: None,
            note,
        }
    }

    pub fn focus(&self) -> PassphraseField {
        self.focus
    }

    /// How many characters each field holds; the characters themselves are never shown.
    pub fn lengths(&self) -> (usize, usize) {
        (
            self.passphrase.chars().count(),
            self.confirmation.chars().count(),
        )
    }

    pub fn problem(&self) -> Option<(PassphraseField, &'static str)> {
        self.problem
    }

    pub fn note(&self) -> Option<&'static str> {
        self.note
    }

    fn field(&mut self) -> &mut String {
        match self.focus {
            PassphraseField::Passphrase => &mut self.passphrase,
            PassphraseField::Confirmation => &mut self.confirmation,
        }
    }

    fn switch(&mut self) {
        self.focus = match self.focus {
            PassphraseField::Passphrase => PassphraseField::Confirmation,
            PassphraseField::Confirmation => PassphraseField::Passphrase,
        };
    }

    fn push(&mut self, text: &str) {
        let field = self.field();
        for character in text.chars().filter(|character| !character.is_control()) {
            field.push(character);
        }
    }

    /// Applies a key; returns the passphrase once Enter confirms two matching fields that
    /// meet the rule.
    fn input(&mut self, key: KeyEvent) -> Option<Zeroizing<String>> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter if self.focus == PassphraseField::Passphrase => {
                self.focus = PassphraseField::Confirmation;
            }
            KeyCode::Enter => return self.submit(),
            KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => self.switch(),
            KeyCode::Backspace => {
                self.field().pop();
            }
            // Control-U clears the field, as in a terminal's own prompts.
            KeyCode::Char('u') if control => self.field().clear(),
            KeyCode::Char(character) if !control => {
                self.field().push(character);
            }
            _ => {}
        }
        None
    }

    /// Checks both fields as the desktop does: the rule first, then the match.
    fn submit(&mut self) -> Option<Zeroizing<String>> {
        if validate_passphrase(&self.passphrase).is_err() {
            self.problem = Some((PassphraseField::Passphrase, TOO_SHORT));
            self.focus = PassphraseField::Passphrase;
            return None;
        }
        if *self.confirmation != *self.passphrase {
            self.problem = Some((PassphraseField::Confirmation, DIFFERENT));
            self.focus = PassphraseField::Confirmation;
            return None;
        }
        self.problem = None;
        // Moved out, not copied; the emptied fields are zeroized when the form is dropped.
        Some(Zeroizing::new(std::mem::take(&mut *self.passphrase)))
    }
}

/// Where a backup stands.
pub enum Stage {
    /// Reading the remembered passphrase from macOS Keychain on a worker; macOS may be asking
    /// the person first.
    Keychain(Receiver<Result<Option<Zeroizing<String>>, KeychainError>>),
    /// Asking for the passphrase.
    Passphrase(PassphraseForm),
    /// Encrypting, verifying, publishing and registering the backup on a worker.
    Publishing {
        receiver: Receiver<Result<BackupInfo, Error>>,
    },
    /// The backup could not be made, for this reason.
    Failed(Error),
}

/// A backup under way, and why.
pub struct Flow {
    purpose: Purpose,
    /// The journal date the backup counts for.
    date: String,
    stage: Stage,
}

impl Flow {
    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    pub fn stage(&self) -> &Stage {
        &self.stage
    }
}

/// What is said about backups once diary has closed. None of it is journal content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupNote {
    /// No backup was due today.
    NotDue,
    /// Today's backup was saved; `recorded` is false when the plan could not be stored.
    Saved {
        retention_warning: bool,
        recorded: bool,
    },
    /// No backup folder is chosen.
    NotSetUp,
    /// The backup plan could not be read.
    SettingsUnreadable,
    /// The person quit before the backup was made.
    Skipped,
    /// The person quit after the backup failed.
    Failed(Error),
}

impl BackupNote {
    /// The sentences printed after "diary closed your journal.", if any.
    pub fn message(&self) -> Option<String> {
        match self {
            Self::NotDue => None,
            Self::Saved {
                retention_warning,
                recorded,
            } => {
                let mut text = "Today’s backup was saved.".to_owned();
                if *retention_warning {
                    text.push(' ');
                    text.push_str(RETENTION_WARNING);
                }
                if !recorded {
                    text.push_str(" Backup settings on this Mac could not record it, so Through the Days may make another one.");
                }
                Some(text)
            }
            Self::NotSetUp => Some(format!("No backup was made. {NOT_SET_UP}")),
            Self::SettingsUnreadable => Some(format!("No backup was made. {SETTINGS_UNREADABLE}")),
            Self::Skipped => Some(
                "Today’s backup was not made. Through the Days makes it when it next opens."
                    .to_owned(),
            ),
            Self::Failed(error) => Some(format!(
                "Today’s backup failed. {error} Earlier backups are not affected. Through the Days tries again when it next opens."
            )),
        }
    }
}

/// What a backup step asks of the rest of diary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The backup goes on.
    Continue,
    /// diary quits, with this to say.
    Quit(BackupNote),
    /// Back to the journal, with this to say, if anything.
    Back(Option<String>),
}

/// The session's backup settings, its passphrase once known, and the backup under way.
pub struct Backups {
    /// The shared backup plan, or `None` when it could not be read: then no backup is made
    /// and the plan is never written.
    plan: Option<BackupPlan>,
    plan_path: PathBuf,
    /// Where the remembered passphrase is read; `None` where there is no store.
    keychain: Option<Arc<dyn SecretStore>>,
    /// The passphrase used in this session.
    passphrase: Option<Zeroizing<String>>,
    flow: Option<Flow>,
}

impl Default for Backups {
    /// No backup folder, as on a Mac where backups are not set up.
    fn default() -> Self {
        Self::new(Some(BackupPlan::default()), PathBuf::new(), None)
    }
}

impl Backups {
    pub fn new(
        plan: Option<BackupPlan>,
        plan_path: PathBuf,
        keychain: Option<Arc<dyn SecretStore>>,
    ) -> Self {
        Self {
            plan,
            plan_path,
            keychain,
            passphrase: None,
            flow: None,
        }
    }

    /// The backup under way.
    pub fn flow(&self) -> Option<&Flow> {
        self.flow.as_ref()
    }

    /// The chosen backup folder's name, as the desktop shows it.
    pub fn folder_name(&self) -> Option<String> {
        let folder = self.plan.as_ref()?.folder.as_deref()?;
        Some(folder.file_name().map_or_else(
            || folder.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ))
    }

    /// Whether a passphrase is known for this session.
    pub fn has_passphrase(&self) -> bool {
        self.passphrase.is_some()
    }

    /// Today's backup as diary quits: made when it is due, a folder is chosen and the plan was
    /// readable.
    pub fn at_quit(&mut self, today: &str, store: &impl Store, now: DateTime<Utc>) -> Step {
        let Some(plan) = &self.plan else {
            return Step::Quit(BackupNote::SettingsUnreadable);
        };
        if !plan.is_due(today) {
            return Step::Quit(BackupNote::NotDue);
        }
        if plan.folder.is_none() {
            return Step::Quit(BackupNote::NotSetUp);
        }
        self.begin(Purpose::Quit, today, store, now)
    }

    /// Back up now, whatever the daily schedule says.
    pub fn now(&mut self, today: &str, store: &impl Store, now: DateTime<Utc>) -> Step {
        match &self.plan {
            None => Step::Back(Some(SETTINGS_UNREADABLE.to_owned())),
            Some(plan) if plan.folder.is_none() => Step::Back(Some(NOT_SET_UP.to_owned())),
            Some(_) => self.begin(Purpose::Now, today, store, now),
        }
    }

    fn begin(
        &mut self,
        purpose: Purpose,
        today: &str,
        store: &impl Store,
        now: DateTime<Utc>,
    ) -> Step {
        let stage = self.passphrase_stage();
        self.flow = Some(Flow {
            purpose,
            date: today.to_owned(),
            stage,
        });
        if self.passphrase.is_some() {
            self.publish(store, now);
        }
        Step::Continue
    }

    /// Where the passphrase comes from when none is known for the session: Keychain when the
    /// plan remembers it, or the person.
    fn passphrase_stage(&self) -> Stage {
        let remembered = self.plan.as_ref().is_some_and(|plan| plan.remember);
        match &self.keychain {
            Some(keychain) if remembered && self.passphrase.is_none() => {
                Stage::Keychain(read_keychain(Arc::clone(keychain)))
            }
            _ => Stage::Passphrase(PassphraseForm::new(None)),
        }
    }

    /// Takes the snapshot and starts publishing it with the session passphrase.
    fn publish(&mut self, store: &impl Store, now: DateTime<Utc>) {
        let (Some(flow), Some(passphrase), Some(folder)) = (
            self.flow.as_mut(),
            self.passphrase.as_ref(),
            self.plan.as_ref().and_then(|plan| plan.folder.as_deref()),
        ) else {
            return;
        };
        flow.stage = match store.start_backup(folder, passphrase.clone(), now.timestamp()) {
            Ok(receiver) => Stage::Publishing { receiver },
            Err(error) => Stage::Failed(error),
        };
    }

    /// Applies a key to the backup under way. Escape returns to the journal, except while
    /// waiting for macOS Keychain, where it asks for the passphrase instead; the backup itself
    /// cannot be stopped halfway, though Control-Q still quits.
    pub fn input(&mut self, key: KeyEvent, store: &impl Store, now: DateTime<Utc>) -> Step {
        let Some(flow) = self.flow.as_mut() else {
            return Step::Continue;
        };
        match (&mut flow.stage, key.code) {
            (Stage::Publishing { .. }, _) => {}
            (Stage::Keychain(_), KeyCode::Esc) => {
                flow.stage = Stage::Passphrase(PassphraseForm::new(None));
            }
            (_, KeyCode::Esc) => {
                self.flow = None;
                return Step::Back(None);
            }
            (Stage::Keychain(_), _) => {}
            (Stage::Passphrase(form), _) => {
                if let Some(passphrase) = form.input(key) {
                    self.passphrase = Some(passphrase);
                    self.publish(store, now);
                }
            }
            (Stage::Failed(Error::Passphrase), KeyCode::Enter) => {
                // The passphrase used does not meet the rule: ask for one that does.
                self.passphrase = None;
                flow.stage = Stage::Passphrase(PassphraseForm::new(None));
            }
            (Stage::Failed(_), KeyCode::Enter) => self.publish(store, now),
            (Stage::Failed(_), _) => {}
        }
        Step::Continue
    }

    /// Inserts pasted text in the focused passphrase field; line breaks are left out.
    pub fn paste(&mut self, text: &str) {
        if let Some(Flow {
            stage: Stage::Passphrase(form),
            ..
        }) = self.flow.as_mut()
        {
            form.push(text);
        }
    }

    /// Follows the workers: the Keychain read, then the backup.
    pub fn poll(&mut self, store: &impl Store, now: DateTime<Utc>) -> Step {
        let Some(flow) = self.flow.as_mut() else {
            return Step::Continue;
        };
        let answer = match &flow.stage {
            Stage::Keychain(receiver) => match receiver.try_recv() {
                Err(TryRecvError::Empty) => return Step::Continue,
                Ok(Ok(Some(passphrase))) => Answer::Remembered(passphrase),
                Ok(Ok(None)) => Answer::NotRemembered,
                Ok(Err(KeychainError)) | Err(TryRecvError::Disconnected) => {
                    Answer::KeychainUnavailable
                }
            },
            Stage::Publishing { receiver } => match receiver.try_recv() {
                Err(TryRecvError::Empty) => return Step::Continue,
                Ok(Ok(saved)) => Answer::Saved(saved),
                Ok(Err(error)) => Answer::Failed(error),
                Err(TryRecvError::Disconnected) => Answer::Failed(Error::Backup),
            },
            Stage::Passphrase(_) | Stage::Failed(_) => return Step::Continue,
        };
        match answer {
            Answer::Remembered(passphrase) => {
                self.passphrase = Some(passphrase);
                self.publish(store, now);
            }
            Answer::NotRemembered => flow.stage = Stage::Passphrase(PassphraseForm::new(None)),
            Answer::KeychainUnavailable => {
                flow.stage = Stage::Passphrase(PassphraseForm::new(Some(KEYCHAIN_UNAVAILABLE)));
            }
            Answer::Saved(saved) => return self.succeeded(&saved),
            Answer::Failed(error) => flow.stage = Stage::Failed(error),
        }
        Step::Continue
    }

    /// Records a backup that was verified, published and registered, then ends the flow.
    fn succeeded(&mut self, saved: &BackupInfo) -> Step {
        let Some(flow) = self.flow.take() else {
            return Step::Continue;
        };
        let recorded = self.plan.as_mut().is_some_and(|plan| {
            plan.record_success(flow.date.clone(), saved);
            plan.store(&self.plan_path).is_ok()
        });
        match flow.purpose {
            Purpose::Quit => Step::Quit(BackupNote::Saved {
                retention_warning: saved.retention_warning,
                recorded,
            }),
            Purpose::Now => {
                let mut text = "Backup saved.".to_owned();
                if saved.retention_warning {
                    text.push(' ');
                    text.push_str(RETENTION_WARNING);
                }
                if !recorded {
                    text.push_str(" Backup settings on this Mac could not record it, so Through the Days may make another one.");
                }
                Step::Back(Some(text))
            }
        }
    }

    /// Quitting while a backup is under way: it is left unfinished, and the plan unchanged.
    /// Returns what to say, or `None` when no backup is under way. When today's backup was
    /// already made, as after Back up now, nothing needs saying.
    pub fn abandon(&mut self, today: &str) -> Option<BackupNote> {
        let flow = self.flow.take()?;
        let due = self.plan.as_ref().is_some_and(|plan| plan.is_due(today));
        Some(match flow.stage {
            _ if !due => BackupNote::NotDue,
            Stage::Failed(error) => BackupNote::Failed(error),
            _ => BackupNote::Skipped,
        })
    }
}

/// What a worker answered.
enum Answer {
    Remembered(Zeroizing<String>),
    NotRemembered,
    KeychainUnavailable,
    Saved(BackupInfo),
    Failed(Error),
}

/// Reads the remembered passphrase on a worker thread, since macOS may ask the person first.
fn read_keychain(
    keychain: Arc<dyn SecretStore>,
) -> Receiver<Result<Option<Zeroizing<String>>, KeychainError>> {
    let (sender, receiver) = mpsc::channel();
    let reader = sender.clone();
    let spawned = thread::Builder::new()
        .name("keychain".into())
        .spawn(move || {
            let _ = reader.send(keychain.read());
        });
    if spawned.is_err() {
        let _ = sender.send(Err(KeychainError));
    }
    receiver
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{
        BackupNote, Backups, DIFFERENT, KEYCHAIN_UNAVAILABLE, NOT_SET_UP, PASSPHRASE_ITEM,
        PassphraseField, Purpose, SETTINGS_UNREADABLE, Stage, Step, TOO_SHORT,
    };
    use crate::fixture::Fixture;
    use chrono::{DateTime, Utc};
    use journal_core::{BackupPlan, Error};
    use journal_host::keychain::{BACKUP_PASSPHRASE, SecretStore, fake::FakeKeychain};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use std::{
        path::PathBuf,
        sync::Arc,
        thread,
        time::{Duration, Instant},
    };

    const PASSPHRASE: &str = "correct horse battery";
    const TODAY: &str = "2026-12-03";

    fn now() -> DateTime<Utc> {
        "2026-12-03T09:00:00Z".parse().unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn plan(remember: bool) -> BackupPlan {
        BackupPlan {
            folder: Some(PathBuf::from("/Volumes/Backups/Journal")),
            remember,
            ..BackupPlan::default()
        }
    }

    /// The session's backups with `plan`, stored at `path`, and a Keychain store.
    fn session(plan: Option<BackupPlan>, path: PathBuf, keychain: Option<FakeKeychain>) -> Backups {
        Backups::new(
            plan,
            path,
            keychain.map(|keychain| Arc::new(keychain) as Arc<dyn SecretStore>),
        )
    }

    fn type_text(backups: &mut Backups, text: &str, fixture: &Fixture) {
        for character in text.chars() {
            backups.input(key(KeyCode::Char(character)), fixture, now());
        }
    }

    /// Follows the workers until the flow leaves `stage`, or panics after a while.
    fn settle(backups: &mut Backups, fixture: &Fixture) -> Step {
        let started = Instant::now();
        loop {
            let step = backups.poll(fixture, now());
            let waiting = matches!(
                backups.flow().map(|flow| flow.stage()),
                Some(Stage::Keychain(_) | Stage::Publishing { .. })
            );
            if step != Step::Continue || !waiting {
                return step;
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "the worker never answered"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn stored(path: &std::path::Path) -> BackupPlan {
        BackupPlan::load(path).unwrap()
    }

    /// terminal-journal — Daily backup at quit / Due backup at quit: with the passphrase typed
    /// twice, the backup is published, recorded once in the plan, and no longer due.
    #[test]
    fn a_due_backup_at_quit_is_recorded_once_after_it_succeeds() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("backup-plan.json");
        let fixture = Fixture::default();
        let mut backups = session(Some(plan(false)), path.clone(), None);
        assert_eq!(backups.at_quit(TODAY, &fixture, now()), Step::Continue);
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Passphrase(_)
        ));
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert_eq!(
            settle(&mut backups, &fixture),
            Step::Quit(BackupNote::Saved {
                retention_warning: false,
                recorded: true
            })
        );
        assert_eq!(fixture.backup_passphrases.borrow().as_slice(), [PASSPHRASE]);
        let recorded = stored(&path);
        assert_eq!(recorded.last_success_date.as_deref(), Some(TODAY));
        assert_eq!(recorded.last_success_at, Some(now().timestamp()));
        assert!(!recorded.is_due(TODAY));
        // Nothing is due any more this session, and the passphrase stays for it.
        assert_eq!(
            backups.at_quit(TODAY, &fixture, now()),
            Step::Quit(BackupNote::NotDue)
        );
        assert!(backups.has_passphrase());
        assert_eq!(fixture.backup_passphrases.borrow().len(), 1);
    }

    /// The desktop's passphrase rules: at least 12 characters, then the same twice.
    #[test]
    fn the_passphrase_is_checked_like_the_desktops_before_any_backup() {
        let fixture = Fixture::default();
        let mut backups = session(Some(plan(false)), PathBuf::new(), None);
        backups.at_quit(TODAY, &fixture, now());
        type_text(&mut backups, "too short", &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        type_text(&mut backups, "too short", &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        let Some(Stage::Passphrase(form)) = backups.flow().map(|flow| flow.stage()) else {
            panic!("the passphrase is asked for again");
        };
        assert_eq!(
            form.problem(),
            Some((PassphraseField::Passphrase, TOO_SHORT))
        );
        assert_eq!(form.focus(), PassphraseField::Passphrase);
        // Control-U clears the field, and a different confirmation is refused.
        backups.input(
            KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
            &fixture,
            now(),
        );
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Tab), &fixture, now());
        for _ in 0.."too short".len() {
            backups.input(key(KeyCode::Backspace), &fixture, now());
        }
        type_text(&mut backups, "correct horse battery!", &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        let Some(Stage::Passphrase(form)) = backups.flow().map(|flow| flow.stage()) else {
            panic!("the passphrase is asked for again");
        };
        assert_eq!(
            form.problem(),
            Some((PassphraseField::Confirmation, DIFFERENT))
        );
        assert_eq!(form.lengths(), (21, 22));
        assert!(fixture.backup_passphrases.borrow().is_empty());
        backups.input(key(KeyCode::Backspace), &fixture, now());
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Publishing { .. }
        ));
    }

    /// terminal-journal — Daily backup at quit / Passphrase not remembered: a pasted
    /// passphrase loses its line break, and Escape returns to the journal without a backup.
    #[test]
    fn escape_returns_to_the_journal_and_a_paste_fills_the_focused_field() {
        let fixture = Fixture::default();
        let mut backups = session(Some(plan(false)), PathBuf::new(), None);
        backups.at_quit(TODAY, &fixture, now());
        backups.paste("correct horse battery\n");
        let Some(Stage::Passphrase(form)) = backups.flow().map(|flow| flow.stage()) else {
            panic!("the passphrase is asked for");
        };
        assert_eq!(form.lengths(), (21, 0));
        assert_eq!(
            backups.input(key(KeyCode::Esc), &fixture, now()),
            Step::Back(None)
        );
        assert!(backups.flow().is_none());
        assert!(!backups.has_passphrase());
        assert!(fixture.backup_passphrases.borrow().is_empty());
    }

    /// terminal-journal — Daily backup at quit: the remembered passphrase is read from the
    /// Keychain item on a worker, while macOS may ask first, and is used for the session.
    #[test]
    fn a_remembered_passphrase_is_read_from_keychain_on_a_worker() {
        let fixture = Fixture::default();
        let keychain = FakeKeychain::holding(PASSPHRASE);
        keychain.show_read_prompt();
        let mut backups = session(Some(plan(true)), PathBuf::new(), Some(keychain.clone()));
        assert_eq!(backups.at_quit(TODAY, &fixture, now()), Step::Continue);
        // macOS is asking: the flow waits, and keys other than Escape change nothing.
        thread::sleep(Duration::from_millis(30));
        assert_eq!(backups.poll(&fixture, now()), Step::Continue);
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Keychain(_)
        ));
        keychain.answer();
        assert!(matches!(
            settle(&mut backups, &fixture),
            Step::Quit(BackupNote::Saved { .. })
        ));
        assert_eq!(fixture.backup_passphrases.borrow().as_slice(), [PASSPHRASE]);
        // Nothing was written to Keychain.
        assert_eq!(keychain.contents().item.as_deref(), Some(PASSPHRASE));
    }

    /// When Keychain cannot give the passphrase, as over SSH, it is asked for instead; Escape
    /// stops waiting for a prompt nobody answers.
    #[test]
    fn a_keychain_that_fails_or_waits_leads_to_the_passphrase_fields() {
        let fixture = Fixture::default();
        let failing = FakeKeychain::holding(PASSPHRASE);
        failing.contents().failing = true;
        let mut backups = session(Some(plan(true)), PathBuf::new(), Some(failing.clone()));
        backups.at_quit(TODAY, &fixture, now());
        settle(&mut backups, &fixture);
        let Some(Stage::Passphrase(form)) = backups.flow().map(|flow| flow.stage()) else {
            panic!("the passphrase is asked for");
        };
        assert_eq!(form.note(), Some(KEYCHAIN_UNAVAILABLE));
        // Nothing remembered: asked for without a note.
        let empty = FakeKeychain::default();
        let mut backups = session(Some(plan(true)), PathBuf::new(), Some(empty));
        backups.at_quit(TODAY, &fixture, now());
        settle(&mut backups, &fixture);
        let Some(Stage::Passphrase(form)) = backups.flow().map(|flow| flow.stage()) else {
            panic!("the passphrase is asked for");
        };
        assert_eq!(form.note(), None);
        // A prompt nobody answers: Escape asks for the passphrase instead.
        let waiting = FakeKeychain::holding(PASSPHRASE);
        waiting.show_read_prompt();
        let mut backups = session(Some(plan(true)), PathBuf::new(), Some(waiting.clone()));
        backups.at_quit(TODAY, &fixture, now());
        backups.input(key(KeyCode::Esc), &fixture, now());
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Passphrase(_)
        ));
        waiting.answer();
        thread::sleep(Duration::from_millis(30));
        backups.poll(&fixture, now());
        assert!(!backups.has_passphrase());
        assert!(fixture.backup_passphrases.borrow().is_empty());
    }

    /// terminal-journal — Daily backup at quit / Backup fails: the cause is kept, the plan is
    /// unchanged, Enter tries again, and quitting is still possible.
    #[test]
    fn a_failed_backup_leaves_the_plan_unchanged_and_can_be_tried_again() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("backup-plan.json");
        let before = plan(false);
        before.store(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let fixture = Fixture::default();
        fixture
            .backup_outcomes
            .borrow_mut()
            .push_back(Some(Error::BackupFolder));
        let mut backups = session(Some(before), path.clone(), None);
        backups.at_quit(TODAY, &fixture, now());
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert_eq!(settle(&mut backups, &fixture), Step::Continue);
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Failed(Error::BackupFolder)
        ));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        // Enter tries again with the same passphrase, without asking for it.
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert!(matches!(
            settle(&mut backups, &fixture),
            Step::Quit(BackupNote::Saved { .. })
        ));
        assert_eq!(fixture.backup_passphrases.borrow().len(), 2);
        assert!(!stored(&path).is_due(TODAY));
        // Quitting after a failure says so.
        let mut backups = backups_with_passphrase(&fixture);
        fixture
            .backup_outcomes
            .borrow_mut()
            .push_back(Some(Error::BackupRegistry));
        backups.now(TODAY, &fixture, now());
        settle(&mut backups, &fixture);
        assert_eq!(
            backups.abandon(TODAY),
            Some(BackupNote::Failed(Error::BackupRegistry))
        );
        assert!(backups.flow().is_none());
    }

    /// A session whose passphrase is known, with a folder, whose last backup counted for the
    /// day before, so today's is still due.
    fn backups_with_passphrase(fixture: &Fixture) -> Backups {
        let mut backups = session(Some(plan(false)), PathBuf::new(), None);
        backups.now("2026-12-02", fixture, now());
        type_text(&mut backups, PASSPHRASE, fixture);
        backups.input(key(KeyCode::Enter), fixture, now());
        type_text(&mut backups, PASSPHRASE, fixture);
        backups.input(key(KeyCode::Enter), fixture, now());
        settle(&mut backups, fixture);
        fixture.backup_passphrases.borrow_mut().clear();
        backups
    }

    /// terminal-journal — Daily backup at quit / No backup folder, and an unreadable plan:
    /// nothing is made, the reason is given, and the plan is never written.
    #[test]
    fn no_folder_or_unreadable_settings_make_no_backup_and_write_nothing() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("backup-plan.json");
        let fixture = Fixture::default();
        let mut backups = session(Some(BackupPlan::default()), path.clone(), None);
        assert_eq!(
            backups.at_quit(TODAY, &fixture, now()),
            Step::Quit(BackupNote::NotSetUp)
        );
        assert_eq!(
            backups.now(TODAY, &fixture, now()),
            Step::Back(Some(NOT_SET_UP.to_owned()))
        );
        let mut backups = session(None, path.clone(), None);
        assert_eq!(
            backups.at_quit(TODAY, &fixture, now()),
            Step::Quit(BackupNote::SettingsUnreadable)
        );
        assert_eq!(
            backups.now(TODAY, &fixture, now()),
            Step::Back(Some(SETTINGS_UNREADABLE.to_owned()))
        );
        assert!(!path.exists());
        assert!(fixture.backup_passphrases.borrow().is_empty());
        // A backup already made today, by Through the Days or diary, is not made again.
        let done = BackupPlan {
            last_success_date: Some(TODAY.to_owned()),
            ..plan(false)
        };
        let mut backups = session(Some(done), path.clone(), None);
        assert_eq!(
            backups.at_quit(TODAY, &fixture, now()),
            Step::Quit(BackupNote::NotDue)
        );
        assert!(!path.exists());
    }

    /// Back up now runs whatever the schedule says, then returns to the journal.
    #[test]
    fn back_up_now_runs_even_when_todays_backup_is_done() {
        let fixture = Fixture::default();
        let done = BackupPlan {
            last_success_date: Some(TODAY.to_owned()),
            ..plan(false)
        };
        let mut backups = session(Some(done), PathBuf::new(), None);
        assert_eq!(backups.now(TODAY, &fixture, now()), Step::Continue);
        assert_eq!(backups.flow().unwrap().purpose(), Purpose::Now);
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        type_text(&mut backups, PASSPHRASE, &fixture);
        backups.input(key(KeyCode::Enter), &fixture, now());
        let Step::Back(Some(text)) = settle(&mut backups, &fixture) else {
            panic!("Back up now returns to the journal");
        };
        assert!(text.starts_with("Backup saved."), "{text}");
        // The plan path is empty here, so the success could not be stored, and says so.
        assert!(text.contains("could not record it"), "{text}");
        // The next one uses the session's passphrase without asking.
        assert_eq!(backups.now(TODAY, &fixture, now()), Step::Continue);
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Publishing { .. }
        ));
        assert!(matches!(
            settle(&mut backups, &fixture),
            Step::Back(Some(_))
        ));
        // A passphrase that breaks the rule, from an older remembered one, is asked for again.
        fixture
            .backup_outcomes
            .borrow_mut()
            .push_back(Some(Error::Passphrase));
        backups.now(TODAY, &fixture, now());
        settle(&mut backups, &fixture);
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Failed(Error::Passphrase)
        ));
        backups.input(key(KeyCode::Enter), &fixture, now());
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Passphrase(_)
        ));
        assert!(!backups.has_passphrase());
    }

    /// Quitting while the backup is being made leaves it unfinished and the plan unchanged.
    #[test]
    fn quitting_during_a_backup_leaves_it_unmade() {
        let fixture = Fixture::default();
        let mut backups = backups_with_passphrase(&fixture);
        fixture.backup_held.set(true);
        backups.now(TODAY, &fixture, now());
        assert!(matches!(
            backups.flow().unwrap().stage(),
            Stage::Publishing { .. }
        ));
        // Keys wait for the backup.
        assert_eq!(
            backups.input(key(KeyCode::Esc), &fixture, now()),
            Step::Continue
        );
        assert_eq!(backups.abandon(TODAY), Some(BackupNote::Skipped));
        // After today's backup was made, quitting during another says nothing more.
        let fixture = Fixture::default();
        let mut backups = backups_with_passphrase(&fixture);
        backups.now(TODAY, &fixture, now());
        assert!(matches!(
            settle(&mut backups, &fixture),
            Step::Back(Some(_))
        ));
        assert_eq!(backups.abandon(TODAY), None);
    }

    /// terminal-journal — Development isolation: development builds read the development
    /// Keychain item, never the installed app's.
    #[test]
    fn development_builds_use_the_development_keychain_item() {
        assert_eq!(PASSPHRASE_ITEM, BACKUP_PASSPHRASE);
        let service = PASSPHRASE_ITEM.service;
        if cfg!(debug_assertions) {
            assert_eq!(service, "com.throughthedays.app.dev.backup");
        } else {
            assert_eq!(service, "com.throughthedays.app.backup");
        }
    }

    #[test]
    fn the_closing_notes_quote_no_journal_content() {
        assert_eq!(BackupNote::NotDue.message(), None);
        assert_eq!(
            BackupNote::Saved {
                retention_warning: false,
                recorded: true
            }
            .message()
            .as_deref(),
            Some("Today’s backup was saved.")
        );
        assert!(
            BackupNote::Failed(Error::BackupFolder)
                .message()
                .unwrap()
                .contains("The backup folder is not available or can't be written to.")
        );
        assert!(BackupNote::NotSetUp.message().unwrap().contains(NOT_SET_UP));
    }
}
