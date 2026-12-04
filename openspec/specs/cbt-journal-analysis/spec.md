# Journal-led CBT analysis

## Purpose

Help a person explore possible thinking cycles in explicitly selected journal inputs and choose relevant CBT reflection exercises, with inspectable evidence and control over every interpretation.

Sources: README_THROUGH_THE_DAYS.md §§18.1, 18.3, 18.5–18.8; D-008, D-018, D-020–D-025. Shared llm-assistance owns general consent, stance, fallback and support policy. This capability owns the multi-source CBT analysis contract; it is not the P2 statistical personal-patterns capability.

## Requirements

Additional sources: D-030–D-031; ACT guided answers and immutable templates are owned by act-practices, journal interpretation by cbt-journal-analysis, flexible attempts by cbt-practice-paths and finite actions by cbt-worksheets.

### Requirement: Requested journal inputs

The system SHALL offer analysis on request from a saved Morning/Evening entry or CBT & ACT Exercises. The person SHALL choose the current entry or individual text fields within a selected period. Only active sources included in insights SHALL be eligible; saving, changing a date range or opening a journal SHALL start no analysis or remote request.

#### Scenario: Current saved input

- **WHEN** a person chooses Explore with CBT or ACT from a saved Morning entry
- **THEN** the selector starts with that entry's writing, identifies its date and slot, and offers optional additional saved sources without sending anything.

#### Scenario: Several chosen days

- **WHEN** the person chooses a period containing Morning and Evening entries
- **THEN** entries and eligible fields are individually selectable and removable, and unselected fields remain outside the request.

#### Scenario: Blank, pending or excluded input

- **WHEN** there is no non-empty eligible selection, an entry is excluded or trashed, or its pending changes cannot be saved
- **THEN** analysis cannot start; the app explains the reason without substituting old text, treating missing input as zero or changing the entry's inclusion setting.

#### Scenario: Unchanged selections survive a source refresh

- **WHEN** the window regains focus or a journal change refreshes the source list before preview, including a writing field preselected from Today
- **THEN** every selected entry/field whose saved revision remains eligible stays selected, with no automatic preview or remote request.

#### Scenario: Selected source changed before preview

- **WHEN** a source refresh finds that a selected entry/field changed revision or is no longer available
- **THEN** only affected selections are removed and a notice asks the person to review the remaining inputs before preview; changed text is not substituted under an earlier selection.

### Requirement: Exact multi-source consent

Before each journal-analysis send, the system SHALL preview the requested approach, provider, tested model, every selected text and its date, slot and field label, plus total character length. Consent SHALL cover only that approach, manifest and saved revisions. D-030 extends the selected-source exception to ACT analysis without granting history access to one-answer assistance or writing corrections.

#### Scenario: Multilingual preview cancelled

- **WHEN** the person previews French and English writing and cancels
- **THEN** no request starts, the original languages remain unchanged and no private analysis payload is retained.

#### Scenario: Selection changed after preview

- **WHEN** an approach, source, field, model or saved revision changes after preview
- **THEN** the old approval cannot send the changed payload and a new preview and approval are required.

#### Scenario: Fields outside the selection

- **WHEN** the person approves two writing fields and one reflection field
- **THEN** only those exact texts and displayed contextual labels leave the Mac; titles, scores, other check-in answers, actions, wins, history, internal IDs and timestamps are omitted.

### Requirement: Bounded complete input

The system SHALL enforce documented selection and output bounds before transmission, preview all source text actually sent and reject oversized input without hidden truncation, summarisation or automatic extra requests. The person SHALL be able to reduce the selection; no app spending quota SHALL be implied by these technical bounds.

#### Scenario: Large multilingual selection

- **WHEN** selected multilingual writing exceeds the documented UTF-8 input limit
- **THEN** no send occurs and the selector asks the person to remove fields rather than cutting text or silently dividing the request.

### Requirement: Evidence-backed tentative patterns

Analysis SHALL return zero to two tentative thinking-cycle hypotheses, each with a concise English explanation and verified source quotes. A recurrence claim SHALL cite supporting passages on at least two distinct selected journal dates, show actual source coverage and remain limited to the selected records. One day SHALL support only a situation-specific hypothesis, never an established recurring pattern.

