# Add AI providers and writing corrections

## Why

The person wants optional AI help through their own provider account: corrections of what they type now, and CBT suggestions later. The journal must keep working without it, and nothing may leave the Mac without a consent the person gives for that request.

## What Changes

- Let the person connect an AI provider with their own API key, kept only in macOS Keychain: Claude first, then OpenAI, then OpenRouter (D-018). There is no local model adapter.
- Let the person choose, for the connected provider, a model the app has tested, with a default: Claude Opus 5.5 for Claude (D-018).
- Add requested spelling, grammar and punctuation corrections for Today's writing, Weekly Review notes and CBT worksheet answers (D-019). Every request shows exactly what will be sent and needs its own consent; the person accepts or rejects each correction; the text keeps its language and stays the person's own, with no AI mark.
- Move the shared llm-assistance policy here from add-cbt-companion. Corrections are now the first assistant surface to ship; CBT suggestions, Ask My Journal and later assistants reuse the same policy and providers.
- Keep the proposal and its tasks visibly unimplemented until verification.

## Capabilities

### New Capabilities

- ai-providers: Connection with the person's own key, Keychain storage, tested model choice, requests only to the chosen provider.
- writing-corrections: Requested mechanical corrections, reviewed one by one, that leave the text the person's own.
- llm-assistance: Moved from add-cbt-companion without changing its intent. Shared consent, privacy, validation and stance policy for every in-app assistant; local-model operation is removed (D-018), and corrected text keeps its own language.

### Modified Capabilities

None. Today's editor, Weekly Review notes and seven-stage thought-record answers gain a requested action; accepted corrections go through their existing saves, whose delivered requirements are unchanged.

## Impact

Dependencies: build-offline-journal and add-journal-reading (editor, Weekly Review notes). Corrections of worksheet answers need add-cbt-companion's manual worksheets; add-cbt-companion's CBT suggestions depend on this change.

Sources: D-018, D-019 and D-020 (29 November 2026); D-008; README_THROUGH_THE_DAYS.md §§0, 4.4, 18.3 and 18.5; acceptance cases 19, 20, 23, 35, 36 and 37; [ADR 0004](../../../docs/adr/0004-use-remote-ai-providers-with-the-persons-own-key.md).

Out of scope: rewording for style or clarity, translation, automatic or background corrections, corrections of titles, guided reflection answers, actions or wins, local models, and an app-managed provider account. Requests are billed to the person's own key.

D-044 resolves the remaining O-005 question: corrections remain purely mechanical even when the text describes acute distress, with France human-support resources available locally on request. D-020 settles context and cost limits: one field per request, its length shown in the preview, no app spending cap.

Status: the Claude connection and Today/Weekly Review note/seven-stage thought-record answer correction request/review are implemented and verified with synthetic providers (9/13 tasks complete). Their gated behavior is recorded in openspec/specs/ai-providers/ and openspec/specs/writing-corrections/. No model or native correction action is enabled by the committed evaluation results yet. Live model evaluation, shared interpreting-assistant closure and further correction providers remain unchecked in this active change.
