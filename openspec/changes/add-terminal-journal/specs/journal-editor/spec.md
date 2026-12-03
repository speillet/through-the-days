# Terminal Markdown fidelity delta

## MODIFIED Requirements

### Requirement: Portable document fidelity

The system SHALL maintain one authoritative editable document and derive Markdown output from it rather than maintaining independently editable versions. A light-Markdown editing surface, such as the terminal journal, SHALL save its text back into that document only when converting the document to that text and back reproduces it exactly. Otherwise the writing SHALL stay read-only on that surface.

#### Scenario: Edit and export

- **WHEN** the person changes formatted text and generates its Markdown representation
- **THEN** the export reflects the current document, preserving text and supported structure.

#### Scenario: Export code, line breaks and list numbers

- **WHEN** the person generates the Markdown of an entry with a code line made only of backticks, a line break in a heading, line breaks in a row or at the start or end of a paragraph (even with only white space after the last one), or a numbered list that starts at 0
- **THEN** the Markdown keeps that line inside its code block, the heading on one line, every line break without adding a literal backslash, and the list's first number.

#### Scenario: Terminal edit returns to the document

- **WHEN** the person edits writing as light Markdown in the terminal and the desktop app later shows the same entry
- **THEN** the desktop shows one document with the same text and structure, and its Markdown export matches the export of that same document made anywhere else.

#### Scenario: Writing the terminal cannot reproduce

- **WHEN** a document holds structure or formatting that the terminal's Markdown cannot reproduce exactly
- **THEN** the terminal shows that writing read-only and never saves a changed version of it. The authoritative document remains byte-for-byte unchanged.
