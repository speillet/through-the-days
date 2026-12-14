# journal-questions Specification

## Purpose

Answer read-only questions about an explicitly selected journal scope with verifiable evidence, coverage, and visible limits rather than unsupported reassurance.

Sources: appendix INT-04/07/08 (§§6, 9–10, 13.4), README §§How to use it/Privacy and AI and D-008/D-017/D-018/D-040; shared product-guardrails and llm-assistance apply.

## Requirements

### Requirement: Explicit source scope and answer evidence

Ask My Journal SHALL use an explicit journal date/slot scope and one to five chosen verified passages. Answers SHALL distinguish fixed English exploratory interpretations, exact original-language evidence, search coverage and limits. It SHALL accept a separate question up to 1,024 UTF-8 bytes and reuse bounded personal-memory retrieval.

#### Scenario: Ask about a period

- **WHEN** the person finds passages, chooses which to use and asks about that period
- **THEN** the preview identifies exactly the question, selected passages and sent dates/labels; the answer links each interpretation to its original dated evidence and identifies search coverage separately from selected supporting passages.

#### Scenario: Other sources not enabled

- **WHEN** a question is prepared
- **THEN** only permitted active journal fields are eligible; CBT, ACT, imports, saved answers and weekly notes or summaries are excluded.

#### Scenario: Summaries are not independent evidence

- **WHEN** an authored review or generated summary discusses the selected period
- **THEN** it adds no original observation or source to this journal-only answer or its coverage.

#### Scenario: No relevant writing

- **WHEN** retrieval finds no permitted passages or a validated model result reports insufficient evidence
- **THEN** the app explains the limit without inventing history or treating absence in writing as absence in life.

### Requirement: Read-only optional inference

Question answering SHALL leave original journal, exercise, goal and review records unchanged and reuse llm-assistance consent, untrusted-content handling and private-payload rules. Sending SHALL require this surface's passing model/prompt/schema evaluation, a ready connection and fresh single-use consent. Unavailable inference SHALL preserve local search and source reading.

#### Scenario: Remote request refused

- **WHEN** the person cancels a preview or has not approved its exact input
- **THEN** nothing is sent, regardless of earlier permission or a journal instruction; an attempted request cannot be replayed with that consent.

#### Scenario: Model unavailable

- **WHEN** evaluation has not passed, AI is disabled, a request fails or it is cancelled
- **THEN** remote answering stays unavailable while local retrieval, saved-source reading and original writing remain usable, without fabricated prose.

#### Scenario: Unsupported evidence in output

- **WHEN** a response supplies free narrative, a date, a quotation, an unknown passage ID or an invalid interpretation
- **THEN** the response is rejected; accepted interpretations use only bounded kinds and verified selected evidence, with app-supplied English framing.

#### Scenario: Source changes during inference

- **WHEN** a selected source or its permitted date/slot scope changes after preview or during the request
- **THEN** the old answer cannot be displayed or newly saved as current evidence; the person must select current passages again.

#### Scenario: Human support and repetition

- **WHEN** a checked result requests urgent human support or a completed question is repeated with unchanged evidence in the same model session
- **THEN** the app respectively prioritises existing human-support guidance without extended interpretation, or offers a pause before another send; original writing is unchanged.

### Requirement: Versioned answers without hidden retention

Only an explicit Save answer SHALL retain chosen interpretations, review choices, a separately chosen title, method versions and source references. Questions, search words, raw replies and copied quotes SHALL NOT be retained. Scope/source changes SHALL invalidate old interpretations and excerpts. Saved choices and content-free retry identities SHALL recover through protected encrypted backup.

#### Scenario: Temporary answer

- **WHEN** a response is displayed without Save answer
- **THEN** no answer record, question or copied source text is persisted; request records contain technical metadata only.

#### Scenario: Saved answer becomes stale

- **WHEN** a permitted entry is added, edited, excluded, trashed or deleted in a saved answer's scope
- **THEN** the title and method remain available but old interpretations and quotations are withheld, including after restart or recovery.

#### Scenario: Remove an answer

- **WHEN** the person deletes a saved answer and an old creation command is retried, including after encrypted recovery
- **THEN** the answer remains deleted without changing its original journal sources.

#### Scenario: Damaged derived records

- **WHEN** saved-answer metadata is invalid or an encrypted backup contains a malformed answer
- **THEN** independent journal writing still works and recovery refuses the malformed replacement without altering the current journal.

### Requirement: Individual interpretation feedback

Ask My Journal SHALL let the person reject or hide an individual generated interpretation independently of pinning, source visibility or Gentle view. Temporary feedback SHALL stay temporary unless explicitly selected for retention; saved feedback SHALL survive restart without endorsing a belief or creating a win.

#### Scenario: Reject one interpretation

- **WHEN** the person chooses That's not how I see it or Hide this interpretation
- **THEN** that wording is dismissed without deleting original evidence or hiding other results; it is unselected by default in Save answer.

#### Scenario: Continue exploring

- **WHEN** the person rejects an interpretation and opens other sources or results
- **THEN** exploration remains usable and dismissed wording is not presented as a user-endorsed belief or saved win.

#### Scenario: Gentle view

- **WHEN** Gentle view is enabled
- **THEN** optional coverage counts are hidden while chosen titles, interpretation feedback and source reading remain usable.
