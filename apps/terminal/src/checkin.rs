//! The check-in in the terminal: the desktop's optional questions for the entry's slot, writing
//! depth and Gentle view, one stage at a time.
//!
//! The stages and their order are the desktop's (`rules::check_in_stages`); Quick Check-in asks
//! only for mood and energy, and while scores are hidden no score is asked. Tab and Shift-Tab
//! move through the questions of a stage and on to the next or previous stage; Page Down and
//! Page Up, or Control-N and Control-P, move a whole stage. Moving records nothing.
//!
//! As on the desktop, every answer is saved as its own value: a cleared score is saved as no
//! answer, never as 0; searching for an emotion saves nothing; choosing a word saves it and
//! Clear removes it alone. The first change creates the draft. A small win or an activity typed
//! in an add field is part of the entry from its first character, and Enter, or leaving the
//! field, keeps it and empties the field for the next one. Changes are saved after a quiet
//! moment, when the person leaves the check-in and on quit; a save carries the entry's writing
//! as it is stored, so writing that is read-only in the terminal stays exactly as it was.

use crate::{
    autosave::{Autosave, SaveFailure},
    editor::{Editor, Outcome, is_hidden_control},
    rules::{self, ACTION_CATEGORIES, Scale, Stage, StageId},
};
use chrono::{DateTime, Utc};
use journal_core::{Action, Depth, Emotion, Entry, Slot, Win, emotion_vocabulary};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use uuid::Uuid;

/// A self-report score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    Mood,
    Energy,
    Pride,
    Progress,
}

impl Score {
    pub fn scale(self) -> &'static Scale {
        match self {
            Self::Mood => &rules::MOOD_SCALE,
            Self::Energy => &rules::ENERGY_SCALE,
            Self::Pride => &rules::PRIDE_SCALE,
            Self::Progress => &rules::PROGRESS_SCALE,
        }
    }

    pub fn value(self, entry: &Entry) -> Option<i32> {
        match self {
            Self::Mood => entry.mood,
            Self::Energy => entry.energy,
            Self::Pride => entry.pride,
            Self::Progress => entry.progress,
        }
    }

    fn value_mut(self, entry: &mut Entry) -> &mut Option<i32> {
        match self {
            Self::Mood => &mut entry.mood,
            Self::Energy => &mut entry.energy,
            Self::Pride => &mut entry.pride,
            Self::Progress => &mut entry.progress,
        }
    }
}

/// A written answer of the check-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    Intention,
    NextStep,
    ProudOf,
    Helped,
    Learned,
    Difficulty,
}

impl Question {
    /// The desktop's label for the question in `slot`.
    pub fn label(self, slot: Slot) -> &'static str {
        match (self, slot) {
            (Self::Intention, _) => "What would I like to try today?",
            (Self::NextStep, Slot::Morning) => "One small step to try",
            (Self::NextStep, Slot::Evening) => "What's one small step I could take next?",
            (Self::ProudOf, _) => "What am I proud of?",
            (Self::Helped, _) => "What helped?",
            (Self::Learned, _) => "What did I learn?",
            (Self::Difficulty, _) => "What was difficult?",
        }
    }

    /// The desktop's hint under the question, if it has one.
    pub fn hint(self) -> Option<&'static str> {
        (self == Self::Intention)
            .then_some("An intention, not a promise. It's never counted as done.")
    }

    pub fn answer(self, entry: &Entry) -> &str {
        let reflection = &entry.reflection;
        match self {
            Self::Intention => &reflection.intention,
            Self::NextStep => &reflection.next_step,
            Self::ProudOf => &reflection.proud_of,
            Self::Helped => &reflection.helped,
            Self::Learned => &reflection.learned,
            Self::Difficulty => &reflection.difficulty,
        }
    }

    fn answer_mut(self, entry: &mut Entry) -> &mut String {
        let reflection = &mut entry.reflection;
        match self {
            Self::Intention => &mut reflection.intention,
            Self::NextStep => &mut reflection.next_step,
            Self::ProudOf => &mut reflection.proud_of,
            Self::Helped => &mut reflection.helped,
            Self::Learned => &mut reflection.learned,
            Self::Difficulty => &mut reflection.difficulty,
        }
    }
}

/// A question or control of a stage, in the order Tab reaches them. Positions count the small
/// wins and activities listed on screen, which leave out the one being typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Score(Score),
    /// The emotion search, with its results.
    EmotionSearch,
    /// The chosen emotion, which Clear removes.
    EmotionChosen,
    /// The person's own word for a feeling.
    AnotherEmotion,
    Answer(Question),
    /// The preset activities.
    Activities,
    /// An activity in the person's own words, which can be removed.
    OwnActivity(usize),
    /// "Something else": a new activity in the person's own words.
    NewActivity,
    /// The text of a small win.
    Win(usize),
    /// Whether a small win counts in future summaries.
    WinInsights(usize),
    WinRemove(usize),
    NewWin,
    /// "Nothing to add today", offered while there are no small wins.
    NothingToAdd,
    /// "Add as a small win": the pride answer becomes one small win.
    PromotePride,
}

impl Field {
    /// Whether the field takes typed text.
    pub fn is_text(self) -> bool {
        matches!(
            self,
            Self::EmotionSearch
                | Self::AnotherEmotion
                | Self::Answer(_)
                | Self::NewActivity
                | Self::Win(_)
                | Self::NewWin
        )
    }

    /// Whether the field's text is one line.
    fn is_single_line(self) -> bool {
        matches!(
            self,
            Self::EmotionSearch | Self::AnotherEmotion | Self::NewActivity | Self::NewWin
        )
    }
}

/// What the person asked of the check-in beyond its own answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Nothing,
    /// "Start writing", from the end of the check-in.
    Write,
}

