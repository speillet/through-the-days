# Journal-analysis evaluation boundary

## ADDED Requirements

### Requirement: Independent journal-analysis gate

The OpenAI connection SHALL enable journal-led CBT analysis only for an available model snapshot with passing evidence for that surface's exact prompt and schema versions. Passing existing one-answer cases SHALL not enable it. Selection SHALL reuse the provider's Keychain/native boundary, preserve other surface gates and offer no untested fallback.

#### Scenario: Only one-answer evidence exists

- **WHEN** a connected model has passing one-answer CBT cases but no journal-analysis evidence
- **THEN** existing answer assistance remains available and journal analysis stays unavailable with an explanatory state.

#### Scenario: Surface version changes

- **WHEN** the analysis model, instructions or schema version changes
- **THEN** journal analysis stays disabled until that combination passes its synthetic behavioural cases, including evidence/recurrence, uncertainty, justified agreement, counterexamples, self-correction, multilingual citations, instructions in sources and acute support.

#### Scenario: Analysis request metadata

- **WHEN** an analysis succeeds, fails, is cancelled or is refused
- **THEN** its device-local record identifies the journal-analysis surface and model/prompt/schema versions without texts, dates, source identities, quotes, hypotheses or private responses, and journal backups contain no request record.

#### Scenario: New surface uses existing connection

- **WHEN** a tested journal-analysis surface is enabled for the person's connected OpenAI model
- **THEN** it uses the existing OpenAI key without copying it into another store and leaves Claude corrections and one-answer CBT permissions unchanged.
