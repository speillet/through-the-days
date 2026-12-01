# daily-check-in Specification

## Purpose

Support optional reflection beneath the person's writing while keeping every answer skippable and independently meaningful.

Sources: README_THROUGH_THE_DAYS.md §§4.2, 5, 11.2, 14.1; core acceptance 13; D-010/D-011/D-027/D-028 in docs/product-decisions.md.

## Requirements

### Requirement: Skippable reflection

The system SHALL offer Skip at every guided stage and Write directly, allowing later completion without blocking journal writing.

#### Scenario: Tired person skips

- **WHEN** the person skips every check-in stage and opens the editor
- **THEN** writing is immediately available and no answers are invented.

### Requirement: Independent momentary scores

The system SHALL accept integer mood and energy scores from 0 to 10 independently and SHALL reject invalid values without altering other answers.

#### Scenario: Range boundaries

- **WHEN** mood 0 and energy 10 are submitted
- **THEN** both are stored as valid distinct values.

#### Scenario: Invalid score

- **WHEN** a fractional score or a value outside 0–10 is submitted
- **THEN** validation reports the invalid input and the prior saved answers remain unchanged.

### Requirement: Optional pride and reflection

The system SHALL accept optional pride from 1 to 10, pride text, small wins, difficulty, and next small step as distinct answers; unanswered pride SHALL remain missing.

#### Scenario: Pride omitted

- **WHEN** the person skips pride but writes about a difficulty
- **THEN** the difficulty is retained and pride is missing.

#### Scenario: Invalid pride

- **WHEN** pride 0 or 11 is submitted
- **THEN** the value is rejected without losing the person's other answers.

### Requirement: Reported actions and intentions

The system SHALL store multiple reported activities separately from prose and future intentions, each recorded as an optional preset category or as the person's own custom activity.

#### Scenario: Rest and reading

- **WHEN** the person records rest and reading and proposes a walk tomorrow
- **THEN** rest and reading are reported actions; the proposed walk is not counted as completed.

#### Scenario: Morning reflection

- **WHEN** the person starts a Morning check-in
- **THEN** intention-oriented questions are available without assuming that any intended action occurred.

### Requirement: Nuanced emotion labels

The system SHALL present an original, versioned English emotion vocabulary with descriptions and another-emotion option, preserving chosen labels without changing numeric scores.

#### Scenario: Label differs from quadrant

- **WHEN** the person selects Anxious with low energy
- **THEN** the chosen label and numeric score coexist without an automatic correction.

#### Scenario: Neutral score

- **WHEN** either numeric axis equals 5
- **THEN** the interface identifies the neutral value without assigning a strong quadrant implication.

### Requirement: Writing depth preserves entry identity

The system SHALL offer Quick Check-in, Daily Journal, and progressively available Deep Reflection as optional presentation depths of the same entry, preserving all content and values when switching.

#### Scenario: Switch a partial draft

- **WHEN** the person switches a partial Morning draft between writing depths
- **THEN** the entry ID, chosen date/slot, writing, and recorded values are unchanged and no second entry is created.

#### Scenario: Suggested duration hidden

- **WHEN** the person disables suggested durations or skips mode selection
- **THEN** writing remains immediately available without a timer or mandatory questionnaire.

#### Scenario: Deeper worksheets not yet available

- **WHEN** Deep Reflection is selected before the CBT milestone is delivered
- **THEN** writing remains usable, unavailable worksheets are identified accurately, and no AI call starts.

#### Scenario: Low energy is not a preference

- **WHEN** energy is low or missing
- **THEN** the app does not infer consent to a deeper exercise or an extended flow.

### Requirement: Optional perceived progress

The system SHALL store optional perceived progress as a separate integer from 1 to 10 per entry, preserving missing values and leaving completion dependent only on writing, mood, and energy.

#### Scenario: Progress skipped

- **WHEN** the person saves valid writing, mood, and energy without a progress score
- **THEN** progress remains missing and the original completion rule is unchanged.

#### Scenario: Independent assessments

- **WHEN** the person reports low mood and high pride/progress on the same date
- **THEN** all four dimensions retain their independent values without a composite mental-health grade.

#### Scenario: Invalid progress value

- **WHEN** progress 0, 11, or a fraction is submitted
- **THEN** validation rejects it without changing other saved values.

### Requirement: User-owned small wins

The system SHALL support multiple dated, editable small-win items entered by the person or explicitly confirmed from a suggestion, with source links and an option to exclude them from insights.

#### Scenario: Promote an existing reflection

- **WHEN** the person explicitly promotes existing pride text into a small-win item
- **THEN** one linked item is counted; the source reflection is not independently counted as another win.

#### Scenario: Rest without reinterpretation

