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

#### Scenario: Compact reflection below writing

- **WHEN** the person views the feeling stage at the normal desktop text size
- **THEN** the wheel occupies a compact reflection area below writing while retaining all 36 word choices, coloured shapes, descriptions and readable selection targets.

#### Scenario: Keyboard and high contrast

- **WHEN** the person navigates by keyboard or uses forced colours
- **THEN** word labels, focus and explicit selection remain perceivable without relying on colour or animation, forced-colour mode uses the system palette, and browsing alone records no answer.

## ADDED Requirements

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
