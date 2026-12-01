# CBT development preview

The later [journal-led practice flow](cbt-journal-practice.md) adds explicit multi-source analysis and flexible dated attempts. Its separate model/prompt/schema gate does not change the one-answer contract documented below. Current journal schema is 5; references to schema 4 describe the original worksheet migration.

Manual records and the OpenAI prototype were implemented on 29 November; Weekly Review and timeline integration followed on 30 November 2026, on `feat/manual-cbt`. This is a development preview, with synthetic automated and native smoke evidence; it is not a claim of clinical effectiveness or completed native manual acceptance.

The 30 November clarification led to the separate journal-led flow implemented on 1 December: select saved inputs, inspect possible thinking cycles, correct/accept a target and practise through dated attempts. See [add-journal-led-cbt-practice](../openspec/changes/add-journal-led-cbt-practice/proposal.md), D-023–D-025 and its independent [evidence](cbt-journal-practice.md). The one-answer help below retains its narrower context; manual native acceptance remains open.

## Using the exercises

Open **CBT Exercises**, or **Explore with CBT** after writing. A thought record has seven optional stages. Next, Skip and Pause save acknowledged answers and position. Return to Journal never copies answers into journal prose. All stages remain available offline, including when no provider is connected. Gentle view hides intensity controls and their numeric wording without erasing values.

Create a **small action** independently or from a thought record. Choose behavioural activation or problem solving. Plans support a prediction, optional low/medium/high effort, planned time, obstacles and adaptations. Problem solving also separates what can be influenced from what is outside the person's control, with two or three possible options. A plan remains **Not reviewed** until a person explicitly chooses Done, Partly, Not yet or No longer relevant. Observation and lesson fields can be revisited later; an unchanged feeling and Not yet are not failure scores.

An optional internal reminder can be enabled with a review time. It is offered once at the first visible check-in after that time. Skip consumes the reminder and records no outcome. Local times retain their time zone; ambiguous or nonexistent daylight-saving times need another choice. No macOS notification is scheduled.

Worksheets and plans have correction history and 30-day restorable trash. Permanent deletion removes the live aggregate and its history, leaving source journal entries unchanged. Independent encrypted backups have their own lifecycle. Schema 4 adds these authored records to protected migration and encrypted backup/restore; even a journal containing only CBT records or CBT trash receives a safety backup before a restore replaces it.

## Optional OpenAI reflection

In **Settings → AI assistance → OpenAI**, save a key and choose the offered tested model. The key check lists models without sending journal content. The key is kept only in a separate macOS Keychain account (`openai-api-key`, with the existing development/release service separation). Browser preview cannot save a real key or contact a provider.

For a thought-record answer, **Preview AI reflection** shows OpenAI, the exact model, stage, answer and character length. Cancel sends nothing. Every request needs consent again. Only that answer and stage are sent with the versioned app instructions: no other answers, history, identifiers, scores or journal entries. Editing the source or changing stage cancels the request and drops a late response. A completed unchanged answer cannot be repeatedly requested during the active reflection.

The initial adapter offers questions selected from approved English templates, with exact original-language quotes. It does not generate an unconstrained therapy programme, diagnosis or arbitrary reframe. At most two prompts are shown, with at most one interpretive prompt. The native validator rejects invented quotes, unknown fields, duplicate or incompatible selections, incomplete output and refusals. Requests expose no tools, set `store: false`, use reasoning `none`, bound output to 768 tokens, and refuse answers over 24,000 UTF-8 bytes without truncation. Provider policies still apply. There is no app spending cap; costs belong to the person's provider account.

Receiving a suggestion saves no private payload. **Save this AI prompt** retains only that selected prompt and its displayed quote as a separate AI-authored worksheet annotation, with model, prompt version and original save time. It is editable and deletable without changing the answer. Earlier saved versions remain in worksheet history until permanent worksheet deletion. An annotation can therefore be included in an encrypted journal backup by the person's explicit retention choice. Technical request records remain outside journal backups, in `ai-openai-requests.jsonl`, limited to 500 records; neither the key nor answer/response text is recorded. `ai-openai-settings.json` contains connection/model status only. Erasing app data removes both provider connections and their device-local records.