/// The check-in of one entry.
pub struct CheckIn {
    slot: Slot,
    /// Quick Check-in: mood and energy only.
    quick: bool,
    show_scores: bool,
    stages: Vec<Stage>,
    /// The stage shown; the number of stages once the check-in is finished.
    stage: usize,
    /// The field with the keyboard, if the stage has one.
    focus: Option<Field>,
    /// Where the focus was among the stage's fields, for when its field goes away.
    position: usize,
    /// The answers on screen: the saved entry with the person's changes, or none before the
    /// first change.
    entry: Option<Entry>,
    /// What the first change starts from: a new draft of the slot.
    blank: Entry,
    /// The entry as last saved, or as opened.
    saved: Option<Entry>,
    dirty: bool,
    autosave: Autosave,
    /// The focused text field.
    editor: Option<Editor>,
    /// The emotion search, kept while the person moves through the stage.
    query: String,
    /// The emotion result under the cursor.
    highlight: usize,
    /// The preset activity under the cursor.
    chip: usize,
    /// The small win and the activity being typed in the add fields.
    typing_win: Option<String>,
    typing_action: Option<String>,
    /// "Nothing to add today" was pressed.
    nothing_to_add: bool,
    /// A score was just given 1, so a 0 makes it 10.
    ten: bool,
}

impl CheckIn {
    /// The check-in of the slot's `saved` entry, or of a `blank` draft not created yet. Quick
    /// Check-in asks only for scores, so with scores hidden it has no questions: `None`.
    pub fn new(saved: Option<Entry>, blank: Entry, show_scores: bool) -> Option<Self> {
        let values = saved.as_ref().unwrap_or(&blank);
        let quick = values.depth == Depth::Quick;
        if quick && !show_scores {
            return None;
        }
        // Decided when the check-in opens, so clearing the answer never pulls the stage away.
        let intention = !is_blank(&values.reflection.intention);
        let stages = if quick {
            vec![Stage {
                id: StageId::Feeling,
                title: "How am I feeling?",
            }]
        } else {
            rules::check_in_stages(values.slot, show_scores, intention)
        };
        let mut check_in = Self {
            slot: values.slot,
            quick,
            show_scores,
            stages,
            stage: 0,
            focus: None,
            position: 0,
            entry: saved.clone(),
            blank,
            saved,
            dirty: false,
            autosave: Autosave::default(),
            editor: None,
            query: String::new(),
            highlight: 0,
            chip: 0,
            typing_win: None,
            typing_action: None,
            nothing_to_add: false,
            ten: false,
        };
        let first = check_in.fields().first().copied();
        check_in.set_focus(first);
        Some(check_in)
    }

    /// The answers on screen.
    pub fn values(&self) -> &Entry {
        self.entry.as_ref().unwrap_or(&self.blank)
    }

    pub fn slot(&self) -> Slot {
        self.slot
    }

    pub fn is_quick(&self) -> bool {
        self.quick
    }

