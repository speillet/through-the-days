# Journal-led ACT analysis delta

## MODIFIED Requirements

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

### Requirement: Relevant bounded exercise proposals

For a selected hypothesis, the system SHALL offer at most two exercises total across the requested CBT/ACT approaches, with short English reasons tied to its evidence. Only delivered, evaluated choices SHALL appear. The person SHALL be able to choose another manual exercise, edit the target or decline. Analysis SHALL assign no personal value, prescribe unsafe tasks or create records automatically.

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
- **THEN** its visible exercise choices total at most two across CBT and ACT, not two per approach, with each choice naming its method and purpose.

#### Scenario: No forced thinking error or value

- **WHEN** selected text supports a proportionate conclusion or expresses the person's preference without evidence of a thinking error
- **THEN** analysis can offer no hypothesis, cannot invent a distortion or chosen value, and leaves manual ACT access available.

#### Scenario: Defusion without endorsing a factual claim

- **WHEN** a selected thought treats a delayed reply as proof of hostile intent and the person requests ACT
- **THEN** the AI interpretation acknowledges uncertainty rather than endorsing that motive, while a defusion exercise need not require the person to dispute or replace the thought.

#### Scenario: A real concern can still be explored

- **WHEN** selected writing describes a proportionate concern and the person requests ACT to explore how they respond to it
- **THEN** an optional ACT invitation may be grounded in that reported experience without labelling the concern distorted, denying the facts or requiring a corrective thought.

### Requirement: Bounded evaluated analysis

Journal analysis SHALL gate each enabled CBT/ACT approach on its evaluated model, versioned prompt/schema and validated output vocabulary. Cancellation and repetition controls SHALL apply to unchanged inputs and approach. Failure SHALL preserve manual work without automatic retry/model switching; acute-support output SHALL stop analysis and use existing verified France support without exercise assignments or a risk score.

#### Scenario: No fresh information

- **WHEN** the same selected source revisions and fields have already produced a result in the active analysis
- **THEN** the app offers correction, a chosen exercise, Pause or Return to Journal rather than another identical model request.

#### Scenario: Failure, refusal or cancellation

- **WHEN** a synthetic request times out, is refused, returns invalid output, is cancelled or completes after cancellation
- **THEN** no result or practice is applied, the app reports the actual outcome and does not retry or switch models automatically.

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

## ADDED Requirements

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