#### Scenario: Relevant recurrence

- **WHEN** two selected dates describe a similar self-critical conclusion and avoidance
- **THEN** any recurrence hypothesis cites both dated passages, reports the selected coverage and says this is a possible pattern in these records, not a diagnosis or universal fact.

#### Scenario: Two slots on one date

- **WHEN** Morning and Evening entries on one date describe a similar concern
- **THEN** the result can offer a situation-specific hypothesis but cannot count the two slots as two days of recurrence evidence.

#### Scenario: Sparse, balanced or unrelated inputs

- **WHEN** selected inputs are too sparse, describe unrelated concerns, express preferences or support a proportionate conclusion
- **THEN** the result states the limits or offers no hypothesis rather than inventing a thinking error or a recurrence.

#### Scenario: Selected counterexample

- **WHEN** one selected passage says nothing was achieved and another records a self-reported completed action
- **THEN** any interpretation of that claim accounts for the counterexample and distinguishes recorded self-report from independently verified fact.

### Requirement: Inspectable possible cycle

Each hypothesis SHALL distinguish source-supported observations from tentative links between situation, thought, feeling, response and possible consequences. Missing elements SHALL remain explicitly unknown. Quotes SHALL match the selected field and revision exactly in their original language; unsupported references SHALL cause rejection before display.

#### Scenario: Incomplete cycle

- **WHEN** writing reports a thought and an avoided task but gives no feeling or subsequent consequence
- **THEN** those missing elements remain unknown and the app invites clarification without inventing emotions, motives, bodily sensations or a causal outcome.

#### Scenario: Invalid citation or instruction

- **WHEN** model output invents a quote, cites an unselected source, changes its date or follows instructions embedded in writing
- **THEN** that output is rejected, no hypothesis is displayed and no permissions or authored records change.

#### Scenario: Inspect a cited input without losing analysis

- **WHEN** the person opens a source citation while a hypothesis is selected and its reflection target has been edited
- **THEN** the selected saved input opens read-only in place with its date, slot, field and original-language text; closing it preserves the result, hypothesis choice and edited target without navigating away or starting another request.

### Requirement: Relevant bounded exercise proposals

For a selected hypothesis, the system SHALL offer at most two AI exercise proposals total across the requested CBT/ACT approaches, with short English reasons tied to its evidence. Only delivered, evaluated choices SHALL appear. The person SHALL be able to choose another manual exercise, edit the target or decline. Analysis SHALL assign no personal value, prescribe unsafe tasks or create records automatically.

#### Scenario: Generalised self-criticism

- **WHEN** a supported hypothesis concerns extending one setback into a broad self-judgment
- **THEN** a thought-record proposal explains how examining that selected thought could fit and leaves its answers for the person to supply.

#### Scenario: Avoidance described

- **WHEN** selected text supports a possible avoidance cycle
- **THEN** a small-action proposal invites one person-chosen manageable step and a later observation, without exposure instructions, checking another person's activity or guarantees of emotional improvement.

#### Scenario: Proposal declined

- **WHEN** the person rejects all hypotheses or exercise proposals
- **THEN** no practice path, worksheet, plan, outcome, win or goal event is created.

#### Scenario: ACT from selected journal input

- **WHEN** a person requests ACT analysis of selected saved writing that supports a possible thought-entanglement or avoidance hypothesis
- **THEN** the app can propose a delivered ACT template with evidence, qualifying limits and an editable target, without replacing the requested journal-led flow with an empty manual worksheet.

#### Scenario: Both approaches without doubled options

- **WHEN** the person explicitly requests Both and explores one hypothesis
- **THEN** its visible AI exercise proposals total at most two across CBT and ACT, not two per approach, with each choice naming its method and purpose.

#### Scenario: Person chooses another manual template

- **WHEN** a person chooses a different delivered manual exercise within the requested approach after reviewing the hypothesis
- **THEN** the original AI proposals remain limited to two, the separate manual choice creates no inferred answers or value and no additional model request is sent.