- **WHEN** the person records rest without calling it meaningful
- **THEN** the app does not automatically classify it as a win.

#### Scenario: Suggestion declined

- **WHEN** the person declines an AI-proposed win in a later optional feature
- **THEN** no approved win is stored or counted.

#### Scenario: Optional reflective prompts

- **WHEN** the person skips What helped or What did you learn
- **THEN** no answer is invented and writing and completion remain available.

### Requirement: Compact momentary scores

The system SHALL offer compact mood and energy choices with numbers, descriptive words and visible selection/focus. Energy SHALL progress visually from red at low values to green at high values without assigning a health or performance grade. Missing scores SHALL remain visibly unanswered, distinct from zero. Keyboard selection, Clear, independent values and Gentle-view hiding SHALL remain available.

#### Scenario: Full energy

- **WHEN** the person chooses energy 10
- **THEN** the compact control shows its green high endpoint, names the value and meaning in text, and leaves mood and emotion unchanged.

#### Scenario: Unanswered and zero

- **WHEN** energy is unanswered, explicitly set to 0 or cleared again
- **THEN** the compact control distinguishes each recorded state from missing input and invents no default answer.

#### Scenario: Keyboard and narrow display

- **WHEN** a person chooses a value by keyboard, uses a narrow window or enlarges text
- **THEN** every choice remains reachable with visible focus, number and description, without depending on colour or horizontal scrolling.

### Requirement: Emotion-family wheel

The system SHALL place all 36 existing emotion words inside a compact labelled four-family wheel, each in a stable, identifiable geometric bubble filled with its family colour at rest outside forced-colour mode. Outside forced-colour mode, hover and keyboard focus SHALL intensify its fill and halo without choosing an answer. Explicit selection SHALL persist with a non-colour marker. Original descriptions, another-emotion text, independent scores and Gentle-view access SHALL remain available.

#### Scenario: Words inside their quadrants

- **WHEN** the person opens the feeling stage
- **THEN** all nine words of each existing family appear directly inside its corresponding quadrant, with higher energy above lower energy and unpleasant mood to the left of pleasant mood, using the existing coral, amber, blue and mint family colours.

#### Scenario: Browse before choosing

- **WHEN** the person hovers over or focuses a bubble outside forced-colour mode
- **THEN** its coloured fill brightens with a family-coloured halo and its description is available without saving an emotion, changing a score or discarding another-emotion text.

#### Scenario: Colour inside unselected shapes

- **WHEN** the wheel is displayed without a hovered or focused word outside forced-colour mode
- **THEN** every bubble already has a visible family-coloured fill behind its readable word, and the absence of an explicit selection remains clear.

#### Scenario: Word differs from scores

- **WHEN** Anxious is explicitly selected with low energy
- **THEN** the wheel names Anxious, its bubble remains visibly selected after browsing ends, and the saved word and numeric values coexist unchanged.

#### Scenario: Recognisable shapes after returning

- **WHEN** the person returns to the feeling stage or changes between Morning and Evening
- **THEN** each word retains its identifiable shape and family placement rather than receiving random geometry or position.

#### Scenario: Readable cloud at narrow widths and enlarged text

- **WHEN** the window is narrow or text is enlarged
- **THEN** the quadrants reflow or grow to keep all words readable, reachable and independently selectable, without clipped text, overlapping targets or horizontal scrolling.

#### Scenario: Keyboard and high contrast

- **WHEN** the person navigates by keyboard or uses forced colours
- **THEN** word labels, focus and explicit selection remain perceivable without relying on colour or animation, forced-colour mode uses the system palette, and browsing alone records no answer.

#### Scenario: Compact reflection below writing

- **WHEN** the person views the feeling stage at the normal desktop text size
- **THEN** the wheel occupies a compact reflection area below writing while retaining all 36 word choices, coloured shapes, descriptions and readable selection targets.

### Requirement: Writing precedes reflection

The system SHALL place the entry's writing area above its optional check-in in the entry workspace and before it in document and keyboard navigation order. This order SHALL apply across writing depths and Gentle view wherever the check-in is available, without changing entry identity, answers or autosave behavior.

#### Scenario: Writing first at wide and narrow widths

- **WHEN** the person opens a Morning or Evening entry in a wide or narrow window
- **THEN** the writing area appears above the optional check-in and can be used without answering it.

#### Scenario: Keyboard reaches writing before reflection

- **WHEN** the person advances through the entry workspace with the keyboard
- **THEN** the writing area and its controls precede the check-in controls in document and keyboard navigation order.

#### Scenario: Writing depth and Gentle view preserve order

- **WHEN** the person switches writing depth or enables Gentle view
- **THEN** writing remains before any available check-in, the same entry and answers remain intact, and Gentle view does not reveal hidden numeric controls.
