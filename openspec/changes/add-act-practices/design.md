# Journal-led ACT design

## Context

See proposal.md for the requested scope. The existing journal-led CBT flow already selects exact saved inputs, obtains per-request consent, validates quotes and creates flexible practice paths. Manual thought records and action plans have separate acknowledged persistence, histories, trash and reading evidence.

Observed constraints are concrete: `CbtSession` in crates/journal-core/src/cbt.rs has exactly seven answers, validates step <7 and permits intensity only at two thought-record positions. apps/desktop/src/domain/cbt.ts and ThoughtRecord.tsx hard-code those stages. `CbtExercise`, the practice-operation SQL CHECK and the attempt writer support only thoughtRecord, smallAction and problemSolving. cbt_evidence.rs reads answer 0 as a situation. Adding ACT is therefore not a content-only plug-in or a relabelling of saved CBT answers.

Confirmed constraints: D-030 requires ACT from selected journal inputs in the first delivered scope, plus manual offline exercises. D-023–025 retain exact consent and flexible dated continuation. Values are authored within exercises/paths; no global values manager is included. The exact draft questions still need O-012 content review. The storage and compatibility choices below are proposed engineering, not existing delivered support.

## Requirement ownership references

- `cbt-journal-analysis`: Sources: D-030 extends D-023–025. Unmodified selection, evidence, freshness, retention and shared `llm-assistance` requirements continue to apply.
- `cbt-practice-paths`: Sources: D-025 and D-030; act-practices owns the new guided answers and values. Existing explicit acceptance, source privacy and independent path lifecycle remain controlling.
- `cbt-worksheets`: Sources: D-014–D-015 and D-030. The existing action-plan authority retains predictions, scheduling, reminders, outcomes and history. `act-practices` owns the separate guided answers and values.
- `weekly-reviews`: Sources: D-025 and D-030; act-practices owns guided answers, cbt-worksheets owns actions and this capability owns weekly projection. Existing authored-note isolation remains unchanged.
- `personal-timeline`: Sources: D-025 and D-030; existing date, source-permission, freshness and Gentle-view rules remain controlling.

These references guide the delta reconciliation; existing requirements not modified by the change remain in force. Update the main capability Source sections during verified delivery rather than relying on delta preambles.

## Goals / Non-Goals

**Goals:** preserve the existing journal authority and legacy record meanings; make four bounded ACT templates available from manual and explicitly requested journal-led routes; keep every answer, AI contribution, action outcome and source dependency distinguishable; make recovery and older-reader behavior explicit before new data is written.

**Non-Goals:** replacing the legacy seven-step model, a general arbitrary form builder, a second plan/goal store, an AI-authored values profile, widening one-answer CBT help or writing corrections, or treating structural/model checks as evidence of clinical effectiveness.

## Decisions

All decisions in this section are engineering proposals to verify during implementation.

### A separate bounded guided-exercise aggregate

Keep the legacy `CbtSession` and its seven-stage renderer intact. Add a guided-exercise aggregate with a stable ID, immutable versioned template ID, chosen date, optional source reference, acknowledged revision, current step key, keyed text answers, explicit status, original creation/update/completion times and insight-inclusion choice. Empty text is missing input, not a score or inferred answer. The reviewed catalogue fixes the permitted step/answer keys and supports only the four templates in templates.md initially.

New guided records and timestamped history use their own journal tables and 30-day trash state. Unknown templates, versions, keys or extra payload fields are rejected at write/restore boundaries; a renderer that cannot interpret an existing version reports compatibility without rewriting it as CBT. Registry content for an already saved version remains available unchanged. A reviewed content change receives a new versioned ID.

A future template/version that an earlier reader cannot interpret also needs the reader-version decision rechecked before it is saved; changing a catalogue ID alone is not a compatibility boundary. Keep older definitions available, and raise the minimum reader version unless frozen fixtures prove the earlier reader can preserve the new record safely.