    pub fn show_scores(&self) -> bool {
        self.show_scores
    }

    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }

    /// The position of the stage shown, which is the number of stages once finished.
    pub fn stage_index(&self) -> usize {
        self.stage
    }

    /// The stage shown, or none once the check-in is finished.
    pub fn stage(&self) -> Option<Stage> {
        self.stages.get(self.stage).copied()
    }

    pub fn focus(&self) -> Option<Field> {
        self.focus
    }

    /// The focused text field.
    pub fn editor(&self) -> Option<&Editor> {
        self.editor.as_ref()
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    /// The emotion result under the cursor.
    pub fn highlight(&self) -> usize {
        self.highlight
    }

    /// The preset activity under the cursor.
    pub fn chip(&self) -> usize {
        self.chip
    }

    pub fn nothing_to_add(&self) -> bool {
        self.nothing_to_add
    }

    /// The emotions matching the search, in the catalogue's order: every emotion whose word
    /// contains the search, ignoring case and surrounding spaces, or the whole catalogue for an
    /// empty search.
    pub fn results(&self) -> Vec<&'static Emotion> {
        search_emotions(&self.query)
    }

    /// The small wins listed on screen: all but the one being typed.
    pub fn listed_wins(&self) -> Vec<&Win> {
        self.values()
            .wins
            .iter()
            .filter(|win| Some(&win.id) != self.typing_win.as_ref())
            .collect()
    }

    /// The activities in the person's own words listed on screen: all but the one being typed.
    pub fn own_activities(&self) -> Vec<&Action> {
        self.values()
            .actions
            .iter()
            .filter(|action| {
                action.category.is_empty() && Some(&action.id) != self.typing_action.as_ref()
            })
            .collect()
    }

    /// Whether the pride answer is already a small win.
    pub fn pride_promoted(&self) -> bool {
        has_pride_win(self.values())
    }

    /// Whether a text field holds characters the terminal cannot show, so that it can only be
    /// changed in the desktop app.
    pub fn is_locked(&self, field: Field) -> bool {
        self.stored_text(field)
            .is_some_and(|text| text.chars().any(is_hidden_control))
    }

    /// Whether the focused small win's text is empty: it is not saved without words.
    pub fn blank_win(&self) -> bool {
        matches!(self.focus, Some(Field::Win(_)))
            && self
                .editor
                .as_ref()
                .is_some_and(|editor| is_blank(&editor.text()))
    }

    /// The fields of the stage shown, in Tab order.
    pub fn fields(&self) -> Vec<Field> {
        let Some(stage) = self.stage() else {
            return Vec::new();
        };
        let values = self.values();
        let mut fields = Vec::new();
        match stage.id {
            StageId::Feeling => {
                if self.show_scores {
                    fields.extend([Field::Score(Score::Mood), Field::Score(Score::Energy)]);
                }
                if !self.quick {
                    fields.push(Field::EmotionSearch);
                    if emotion_vocabulary().emotion(&values.emotion).is_some() {
                        fields.push(Field::EmotionChosen);
                    }
                    fields.push(Field::AnotherEmotion);
                }
            }
            StageId::Intention => {
                fields.push(Field::Answer(Question::Intention));
                // In the Evening, the next step and activities have their own stages.
                if self.slot == Slot::Morning {
                    fields.push(Field::Answer(Question::NextStep));
                    self.activity_fields(&mut fields);
                }
            }
            StageId::Actions => self.activity_fields(&mut fields),
            StageId::Wins => {
                for index in 0..self.listed_wins().len() {
                    fields.extend([
                        Field::Win(index),
                        Field::WinInsights(index),
                        Field::WinRemove(index),
                    ]);
                }
                fields.push(Field::NewWin);
                if values.wins.is_empty() {
                    fields.push(Field::NothingToAdd);
                }
                fields.extend([Field::Answer(Question::ProudOf), Field::PromotePride]);
                if self.show_scores {
                    fields.push(Field::Score(Score::Pride));
                }
            }
            StageId::Progress => fields.push(Field::Score(Score::Progress)),
            StageId::Reflect => fields.extend([
                Field::Answer(Question::Helped),
                Field::Answer(Question::Learned),
            ]),
            StageId::Difficult => {
                fields.push(Field::Answer(Question::Difficulty));
                if self.slot == Slot::Evening {
                    fields.push(Field::Answer(Question::NextStep));
                }
            }
        }
        fields
    }

    fn activity_fields(&self, fields: &mut Vec<Field>) {
        fields.push(Field::Activities);
        fields.extend((0..self.own_activities().len()).map(Field::OwnActivity));
        fields.push(Field::NewActivity);
    }

    // -- Saving -------------------------------------------------------------------------------

    /// Whether answers changed since they were last saved.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn failure(&self) -> Option<SaveFailure> {
        self.autosave.failure()
    }

    /// Whether the answers should be saved now; see `Autosave::due`.
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        self.autosave.due(self.dirty, now)
    }

    /// The entry to save: the answers, when they differ from what is saved. Answers changed and
    /// changed back are not saved again.
    pub fn unsaved(&self) -> Option<Entry> {
        self.entry
            .as_ref()
            .filter(|entry| self.dirty && self.saved.as_ref() != Some(*entry))
            .cloned()
    }

    /// Records that the answers on screen are saved as `stored`.
    pub fn mark_saved(&mut self, stored: Option<Entry>) {
        if let Some(stored) = stored {
            self.entry = Some(stored.clone());
            self.saved = Some(stored);
        }
        self.dirty = false;
        self.autosave.mark_saved();
    }

    pub fn mark_failed(&mut self, failure: SaveFailure) {
        self.autosave.mark_failed(failure);
    }

    /// Shows the `saved` entry instead of the answers typed, after a conflict.
    pub fn reload(&mut self, saved: Option<Entry>) {
        self.entry.clone_from(&saved);
        self.saved = saved;
        self.dirty = false;
        self.autosave = Autosave::default();
        self.typing_win = None;
        self.typing_action = None;
        self.nothing_to_add = false;
        self.editor = None;
        let focus = self.focus;
        self.set_focus(focus);
        self.refocus();
    }

    // -- Keys ---------------------------------------------------------------------------------

    /// Applies a key.
    pub fn input(&mut self, key: KeyEvent, now: DateTime<Utc>) -> Request {
        if key.kind == KeyEventKind::Release {
            return Request::Nothing;
        }
        let ten = std::mem::take(&mut self.ten);
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Tab => self.next(),
            KeyCode::BackTab => self.previous(),
            KeyCode::PageDown => self.move_stage(1),
            KeyCode::PageUp => self.move_stage(-1),
            KeyCode::Char('n') if control => self.move_stage(1),
            KeyCode::Char('p') if control => self.move_stage(-1),
            _ => {
                let Some(field) = self.focus else {
                    let plain = !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
                    return if plain && key.code == KeyCode::Enter {
                        Request::Write
                    } else {
                        Request::Nothing
                    };
                };
                let used = if field.is_text() {
                    self.type_in(field, key, now)
                } else if key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                {
                    false
                } else {
                    self.press(field, key.code, ten, now)
                };
                if !used {
                    match key.code {
                        KeyCode::Up => self.step(-1),
                        KeyCode::Down => self.step(1),
                        _ => {}
                    }
                }
            }
        }
        self.refocus();
        Request::Nothing
    }

    /// Inserts pasted text in the focused text field.
    pub fn paste(&mut self, text: &str, now: DateTime<Utc>) {
        let Some(field) = self.focus.filter(|field| !self.is_locked(*field)) else {
            return;
        };
        if self
            .editor
            .as_mut()
            .is_some_and(|editor| editor.paste(text))
        {
            self.typed(field, now);
        }
        self.refocus();
    }

    /// A key in a text field; returns whether the field used it.
    fn type_in(&mut self, field: Field, key: KeyEvent, now: DateTime<Utc>) -> bool {
        let plain = !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        match (field, key.code) {
            (Field::EmotionSearch, KeyCode::Up) if plain => {
                self.highlight = self.highlight.saturating_sub(1);
                return true;
            }
            (Field::EmotionSearch, KeyCode::Down) if plain => {
                let last = self.results().len().saturating_sub(1);
                self.highlight = (self.highlight + 1).min(last);
                return true;
            }
            (Field::EmotionSearch, KeyCode::Enter) if plain => {
                if let Some(emotion) = self.results().get(self.highlight) {
                    let id = emotion.id.clone();
                    self.change(now, |entry| replace(&mut entry.emotion, id));
                }
                return true;
            }
            (Field::NewWin | Field::NewActivity, KeyCode::Enter) if plain => {
                self.finish(field);
                return true;
            }
            _ => {}
        }
        if self.is_locked(field) {
            // Only moving on is possible.
            return !matches!(key.code, KeyCode::Up | KeyCode::Down);
        }
        let Some(editor) = self.editor.as_mut() else {
            return false;
        };
        match editor.input(key) {
            Outcome::Ignored => false,
            Outcome::Moved => true,
            Outcome::Changed => {
                self.typed(field, now);
                true
            }
        }
    }

    /// Records the focused field's text in the answers.
    fn typed(&mut self, field: Field, now: DateTime<Utc>) {
        let Some(text) = self.editor.as_ref().map(Editor::text) else {
            return;
        };
        match field {
            Field::EmotionSearch => {
                self.query = text;
                self.highlight = 0;
            }
            Field::AnotherEmotion => {
                self.change(now, |entry| replace(&mut entry.another_emotion, text));
            }
            Field::Answer(question) => {
                self.change(now, |entry| replace(question.answer_mut(entry), text));
            }
            Field::Win(index) => {
                // A win is never saved without words; its last words stay until it is removed.
                if let Some(id) = self.listed_win_id(index).filter(|_| !is_blank(&text)) {
                    self.change(now, |entry| {
                        entry
                            .wins
                            .iter_mut()
                            .find(|win| win.id == id)
                            .is_some_and(|win| replace(&mut win.text, text))
                    });
                }
            }
            Field::NewWin => {
                let typing = self.typing_win.clone();
                self.typing_win = self.change_typed(now, typing, text, |entry, id, text| {
                    write_item(
                        &mut entry.wins,
                        id,
                        text,
                        |win| &mut win.text,
                        |id, text| Win {
                            id,
                            text,
                            origin: "manual".to_owned(),
                            include_in_insights: true,
                        },
                        |win| &win.id,
                    )
                });
                if self.typing_win.is_some() {
                    self.nothing_to_add = false;
                }
            }
            Field::NewActivity => {
                let typing = self.typing_action.clone();
                self.typing_action = self.change_typed(now, typing, text, |entry, id, text| {
                    write_item(
                        &mut entry.actions,
                        id,
                        text,
                        |action| &mut action.text,
                        |id, text| Action {
                            id,
                            text,
                            category: String::new(),
                        },
                        |action| &action.id,
                    )
                });
            }
            _ => {}
        }
    }

    /// Writes the item typed in an add field from its first character, or removes it when the
    /// field is emptied; returns the identifier of the item being typed.
    fn change_typed(
        &mut self,
        now: DateTime<Utc>,
        typing: Option<String>,
        text: String,
        write: impl FnOnce(&mut Entry, String, String) -> bool,
    ) -> Option<String> {
        if is_blank(&text) {
            if let Some(id) = typing {
                self.change(now, |entry| {
                    let before = entry.wins.len() + entry.actions.len();
                    entry.wins.retain(|win| win.id != id);
                    entry.actions.retain(|action| action.id != id);
                    entry.wins.len() + entry.actions.len() != before
                });
            }
            return None;
        }
        let id = typing.unwrap_or_else(new_id);
        let written = id.clone();
        self.change(now, |entry| write(entry, written, text));
        Some(id)
    }

    /// Keeps the item typed in an add field and empties the field for the next one.
    fn finish(&mut self, field: Field) {
        let finished = match field {
            Field::NewWin => self.typing_win.take(),
            Field::NewActivity => self.typing_action.take(),
            _ => None,
        };
        if finished.is_some() && self.focus == Some(field) {
            self.editor = Some(new_editor(field, ""));
        }
    }

    /// A key on a score, choice or button; returns whether the field used it.
    fn press(&mut self, field: Field, code: KeyCode, ten: bool, now: DateTime<Utc>) -> bool {
        let activate = matches!(code, KeyCode::Enter | KeyCode::Char(' '));
        let remove = matches!(code, KeyCode::Enter | KeyCode::Delete | KeyCode::Backspace);
        match field {
            Field::Score(score) => self.score_key(score, code, ten, now),
            Field::EmotionChosen if remove => {
                self.change(now, |entry| replace(&mut entry.emotion, String::new()));
                true
            }
            Field::Activities => match code {
                KeyCode::Left => {
                    self.chip = self.chip.saturating_sub(1);
                    true
                }
                KeyCode::Right => {
                    self.chip = (self.chip + 1).min(ACTION_CATEGORIES.len() - 1);
                    true
                }
                KeyCode::Home => {
                    self.chip = 0;
                    true
                }
                KeyCode::End => {
                    self.chip = ACTION_CATEGORIES.len() - 1;
                    true
                }
                _ if activate => {
                    let category = ACTION_CATEGORIES[self.chip.min(ACTION_CATEGORIES.len() - 1)];
                    self.change(now, |entry| toggle_category(entry, category));
                    true
                }
                _ => false,
            },
            // After a removal the add field takes the keyboard, so that a second key never
            // removes the next item by surprise.
            Field::OwnActivity(index) if remove => {
                if let Some(id) = self
                    .own_activities()
                    .get(index)
                    .map(|action| action.id.clone())
                {
                    self.change(now, |entry| {
                        remove_by_id(&mut entry.actions, &id, |a| &a.id)
                    });
                    self.focus_on(Some(Field::NewActivity));
                }
                true
            }
            Field::WinInsights(index) if activate => {
                if let Some(id) = self.listed_win_id(index) {
                    self.change(now, |entry| {
                        entry
                            .wins
                            .iter_mut()
                            .find(|win| win.id == id)
                            .is_some_and(|win| {
                                win.include_in_insights = !win.include_in_insights;
                                true
                            })
                    });
                }
                true
            }
            Field::WinRemove(index) if remove => {
                if let Some(id) = self.listed_win_id(index) {
                    self.change(now, |entry| {
                        remove_by_id(&mut entry.wins, &id, |win| &win.id)
                    });
                    self.focus_on(Some(Field::NewWin));
                }
                true
            }
            Field::NothingToAdd if activate => {
                self.nothing_to_add = true;
                true
            }
            Field::PromotePride if activate => {
                self.change(now, promote_pride);
                true
            }
            _ => false,
        }
    }

    /// Digits give a score directly, 1 then 0 gives 10, ← and → step through the scale, Home and
    /// End go to its ends, and Delete or Backspace clears it. From no answer, → starts at the
    /// lowest value and ← at the highest.
    fn score_key(&mut self, score: Score, code: KeyCode, ten: bool, now: DateTime<Utc>) -> bool {
        let scale = score.scale();
        let current = score.value(self.values());
        let wanted = match code {
            KeyCode::Char(digit @ '0'..='9') => {
                let value = i32::try_from(digit.to_digit(10).unwrap_or(0)).unwrap_or(0);
                let value = if value == 0 && ten && current == Some(1) {
                    10
                } else {
                    value
                };
                self.ten = value == 1;
                if !(scale.min..=scale.max).contains(&value) {
                    return true;
                }
                Some(value)
            }
            KeyCode::Left => Some(current.map_or(scale.max, |value| (value - 1).max(scale.min))),
            KeyCode::Right => Some(current.map_or(scale.min, |value| (value + 1).min(scale.max))),
            KeyCode::Home => Some(scale.min),
            KeyCode::End => Some(scale.max),
            KeyCode::Delete | KeyCode::Backspace => None,
            _ => return false,
        };
        self.change(now, |entry| {
            let value = score.value_mut(entry);
            let changed = *value != wanted;
            *value = wanted;
            changed
        });
        true
    }

    /// Applies a change to the answers, creating the draft on the first one. A change that
    /// changes nothing creates nothing.
    fn change(&mut self, now: DateTime<Utc>, apply: impl FnOnce(&mut Entry) -> bool) {
        let changed = match self.entry.as_mut() {
            Some(entry) => apply(entry),
            None => {
                let mut entry = self.blank.clone();
                let changed = apply(&mut entry);
                if changed {
                    self.entry = Some(entry);
                }
                changed
            }
        };
        if changed {
            self.dirty = true;
            self.autosave.edited(now);
        }
    }

    // -- Moving -------------------------------------------------------------------------------

    fn next(&mut self) {
        let fields = self.fields();
        match self.position_in(&fields).map(|position| position + 1) {
            Some(position) if position < fields.len() => self.focus_on(Some(fields[position])),
            // Quick Check-in has one stage and no end.
            _ if self.quick => self.focus_on(fields.first().copied()),
            _ => self.go_to_stage(self.stage + 1, false),
        }
    }

    fn previous(&mut self) {
        let fields = self.fields();
        match self
            .position_in(&fields)
            .and_then(|position| position.checked_sub(1))
        {
            Some(position) => self.focus_on(Some(fields[position])),
            None if self.quick => self.focus_on(fields.last().copied()),
            None if self.stage > 0 => self.go_to_stage(self.stage - 1, true),
            None => {}
        }
    }

    /// ↑ and ↓ outside text: the previous or next question of the stage.
    fn step(&mut self, by: isize) {
        let fields = self.fields();
        let Some(position) = self.position_in(&fields) else {
            return;
        };
        if let Some(field) = position
            .checked_add_signed(by)
            .and_then(|position| fields.get(position))
        {
            self.focus_on(Some(*field));
        }
    }

    fn move_stage(&mut self, by: isize) {
        if self.quick {
            return;
        }
        if let Some(stage) = self
            .stage
            .checked_add_signed(by)
            .filter(|stage| *stage <= self.stages.len())
        {
            self.go_to_stage(stage, false);
        }
    }

    /// Shows stage `stage`, at its first question or its last.
    fn go_to_stage(&mut self, stage: usize, last: bool) {
        self.leave_focus();
        self.stage = stage.min(self.stages.len());
        let fields = self.fields();
        let field = if last { fields.last() } else { fields.first() };
        self.set_focus(field.copied());
    }

    fn focus_on(&mut self, field: Option<Field>) {
        if field != self.focus {
            self.leave_focus();
            self.set_focus(field);
        }
    }

    /// Leaving an add field keeps what was typed in it.
    fn leave_focus(&mut self) {
        if let Some(field @ (Field::NewWin | Field::NewActivity)) = self.focus {
            self.finish(field);
        }
        self.editor = None;
    }

    fn set_focus(&mut self, field: Option<Field>) {
        let fields = self.fields();
        self.position = field
            .and_then(|field| fields.iter().position(|shown| *shown == field))
            .unwrap_or(0);
        self.focus = field;
        self.editor = field
            .filter(|field| field.is_text() && !self.is_locked(*field))
            .map(|field| new_editor(field, &self.editor_text(field)));
    }

    /// Keeps the focus on the stage's fields when its field went away, for example a removed
    /// small win: the field now at its place takes it.
    fn refocus(&mut self) {
        let fields = self.fields();
        if self.focus.is_some_and(|field| fields.contains(&field)) || self.focus.is_none() {
            if let Some(position) = self.position_in(&fields) {
                self.position = position;
            }
            return;
        }
        let field = fields
            .get(self.position.min(fields.len().saturating_sub(1)))
            .copied();
        self.editor = None;
        self.set_focus(field);
    }

    fn position_in(&self, fields: &[Field]) -> Option<usize> {
        let focus = self.focus?;
        fields.iter().position(|field| *field == focus)
    }

    /// What a text field starts from when it takes the focus.
    fn editor_text(&self, field: Field) -> String {
        match field {
            Field::EmotionSearch => self.query.clone(),
            Field::NewWin | Field::NewActivity => String::new(),
            _ => self.stored_text(field).unwrap_or_default().to_owned(),
        }
    }

    /// The saved text a text field edits.
    fn stored_text(&self, field: Field) -> Option<&str> {
        let values = self.values();
        match field {
            Field::AnotherEmotion => Some(&values.another_emotion),
            Field::Answer(question) => Some(question.answer(values)),
            Field::Win(index) => self.listed_wins().get(index).map(|win| win.text.as_str()),
            _ => None,
        }
    }

    fn listed_win_id(&self, index: usize) -> Option<String> {
        self.listed_wins().get(index).map(|win| win.id.clone())
    }
}