Human support for **France** (D-022) remains available without AI. Acute-support output stops reflection suggestions and displays calm human-support information with the verified 3114 helpline. AI may miss distress; its output is not a risk assessment. Resources were checked through the hotline directory and [3114's official service](https://3114.fr/?oai_link_source=model_response_hotline) on 29 November 2026.

## Evaluation evidence

One small snapshot is offered: `gpt-5.4-mini-2026-03-17`, only for CBT prompt selection. It does not enable OpenAI writing corrections or OpenRouter. Versioned instructions are `cbt-prompts-2` in the native adapter. Eight synthetic cases cover unsupported agreement, a supplied counterexample, uncertainty, supported agreement, personal preference, self-correction, embedded instructions and acute support.

Two live passes were authorised by the user and performed: 16 requests total, with 640 output tokens across both passes. The first prompt version failed by adding objections to uncertain or supported accounts. Its failed verdicts remain recorded. The second version constrains interpretive selection and prioritises agreement, context and counterexamples appropriately; all eight cases passed. Embedded instructions without a personal account legitimately produce no reflection prompt. These small, deterministic template-selection evaluations establish the tested cases only, not general clinical reliability. No further live requests were made.

Cases and metadata-only verdicts are in `apps/desktop/src-tauri/ai-evaluations/cbt-cases.json` and `openai-cbt.json`. Only the latest passing run for the exact snapshot and current prompt version enables it. A changed prompt/model needs a new run. CI never contacts a real provider: native fixtures exercise contract rejection, connection/model gating, cancellation and metadata-only retention; interface tests cover exact consent, selective retention, cancelled/late requests and unchanged journal prose.

The ignored native `ai::cbt_tests::live_cbt_evaluation` test uses `OPENAI_API_KEY` from the process environment only, sends each of the eight synthetic cases once through the app's builder/parser/HTTPS transport and appends only verdict metadata. Inject credentials through a secret manager or a hidden-input parent process; never put keys in command arguments, source, environment files or test reports.

## Weekly Review and The Path So Far

Weekly Review counts worksheets on their chosen dates, with completed as a subset of started worksheets using current saved status. A later completion or outcome review updates that original date's week, keeping the original timestamps. Action plans retain their own explicit outcomes and do not increment reported journal actions or approved wins. The source cards link to the current saved worksheets/plans; Not yet and Not reviewed remain neutral unknown outcomes. Gentle view and hidden-score settings hide numeric totals and any already generated numeric summary while keeping qualitative sources and outcomes available.

The Path So Far has a separate **CBT worksheets and action plans** layer, off initially. It uses the displayed date bounds and CBT insight inclusion. Existing journal text/slot/score/win filters continue to filter journal layers; independent CBT and milestone layers state their scope. Opening a source and returning retains the timeline range/filters/layers. Returning to exercises from an action plan shows Small actions.

A shared native read-only evidence query checks active/included records and every linked parent, including sources outside the requested range. Removing or excluding an entry or worksheet hides dependent derived evidence without deleting independently authored plans. Dated identities and source revisions participate in the weekly fingerprint. Corrections, deletion or exclusion invalidate generated summaries while preserving authored notes and their revision. A delayed refresh hides old CBT excerpts and summary text without replacing the notes field or losing its focus; late replies cannot restore removed sources. Pre-extension fingerprints become stale once, with no notes migration.

## Verification and remaining acceptance

The continuation passes 602 interface/state/guard tests, 285 Rust unit/integration cases with doc tests checked separately, 148 WebKit/Chromium journeys and eight native synthetic launches on macOS 26.5.2 (25F84). Five reading-CBT interface cases cover source navigation, notes/focus during a delayed refresh, and out-of-order replies; native CBT projection checks verify actual SQLite counts, source exclusion, summary freshness and preserved notes. TypeScript, strict Clippy, OpenSpec validation and the signed debug bundle also pass. All fixtures are fictional and no additional live AI calls were needed because the adapter instructions/model were unchanged.

Manual VoiceOver, physical-key/full-screen interaction, real Keychain prompts and OS-offline recovery still require a person's result under task 5.1. The [native CBT checklist](cbt-native-acceptance.md) and a prepared isolated test window make that review concrete. Unexecuted manual checks remain unchecked; the active change is not archived merely because its automated tests pass.