Alternative considered: generalise the seven-answer session in place. Rejected for this slice because indexes, intensity assumptions, history rendering and derived excerpts already have CBT-specific meaning. Reuse the established draft/save/leave-guard infrastructure, not its seven-question semantics. The new aggregate remains bounded rather than allowing arbitrary model-defined questions. This proposed trade-off is recorded in [ADR 0006](../../../docs/adr/0006-keep-act-guided-exercises-distinct-from-legacy-thought-records.md).

### One authority for each kind of content

Journal prose stays with the entry. Guided answers and their value field stay with their guided exercise. Authored path targets/notes stay with the path. Approved AI hypotheses, source quotes and provenance remain separately identified in retained analysis; they are not default answers. Personal values start empty and can be authored in the exercise or path notes without creating a global value entity, goal or completion state.

An explicit ACT action uses the existing `CbtActionPlan` authority for the finite step, predictions, scheduling, reminders, outcomes and history. Add a typed ACT-origin association rather than putting a guided ID into the legacy `sessionId` field or duplicating plan outcomes in guided answers. Creating a plan is an explicit operation, not a side effect of answering, finishing reflection or accepting an AI suggestion. Any copied authored step is previewed/editable; generated text is never silently promoted to an authored value.

### Typed practice attempts and atomic creation

Extend the existing practice link to exactly one legacy worksheet, plan or guided exercise. Existing worksheet/plan APIs and identities remain valid; attempts carry their record kind and guided template identity for rendering/navigation. The practice path remains a container, never another answer store. Starting another dated ACT attempt creates a new guided record; resuming opens the acknowledged one. An optional ACT-origin plan stays independently addressable and its follow-up can be reached from the originating reflection/path without fabricating a second answer authority or extra observation.

Use the existing single journal write transaction for path acceptance, first exercise, typed association, operation-id idempotency and history. A lost acknowledgement followed by retry returns the same committed result. Later attempt creation and explicit ACT-action creation have their own operation IDs; the operation becomes retryable only against its original identity/payload. Revision conflicts preserve pending text. Save/Skip/Pause/Return and supported close/quit use the existing acknowledged draft and flush boundary; no success is reported before commit.

### Journal analysis selects an approach explicitly

Proposed navigation names the combined manual catalogue CBT & ACT, with clear method/purpose labels. The journal's Explore this entry route opens the existing source-selection flow and a visible approach choice; it does not send anything merely by opening. These are first-party English copy proposals to verify with the delivered layout, not current interface labels.

Reuse the exact selected-source manifest and native provider boundary. Add a visible requested approach CBT or ACT, with Both only by explicit selection. Preserve CBT for legacy/default entry points. The approach is included in the exact preview, request identity/repetition key, evaluated configuration and saved generated provenance. Changing it cannot reuse a previous approval or start a request.

The existing evidence/qualifying-quote rules remain: exact selected language/revision, zero to two tentative hypotheses, missing cycle elements unknown, recurrence only across at least two chosen dates, and correction/rejection before saving. For the hypothesis being explored, allow at most two delivered exercise choices total across the requested approaches, never two per method. Do not invent a thinking error merely to recommend ACT. An ACT exercise can change the person's relationship to a thought without requiring a truth dispute; an AI interpretation still must not endorse unsupported factual conclusions or assign personal values.

Extend native allowed exercise/method enums, structured schema and validators deliberately. A new versioned prompt/schema/model gate must pass ACT source, stance, method-filtering and bound cases before any model can enable ACT analysis. Do not enable ACT by merely widening the old shared enum, silently switch models, retain unsupported output or broaden the one-answer help surface. Manual work remains available while AI is unavailable; an initial manual slice is not completion of the confirmed journal-led scope.

### Privacy, history and projections

Retain only explicitly accepted generated analysis, with method/model/prompt/schema provenance distinct from authored material. Follow the existing source-revision checks before send, acceptance and display. Source edits hide stale interpretations; exclusion/trash removes affected active evidence; permanent source deletion or explicit generated-content clearing scrubs affected generated content from current and retained history. Preserve independently authored values, answers and notes. Logs remain technical metadata only, without private prompts or responses.