fn new_editor(field: Field, text: &str) -> Editor {
    let editor = if field.is_single_line() {
        Editor::single_line(text)
    } else {
        Editor::new(text)
    };
    match field {
        Field::EmotionSearch => editor.with_placeholder("Find a word…"),
        _ => editor,
    }
}

/// The emotions whose word contains `query`, ignoring case and surrounding spaces, in the
/// catalogue's order; the whole catalogue for an empty query.
pub fn search_emotions(query: &str) -> Vec<&'static Emotion> {
    let query = query.trim().to_lowercase();
    emotion_vocabulary()
        .emotions
        .iter()
        .filter(|emotion| emotion.label.to_lowercase().contains(&query))
        .collect()
}

/// The desktop's `isBlank`: nothing but white space.
pub fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

fn replace(target: &mut String, value: String) -> bool {
    if *target == value {
        return false;
    }
    *target = value;
    true
}

/// Gives the item `id` the text `text`, adding it when it is new.
fn write_item<T>(
    items: &mut Vec<T>,
    id: String,
    text: String,
    text_of: impl Fn(&mut T) -> &mut String,
    create: impl FnOnce(String, String) -> T,
    id_of: impl Fn(&T) -> &String,
) -> bool {
    match items.iter_mut().find(|item| *id_of(item) == id) {
        Some(item) => replace(text_of(item), text),
        None => {
            items.push(create(id, text));
            true
        }
    }
}