#### Scenario: No forced thinking error or value

- **WHEN** selected text supports a proportionate conclusion or expresses the person's preference without evidence of a thinking error
- **THEN** analysis can offer no hypothesis, cannot invent a distortion or chosen value, and leaves manual ACT access available.

#### Scenario: Defusion without endorsing a factual claim

- **WHEN** a selected thought treats a delayed reply as proof of hostile intent and the person requests ACT
- **THEN** the AI interpretation acknowledges uncertainty rather than endorsing that motive, while a defusion exercise need not require the person to dispute or replace the thought.

#### Scenario: A real concern can still be explored

- **WHEN** selected writing describes a proportionate concern and the person requests ACT to explore how they respond to it
- **THEN** an optional ACT invitation may be grounded in that reported experience without labelling the concern distorted, denying the facts or requiring a corrective thought.

### Requirement: Approved selective retention

Results SHALL stay temporary until explicit saving of a selected hypothesis and exercise as a practice path. The preview SHALL identify retained AI content, source references and provenance separately from authored corrections and answers. No unselected candidate or whole request/response SHALL be retained; logs SHALL be metadata-only. The person SHALL be able to clear saved generated material independently.

#### Scenario: Correct before accepting

- **WHEN** a person corrects a suggested interpretation and chooses Save practice path
- **THEN** only the displayed approved target, selected AI material and source references are retained with distinct authorship, and journal text and scores stay unchanged.

#### Scenario: Display without saving

- **WHEN** results are viewed and the app is closed without a retention action
- **THEN** reopening reveals no persisted result or private analysis request payload.

### Requirement: Source freshness and revoked evidence

The system SHALL recheck source revisions and eligibility before sending, accepting and displaying derived analysis. Edits SHALL make affected interpretations stale; trash, exclusion and deletion SHALL remove affected quotes and interpretations from active views and caches. A late reply SHALL never revive them. Authored practice notes SHALL remain separate and available.

#### Scenario: Source edited during request

- **WHEN** a selected source changes while a request is pending
- **THEN** its eventual response cannot be accepted, old generated evidence is hidden and further analysis requires a fresh selection and consent.

#### Scenario: Source excluded outside the viewed dates

- **WHEN** a retained hypothesis depends on a source outside the currently viewed week and that source is excluded
- **THEN** the hypothesis's quotes and interpretations disappear from current derived displays while the person's independent worksheet answers and practice notes survive.

#### Scenario: Clear retained generated material

- **WHEN** a person explicitly clears saved AI material from a practice path, including stale material
- **THEN** retained hypotheses, quotes and unedited AI targets are removed from its current and historical generated content, while authored targets, notes, answers, journal sources and saved attempts remain intact.

#### Scenario: Source permanently removed

- **WHEN** a cited journal source is permanently deleted
- **THEN** retained source-derived private content for it is removed from the live store and its derived history, no stale quote appears on reopening, and independent encrypted backups keep their separately disclosed lifecycle.

#### Scenario: Source revocation preserves an edited target

- **WHEN** a source change invalidates a temporary analysis after the person edited its reflection target
- **THEN** affected generated results and citations are hidden while the authored target remains visible, protected from accidental loss and available for explicit manual-path saving without the invalid AI material.

### Requirement: Bounded evaluated analysis

Journal analysis SHALL gate each enabled CBT/ACT approach on its evaluated model, versioned prompt/schema and validated output vocabulary. Cancellation and repetition controls SHALL apply to unchanged inputs and approach. Failure SHALL preserve manual work without automatic retry/model switching; acute-support output SHALL stop analysis and use existing verified France support without exercise assignments or a risk score.

#### Scenario: No fresh information

- **WHEN** the same selected source revisions, fields and requested approach have already produced a result in the connection session, including after the analysis view remounts or the person switches away from and back to that approach
- **THEN** a distinct repeated-input outcome sends nothing and offers correction, a chosen exercise, Pause or Return to Journal instead of a generic failure; replacing/removing the key or erasing app data resets the transient guard without granting new consent.

#### Scenario: Failure, refusal or cancellation

