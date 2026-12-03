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

The system SHALL offer 72 original English emotion words, 18 per existing family, with descriptions and a separate custom-text answer. The additive vocabulary SHALL preserve every version-1 ID, label, description and family. Missing answers SHALL remain missing; unknown IDs SHALL be rejected without altering saved content. A word choice SHALL never correct independent numeric scores.

#### Scenario: Label differs from quadrant

- **WHEN** the person selects Anxious with low energy
- **THEN** the chosen label and numeric score coexist without an automatic correction.

#### Scenario: Neutral score

- **WHEN** either numeric axis equals 5
- **THEN** the interface identifies the neutral value without assigning a strong quadrant implication.

#### Scenario: Additive vocabulary

- **WHEN** the expanded vocabulary is loaded or a saved version-1 emotion is reopened
- **THEN** all 36 original choices retain their exact IDs, English labels, descriptions and family assignments, and 36 additional words make 18 choices per family.

#### Scenario: New choice and custom words coexist

- **WHEN** the person selects Overwhelmed and retains a custom feeling in French or another language
- **THEN** the new ID and original custom text are saved separately with unchanged scores, writing, date and Morning or Evening identity, and both are recovered after restart.

#### Scenario: Missing and explicitly cleared answers

- **WHEN** no emotion is chosen, or the person explicitly clears the chosen vocabulary word
- **THEN** no default word is inferred from scores, and the person's custom text and other entry answers remain unchanged.

#### Scenario: Unrecognised identifier

- **WHEN** a caller submits a nonempty ID outside the bundled vocabulary
- **THEN** validation reports an emotion error and the prior saved revision remains unchanged rather than mapping it to a different word.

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

The system SHALL retain a compact four-family overview of the original 36 shaped words, with labelled quadrant focus and local case-insensitive label search reaching all 72. Each word SHALL keep its geometric identity and family colour, with readable descriptions and non-colour selection. Browsing, search and zoom SHALL save no answer. Chosen-word summary, Clear, custom text and Gentle-view access SHALL persist when results hide the choice.

#### Scenario: Words inside their quadrants

- **WHEN** the person opens the feeling stage with an empty query and no quadrant focused
- **THEN** the original nine words of each family appear in the overview, with higher energy above lower energy and unpleasant mood to the left of pleasant mood, using the existing coral, amber, blue and mint family colours.

#### Scenario: Focus one quadrant

- **WHEN** the person activates a labelled family control
- **THEN** all 18 words of that family become reachable in the same compact surface without selecting a word, changing scores or discarding custom text.

#### Scenario: Search outside the focused family

- **WHEN** the person enters a query such as ENTHUS while an unpleasant-family view is open
- **THEN** Enthusiastic is available from the full 72-word vocabulary, with its description and family colour; the query does not restrict results to the focused family or select a result.

#### Scenario: Every match is reachable

- **WHEN** a local label query matches more words than fit in the compact surface
- **THEN** every matching shape remains reachable by keyboard and pointer through natural wrapping or scrolling, without a hidden result limit, tiny text or horizontal page scrolling.

#### Scenario: No matching labels

- **WHEN** the query matches no English label, including a non-English query with no label match
- **THEN** the picker states that no emotions match and offers to clear the query, preserving the existing answer and custom text without translating, selecting or inventing a word.

#### Scenario: Selected word is filtered out

- **WHEN** search or quadrant focus hides the chosen word
- **THEN** its selected summary and Clear remain available alongside custom text, and ending the filter restores the selected marker on its bubble without another save.

#### Scenario: Return from quadrant focus

- **WHEN** the person uses Back from a focused quadrant
- **THEN** the prior query and overview context return with keyboard focus on the invoking family control or the search field if that control is unavailable; no entry answer changes.

#### Scenario: Browse before choosing

- **WHEN** the person hovers over or focuses a bubble outside forced-colour mode
- **THEN** its coloured fill brightens with a family-coloured halo and its description is available without saving an emotion, changing a score or discarding custom text.

#### Scenario: Colour inside unselected shapes

- **WHEN** the wheel is displayed without a hovered or focused word outside forced-colour mode
- **THEN** every visible bubble already has a family-coloured fill behind its readable word, and no explicit selection is implied by that fill.

#### Scenario: Word differs from scores

- **WHEN** Anxious is explicitly selected with low energy
- **THEN** the wheel names Anxious, its bubble remains selected after browsing ends, and the saved word and numeric values coexist unchanged.

#### Scenario: Recognisable shapes after returning

- **WHEN** the person returns to the feeling stage, switches Morning and Evening, or finds a word through another picker view
- **THEN** that word retains its identifiable shape and family colour rather than receiving random geometry; its placement stays stable within the same view.

#### Scenario: Readable cloud at narrow widths and enlarged text

- **WHEN** the window is narrow or text is enlarged
- **THEN** the overview, family view and search results reflow or grow to keep labels readable and targets independently selectable without clipped text, overlapping targets or horizontal page scrolling.

#### Scenario: Keyboard and high contrast

- **WHEN** the person navigates by keyboard or uses forced colours
- **THEN** search, quadrant controls, Back, word labels, focus and explicit selection remain perceivable without relying on colour or animation; forced-colour mode uses the system palette and browsing records no answer.

#### Scenario: Compact reflection below writing

- **WHEN** the person views the feeling stage at the normal desktop text size
- **THEN** the compact overview and discovery controls stay below writing, all 72 words remain available through focus or search, and 72 targets are not squeezed into the original circle at once.

#### Scenario: Local search protects journal privacy

- **WHEN** the person searches emotion labels or opens a quadrant
- **THEN** the operation stays on the device, sends no query or journal content to a provider, changes no My Journal full-text behavior, and remains available offline.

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