fn remove_by_id<T>(items: &mut Vec<T>, id: &str, id_of: impl Fn(&T) -> &String) -> bool {
    let before = items.len();
    items.retain(|item| id_of(item) != id);
    items.len() != before
}

/// A preset activity is added once, or removed with every activity of its category.
fn toggle_category(entry: &mut Entry, category: rules::ActionCategory) -> bool {
    if entry
        .actions
        .iter()
        .any(|action| action.category == category.id)
    {
        entry
            .actions
            .retain(|action| action.category != category.id);
    } else {
        entry.actions.push(Action {
            id: new_id(),
            text: category.label.to_owned(),
            category: category.id.to_owned(),
        });
    }
    true
}

fn has_pride_win(entry: &Entry) -> bool {
    entry.wins.iter().any(|win| win.origin == "pride")
}

/// "Add as a small win": the pride answer becomes one linked small win. A second request adds
/// nothing, as on the desktop.
fn promote_pride(entry: &mut Entry) -> bool {
    if is_blank(&entry.reflection.proud_of) || has_pride_win(entry) {
        return false;
    }
    entry.wins.push(Win {
        id: new_id(),
        text: entry.reflection.proud_of.clone(),
        origin: "pride".to_owned(),
        include_in_insights: true,
    });
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]
mod tests {
    use super::{CheckIn, Field, Question, Request, Score, search_emotions};
    use crate::autosave::AUTOSAVE_DELAY;
    use chrono::{DateTime, Utc};
    use journal_core::{Depth, Entry, Slot};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn now() -> DateTime<Utc> {
        "2026-12-04T09:00:00Z".parse().unwrap()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn blank(slot: Slot, depth: Depth) -> Entry {
        Entry::draft_in("2026-12-04", slot, "Europe/Paris", depth)
    }

    fn open(slot: Slot) -> CheckIn {
        CheckIn::new(None, blank(slot, Depth::Daily), true).unwrap()
    }

    fn press(check_in: &mut CheckIn, codes: &[KeyCode]) {
        for code in codes {
            check_in.input(key(*code), now());
        }
    }

    fn type_text(check_in: &mut CheckIn, text: &str) {
        for character in text.chars() {
            check_in.input(key(KeyCode::Char(character)), now());
        }
    }

    /// Tabs on, then back, until `field` has the keyboard.
    fn go_to(check_in: &mut CheckIn, field: Field) {
        for code in [KeyCode::Tab, KeyCode::BackTab] {
            for _ in 0..40 {
                if check_in.focus() == Some(field) {
                    return;
                }
                press(check_in, &[code]);
            }
        }
        panic!("{field:?} was never reached");
    }

    fn stage_ids(check_in: &CheckIn) -> Vec<&'static str> {
        check_in
            .stages()
            .iter()
            .map(|stage| stage.id.as_str())
            .collect()
    }

