# Visual feeling controls

## ADDED Requirements

### Requirement: Readable momentary dials

The system SHALL offer circular mood and energy choices with numbers, descriptive words and visible selection/focus. Energy SHALL progress visually from red at low values to green at high values without assigning a health or performance grade. Missing scores SHALL remain visibly unanswered, distinct from zero. Keyboard selection, Clear, independent values and Gentle-view hiding SHALL remain available.

#### Scenario: Full energy

- **WHEN** the person chooses energy 10
- **THEN** the dial reaches its green high endpoint, names the value and meaning in text, and leaves mood and emotion unchanged.

#### Scenario: Unanswered and zero

- **WHEN** energy is unanswered, explicitly set to 0 or cleared again
- **THEN** the control distinguishes each recorded state from missing input and invents no default answer.

#### Scenario: Keyboard and narrow display

- **WHEN** a person chooses a value by keyboard, uses a narrow window or enlarges text
- **THEN** every choice remains reachable with visible focus, number and description, without depending on colour or horizontal scrolling.

### Requirement: Emotion-family wheel

The system SHALL offer a labelled four-family wheel for reaching the existing emotion words and their descriptions. Browsing a family SHALL choose no emotion or score. Explicitly selected words and another-emotion text SHALL remain independently meaningful and visible, including in Gentle view, with a non-colour selection indicator and keyboard access.

#### Scenario: Browse before choosing

- **WHEN** the person activates a wheel family
- **THEN** its words become reachable and focused without saving an emotion, changing a score or discarding another-emotion text.

#### Scenario: Word differs from scores

- **WHEN** Anxious is explicitly selected with low energy
- **THEN** the wheel names Anxious and the saved word and numeric values coexist unchanged.