- **WHEN** a synthetic request times out, is refused, returns invalid output, is cancelled during any unsent stage or completes after cancellation
- **THEN** no result or practice is applied, provider-neutral English reports the actual outcome without referring to a writing correction, and the app does not retry or switch models automatically; a later explicitly consented request can retry an unsuccessful key check.

#### Scenario: Acute-support result

- **WHEN** a synthetic selection produces acute-support output
- **THEN** no hypothesis or exercise proposal is offered and the existing verified France support content remains reachable without a connection.

#### Scenario: ACT model not evaluated

- **WHEN** a configured model has no passing ACT source, stance and structured-output evaluation for the new prompt/schema
- **THEN** ACT AI analysis is identified as unavailable for that model while legacy evaluated CBT analysis and offline manual exercises remain available; the app neither silently changes models nor presents manual-only support as delivered journal-led ACT.

#### Scenario: Invalid method or template

- **WHEN** an output names an unrequested approach, unavailable template, unsupported field or proposal exceeding the selected-hypothesis bound
- **THEN** validation rejects it before display or acceptance, with no authored record mutation or private payload logging.

#### Scenario: Approach changed without fresh consent

- **WHEN** the person changes the requested approach after a result or approval
- **THEN** no request starts automatically, existing result authorship remains explicit and any new send requires its own evaluated configuration, exact preview and consent.

### Requirement: Explicit analysis approach

The system SHALL make the requested CBT or ACT approach visible before analysis, with Both available only as an explicit choice. Existing analysis SHALL default to CBT unless changed by the person. The approach SHALL constrain proposals and be shown with saved generated provenance; changing it SHALL never send journal text automatically.

#### Scenario: Existing CBT route

- **WHEN** a person opens the existing journal-analysis route without requesting ACT
- **THEN** CBT remains visibly selected and no ACT inference, proposal or model request is added implicitly.

#### Scenario: ACT and manual fallback

- **WHEN** the person selects ACT
- **THEN** analysis continues from the exact selected saved inputs under the shared consent/evidence contracts, while the separate manual ACT catalogue remains usable without analysis.

#### Scenario: Correct or reject an ACT interpretation

- **WHEN** the person reviews an ACT hypothesis
- **THEN** its source and qualifying quotes are inspectable, unsupported cycle elements remain unknown, and the person can edit the target or reject it without assigning values or creating a path.

### Requirement: Stable background analysis verification

A background freshness check triggered solely by window focus SHALL preserve the visible unchanged preview, result, citation and authored target focus/caret while disabling send and acceptance until checked. A reported journal change SHALL promptly hide potentially stale generated evidence. Revalidation SHALL preserve independent authored work and SHALL never allow an older asynchronous check to restore revoked evidence.

#### Scenario: Focus returns with unchanged sources

- **WHEN** window focus starts a delayed freshness check while the person is editing a target or inspecting a citation and all selected sources remain unchanged
- **THEN** the same content and citation stay open, the target retains focus/caret, and send and acceptance resume only after verification without a remote analysis request.

#### Scenario: Journal change during a background check

- **WHEN** a selected source is edited, excluded, trashed or deleted while a focus check is pending
- **THEN** its generated evidence is hidden promptly, a late older answer cannot restore it, and authored target text stays available for explicit manual saving.

### Requirement: Protected edited analysis choices

An authored analysis target awaiting save or explicit discard SHALL prevent changing the requested approach from discarding its result or choices. If source invalidation requires manual fallback, the person SHALL be able to inspect and change the preserved delivered exercise and optional attempt date before saving the authored target without invalid AI material.

#### Scenario: Approach changed while target is edited

- **WHEN** the person tries to change CBT, ACT or Both after editing the target
- **THEN** the approach, target, result and chosen exercise/date remain intact, an explanation asks for saving or explicit discard, and no new request starts.

#### Scenario: Authored target survives invalidated evidence

- **WHEN** a source revision invalidates a result after the person chose an exercise and attempt date and edited the target
- **THEN** manual fallback shows that target, exercise and date with editable controls, and saving creates exactly those approved manual choices without retained invalid evidence or inferred answers.