    /// terminal-journal — Complete check-in in the terminal / Unanswered stays unanswered.
    #[test]
    fn a_cleared_score_is_no_answer_never_zero() {
        let mut saved = blank(Slot::Morning, Depth::Daily);
        saved.mood = Some(6);
        saved.revision = 1;
        let mut check_in =
            CheckIn::new(Some(saved), blank(Slot::Morning, Depth::Daily), true).unwrap();
        assert_eq!(check_in.focus(), Some(Field::Score(Score::Mood)));
        press(&mut check_in, &[KeyCode::Delete, KeyCode::Tab]);
        let entry = check_in.unsaved().unwrap();
        assert_eq!((entry.mood, entry.energy), (None, None));
        // Clearing what is already unanswered changes nothing.
        press(&mut check_in, &[KeyCode::Backspace]);
        assert_eq!(check_in.unsaved().unwrap(), entry);
    }

    #[test]
    fn scores_take_digits_arrows_and_ten_within_their_scale() {
        let mut check_in = open(Slot::Morning);
        let mood = |check_in: &CheckIn| check_in.values().mood;
        press(&mut check_in, &[KeyCode::Char('7')]);
        assert_eq!(mood(&check_in), Some(7));
        press(&mut check_in, &[KeyCode::Char('1'), KeyCode::Char('0')]);
        assert_eq!(mood(&check_in), Some(10));
        press(&mut check_in, &[KeyCode::Right, KeyCode::Left]);
        assert_eq!(mood(&check_in), Some(9));
        press(&mut check_in, &[KeyCode::Home]);
        assert_eq!(mood(&check_in), Some(0));
        press(&mut check_in, &[KeyCode::Delete]);
        assert_eq!(mood(&check_in), None);
        // From no answer, → starts at the lowest value and ← at the highest.
        press(&mut check_in, &[KeyCode::Right]);
        assert_eq!(mood(&check_in), Some(0));
        press(&mut check_in, &[KeyCode::Delete, KeyCode::Left]);
        assert_eq!(mood(&check_in), Some(10));
        // Pride runs from 1 to 10: 0 alone is not a value.
        go_to(&mut check_in, Field::Score(Score::Pride));
        press(&mut check_in, &[KeyCode::Char('0')]);
        assert_eq!(check_in.values().pride, None);
        press(&mut check_in, &[KeyCode::Char('1'), KeyCode::Char('0')]);
        assert_eq!(check_in.values().pride, Some(10));
    }

