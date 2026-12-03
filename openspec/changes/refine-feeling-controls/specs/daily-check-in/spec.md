# Compact scores and an emotion cloud

## RENAMED Requirements

- FROM: `### Requirement: Readable momentary dials`
- TO: `### Requirement: Compact momentary scores`

## MODIFIED Requirements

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
