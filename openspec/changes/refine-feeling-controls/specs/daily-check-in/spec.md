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

The system SHALL place all 36 existing emotion words inside a labelled four-family wheel, each in a stable, identifiable geometric bubble filled with its family colour at rest outside forced-colour mode. Outside forced-colour mode, hover and keyboard focus SHALL intensify its fill and halo without choosing an answer. Explicit selection SHALL persist with a non-colour marker. Original descriptions, another-emotion text, independent scores and Gentle-view access SHALL remain available.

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