Extend the shared read-only evidence query with a typed ACT source containing its template identity and an appropriate excerpt selected by the template contract. Do not call answer 0 a situation for every template. Count each eligible exercise once on its chosen date; keep completion, action outcomes, path associations, journal actions and wins distinct. Reuse transitive source/origin permissions, freshness tokens and late-reply guards, including parents outside the viewed dates. Weekly notes remain independently editable. The exercise timeline layer stays initially hidden, keeps its existing journal-filter scope and opens the exact typed source. Gentle view hides numerical totals while keeping qualitative authorised records available.

## Risks / Trade-offs

- **An ACT label hides a CBT worksheet** → separate template/version semantics and verify every displayed question rather than renaming the seven original answers.
- **Acceptance sounds like approving harm or a false claim** → keep the exact internal-experience framing in templates.md, voluntary exits and shared calibrated AI stance; test proportionate concerns and unsupported certainty.
- **Two methods double suggestion volume** → enforce the two-option total for the selected hypothesis natively and in rendered results.
- **A template update changes old answer meanings** → immutable versioned catalogue content, keyed answers and old-version resume/restore fixtures.
- **A plan is counted twice or completion becomes value achievement** → existing plan authority, typed origin/attempt links and explicit projection tests for reflection versus action.
- **Private generated targets survive in history after source revocation** → extend the existing generated-data scrubber to ACT provenance/history while keeping authored fields separate.
- **New records are opened by an older reader or lost in downgrade** → minimum-reader compatibility barrier, protected backup and explicit rollback limits below.

## Migration Plan

1. Recheck the latest schema allocation and integrate the earlier emotion-vocabulary compatibility barrier first. The baseline was schema 5; the emotion implementation allocates schema 6 after checking commit `ee357c58a677e7f1075e4173630fa3d37b0126fc`. ACT schema 7 remains proposed, not implemented or an immutable allocation. Record any rebased allocation change in the final design and fixtures.
2. Before upgrade, publish and validate the existing protected pre-migration backup. In one versioned transaction, add bounded guided tables/history, typed attempt/origin associations and operation support; retain legacy session/plan payloads and histories without invented ACT data. Activate the minimum-reader barrier before committing new-format content. See proposed [ADR 0005](../../../docs/adr/0005-gate-expanded-records-with-a-reader-version.md).
3. Extend the exact schema/record validators, encrypted backup copy/inventory, restore, purge, erasure and safety-backup record detection. Cover active-only, trash-only, guided-only and path-only journals. A backup with an unsupported template or malformed/ambiguous association must fail before replacing the current journal. Restore with a newer build upgrades a supported older backup to that build's current schema; it does not produce an old-reader-compatible journal.
4. Verify old supported backups and histories, failure/interruption before commit and rollback of uncommitted migration. After committed upgrade, downgrade requires preserving the newer journal and using the compatible older build to restore its pre-upgrade backup into an isolated location. Do not down-convert in place, merge post-upgrade IDs/ACT records into an old format or imply that earlier backups contain newer authored work.

## Verification

Use public journal/native command boundaries with real temporary SQLite fixtures and synthetic content. Test template-key/version limits, legacy seven-answer preservation, distinct attempts, operation retries, stale revisions, ACT-origin plan authority, explicit outcomes, multilingual answers, trash/history, protected migration/recovery and supported quit-flush failure. Compiled WebKit/Chromium journeys cover both entry routes, exact method/source consent, no hover/open/save AI calls, corrected/rejected hypotheses, offline resume, Gentle view and source revocation during delayed work.

The model gate adds synthetic defusion versus factual endorsement, non-distorted concerns, user-authored values versus inference, request-method mismatch, at-most-two choices, quoted instructions, multilingual citation accuracy, sparse/one-day recurrence, refusal/cancellation, source invalidation and acute-support cases. Model/prompt changes require affected-surface evaluations; a valid JSON response is insufficient. Run only explicitly authorised small synthetic live checks if needed, recording actual requests/results without storing keys or claiming clinical validation. Native physical-key/VoiceOver/Keychain and other original milestone acceptance remain explicit human checks.

## Open review gate

O-012 content review of all exact English questions/support copy is still open. The confirmed journal-led plus manual scope is settled; the draft content and proposed storage/reader decisions must be reviewed before dependent implementation. This change plans application work only and provides no delivered ACT evidence.
