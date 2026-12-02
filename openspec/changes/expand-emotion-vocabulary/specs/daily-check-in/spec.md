# Expanded emotion vocabulary and compact discovery

## MODIFIED Requirements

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