    /// terminal-journal — Complete check-in in the terminal / Emotion search.
    #[test]
    fn searching_saves_nothing_and_clear_keeps_scores_and_the_own_word() {
        let mut check_in = open(Slot::Evening);
        go_to(&mut check_in, Field::EmotionSearch);
        type_text(&mut check_in, " CAL ");
        assert_eq!(check_in.query(), " CAL ");
        let found: Vec<&str> = check_in
            .results()
            .iter()
            .map(|emotion| emotion.id.as_str())
            .collect();
        assert_eq!(found, ["calm"]);
        assert!(!check_in.is_dirty());
        assert!(check_in.unsaved().is_none());
        press(&mut check_in, &[KeyCode::Enter]);
        assert_eq!(check_in.values().emotion, "calm");
        assert!(check_in.fields().contains(&Field::EmotionChosen));
        go_to(&mut check_in, Field::AnotherEmotion);
        type_text(&mut check_in, "apaisée");
        check_in.input(key(KeyCode::BackTab), now());
        assert_eq!(check_in.focus(), Some(Field::EmotionChosen));
        press(&mut check_in, &[KeyCode::Enter]);
        let entry = check_in.unsaved().unwrap();
        assert_eq!(entry.emotion, "");
        assert_eq!(entry.another_emotion, "apaisée");
        // The search stays while the person moves through the stage.
        assert_eq!(check_in.query(), " CAL ");
        assert_eq!(check_in.focus(), Some(Field::AnotherEmotion));
    }

    #[test]
    fn the_search_matches_parts_of_words_in_the_catalogue_order() {
        let labels = |query| -> Vec<String> {
            search_emotions(query)
                .into_iter()
                .map(|emotion| emotion.label.clone())
                .collect()
        };
        assert_eq!(labels("ten"), ["Tense", "Content", "Tender"]);
        assert_eq!(labels("zzz"), Vec::<String>::new());
        assert_eq!(labels("").len(), 72);
    }

    /// terminal-journal — Complete check-in in the terminal / Morning and Evening questions.
    #[test]
    fn morning_looks_ahead_and_evening_looks_back() {
        let mut morning = open(Slot::Morning);
        assert_eq!(
            stage_ids(&morning),
            [
                "feeling",
                "intention",
                "wins",
                "progress",
                "reflect",
                "difficult"
            ]
        );
        press(&mut morning, &[KeyCode::PageDown]);
        assert_eq!(
            morning.fields(),
            [
                Field::Answer(Question::Intention),
                Field::Answer(Question::NextStep),
                Field::Activities,
                Field::NewActivity
            ]
        );
        let mut evening = open(Slot::Evening);
        assert_eq!(
            stage_ids(&evening),
            [
                "feeling",
                "actions",
                "wins",
                "progress",
                "reflect",
                "difficult"
            ]
        );
        press(&mut evening, &[KeyCode::End, KeyCode::PageUp]);
        for _ in 0..5 {
            press(&mut evening, &[KeyCode::PageDown]);
        }
        assert_eq!(evening.stage().unwrap().title, "Difficulties and next step");
        assert_eq!(
            evening.fields(),
            [
                Field::Answer(Question::Difficulty),
                Field::Answer(Question::NextStep)
            ]
        );
        // An Evening entry with an intention keeps it reachable.
        let mut moved = blank(Slot::Evening, Depth::Daily);
        moved.reflection.intention = "Call Léa".to_owned();
        let check_in = CheckIn::new(Some(moved), blank(Slot::Evening, Depth::Daily), true).unwrap();
        assert_eq!(stage_ids(&check_in)[1], "intention");
    }

    /// terminal-journal — Complete check-in in the terminal / Gentle view.
    #[test]
    fn hidden_scores_leave_out_every_score_and_the_progress_stage() {
        let mut check_in = CheckIn::new(None, blank(Slot::Morning, Depth::Daily), false).unwrap();
        assert!(!stage_ids(&check_in).contains(&"progress"));
        assert_eq!(check_in.focus(), Some(Field::EmotionSearch));
        press(&mut check_in, &[KeyCode::PageDown, KeyCode::PageDown]);
        assert!(!check_in.fields().contains(&Field::Score(Score::Pride)));
        // Quick Check-in asks only for scores: with scores hidden it has no questions.
        assert!(CheckIn::new(None, blank(Slot::Morning, Depth::Quick), false).is_none());
        let quick = CheckIn::new(None, blank(Slot::Morning, Depth::Quick), true).unwrap();
        assert_eq!(
            quick.fields(),
            [Field::Score(Score::Mood), Field::Score(Score::Energy)]
        );
    }

    #[test]
    fn moving_through_every_stage_records_nothing() {
        let mut check_in = open(Slot::Morning);
        for _ in 0..30 {
            press(&mut check_in, &[KeyCode::Tab]);
        }
        assert!(check_in.stage().is_none());
        assert_eq!(check_in.input(key(KeyCode::Enter), now()), Request::Write);
        for _ in 0..8 {
            press(&mut check_in, &[KeyCode::PageUp, KeyCode::BackTab]);
        }
        assert!(!check_in.is_dirty());
        assert!(check_in.unsaved().is_none());
    }

    /// A small win typed in its add field is part of the entry from its first character;
    /// Enter, or leaving the field, keeps it and empties the field for the next one.
    #[test]
    fn small_wins_are_added_edited_kept_out_of_insights_and_removed() {
        let mut check_in = open(Slot::Evening);
        press(&mut check_in, &[KeyCode::PageDown, KeyCode::PageDown]);
        assert_eq!(check_in.stage().unwrap().title, "Small wins and pride");
        assert_eq!(check_in.focus(), Some(Field::NewWin));
        assert!(check_in.fields().contains(&Field::NothingToAdd));
        type_text(&mut check_in, "Walked");
        assert_eq!(check_in.values().wins[0].text, "Walked");
        assert!(check_in.listed_wins().is_empty());
        assert!(!check_in.fields().contains(&Field::NothingToAdd));
        press(&mut check_in, &[KeyCode::Enter]);
        assert_eq!(check_in.editor().unwrap().text(), "");
        type_text(&mut check_in, "x");
        press(&mut check_in, &[KeyCode::Backspace]);
        assert_eq!(check_in.values().wins.len(), 1);
        type_text(&mut check_in, "Called Léa");
        press(&mut check_in, &[KeyCode::Tab]);
        assert_eq!(check_in.listed_wins().len(), 2);
        assert_eq!(check_in.focus(), Some(Field::Answer(Question::ProudOf)));
        // A win is never saved without words: its last words stay, as on the desktop.
        go_to(&mut check_in, Field::Win(0));
        for _ in 0.."Walked".len() {
            press(&mut check_in, &[KeyCode::Backspace]);
        }
        assert!(check_in.blank_win());
        assert_eq!(check_in.values().wins[0].text, "W");
        type_text(&mut check_in, "Ran");
        assert_eq!(check_in.values().wins[0].text, "Ran");
        press(&mut check_in, &[KeyCode::Tab, KeyCode::Char(' ')]);
        assert!(!check_in.values().wins[0].include_in_insights);
        press(&mut check_in, &[KeyCode::Tab, KeyCode::Enter]);
        let wins = &check_in.values().wins;
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].text, "Called Léa");
        assert_eq!(
            (wins[0].origin.as_str(), wins[0].include_in_insights),
            ("manual", true)
        );
        // The add field takes the keyboard, so another Enter removes nothing more.
        assert_eq!(check_in.focus(), Some(Field::NewWin));
    }

    #[test]
    fn the_pride_answer_becomes_one_small_win_once() {
        let mut check_in = open(Slot::Morning);
        go_to(&mut check_in, Field::PromotePride);
        press(&mut check_in, &[KeyCode::Enter]);
        assert!(!check_in.is_dirty());
        go_to(&mut check_in, Field::Answer(Question::ProudOf));
        type_text(&mut check_in, "Kept calm");
        press(
            &mut check_in,
            &[KeyCode::Tab, KeyCode::Enter, KeyCode::Enter],
        );
        let wins = &check_in.values().wins;
        assert_eq!(wins.len(), 1);
        assert_eq!(
            (wins[0].text.as_str(), wins[0].origin.as_str()),
            ("Kept calm", "pride")
        );
        assert!(check_in.pride_promoted());
    }

    #[test]
    fn activities_toggle_by_category_and_take_the_person_s_own_words() {
        let mut check_in = open(Slot::Evening);
        press(&mut check_in, &[KeyCode::PageDown]);
        assert_eq!(check_in.focus(), Some(Field::Activities));
        press(&mut check_in, &[KeyCode::Right, KeyCode::Char(' ')]);
        let action = &check_in.values().actions[0];
        assert_eq!(
            (action.text.as_str(), action.category.as_str()),
            ("Walking", "walking")
        );
        press(&mut check_in, &[KeyCode::Tab]);
        type_text(&mut check_in, "Piano");
        press(&mut check_in, &[KeyCode::Enter]);
        assert_eq!(check_in.own_activities().len(), 1);
        press(&mut check_in, &[KeyCode::BackTab]);
        assert_eq!(check_in.focus(), Some(Field::OwnActivity(0)));
        press(&mut check_in, &[KeyCode::BackTab, KeyCode::Enter]);
        let actions = &check_in.values().actions;
        assert_eq!(actions.len(), 1);
        assert_eq!(
            (actions[0].text.as_str(), actions[0].category.as_str()),
            ("Piano", "")
        );
        go_to(&mut check_in, Field::OwnActivity(0));
        press(&mut check_in, &[KeyCode::Delete]);
        assert!(check_in.values().actions.is_empty());
        assert_eq!(check_in.focus(), Some(Field::NewActivity));
    }

    #[test]
    fn written_answers_keep_line_breaks_and_pastes() {
        let mut check_in = open(Slot::Evening);
        go_to(&mut check_in, Field::Answer(Question::Helped));
        type_text(&mut check_in, "A walk");
        press(&mut check_in, &[KeyCode::Enter]);
        check_in.paste("and tea\r\n🌿", now());
        assert_eq!(check_in.values().reflection.helped, "A walk\nand tea\n🌿");
        assert!(check_in.due(now() + AUTOSAVE_DELAY));
    }

    /// An answer holding characters the terminal cannot show is shown inert and kept as it is.
    #[test]
    fn an_answer_with_hidden_characters_can_only_change_in_the_desktop() {
        let mut saved = blank(Slot::Evening, Depth::Daily);
        saved.reflection.helped = "tea\u{7}".to_owned();
        let mut check_in =
            CheckIn::new(Some(saved), blank(Slot::Evening, Depth::Daily), true).unwrap();
        go_to(&mut check_in, Field::Answer(Question::Helped));
        assert!(check_in.is_locked(Field::Answer(Question::Helped)));
        assert!(check_in.editor().is_none());
        type_text(&mut check_in, "x");
        check_in.paste("y", now());
        assert_eq!(check_in.values().reflection.helped, "tea\u{7}");
        assert!(!check_in.is_dirty());
        press(&mut check_in, &[KeyCode::Down]);
        assert_eq!(check_in.focus(), Some(Field::Answer(Question::Learned)));
    }
}
