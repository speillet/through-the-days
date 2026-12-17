# Extended offline exercise library: content for review

Status: exact English version-1 contents approved by the user on 17 December 2026 (D-043), resolving the remaining P2 content review in O-012. Content approval is not delivery evidence. The canonical ACT values/action contents are already approved by D-031 and are not being reopened.

## Shared framing for the new CBT reflections

Every question is optional. These reflections invite you to examine a concern or notice something you might overlook. You do not have to think positively, feel better or take action. Leave any question blank, pause or return to your journal whenever you want.

These are reflection tools, not a diagnosis or a treatment prescription. An unanswered question or an unreviewed action is not a failure.

## Behavioural Experiment

Catalogue title: **Behavioural experiment**

Purpose: **Compare a prediction with what you observe in a small step you choose.**

Preview support: **Choose only a step that feels safe and manageable. You can adapt it, leave it unscheduled or decide not to try it. This is not an instruction to confront a fear, change treatment or take a risk.**

Route: the existing behavioural-activation action-plan form and authority (`kind: activation`). This catalogue entry creates no new exercise definition, session or parallel experiment record. Existing exact questions remain authoritative, including:

- What small step would you like to try?
- What do you predict might happen?
- What might get in the way?
- How could you make it smaller or adapt it?
- When you return to it: optional review time, outcome, observation and learning.

Optional output: one existing action plan, with person-authored prediction and later observation/learning. No automatic task, outcome, reminder or journal-completion change.

## Coping Estimate

Catalogue and reflection title: **Coping estimate**

Purpose: **Explore an uncertain concern alongside the support and responses available to you.**

Immutable ID: `cbt.coping-estimate.v1`, approach `cbt`, version `1`.

1. `concern`
   - Question: **What concern or prediction would you like to look at?**
   - Support: **Use your own words. You do not need to imagine a worst case or describe anything you would rather leave private.**
2. `known`
   - Question: **What do you know so far, and what is still uncertain?**
   - Support: **Separate observations from guesses if that is useful. Uncertainty can stay unresolved; no probability score is needed.**
3. `resources`
   - Question: **What support or experience might help you respond?**
   - Support: **You might consider a person, a practical resource or something you have handled before. It is also okay not to know yet.**
4. `response`
   - Question: **If a difficulty arose, what manageable response could you choose?**
   - Support: **This could include asking for help, setting a boundary, taking a pause or making a step smaller. You do not have to commit to an action.**
5. `review`
   - Question: **What would you like to remember when you return to this concern?**
   - Support: **A question, a support to explore or an honest statement of uncertainty is enough. Feeling better is not required.**

Optional output: a dated, versioned reflection containing only the answers the person chooses to save. No generated coping score, predicted success, inferred diagnosis or automatic action plan.

## Positive Evidence Journal

Catalogue and reflection title: **Positive evidence journal**

Purpose: **Record specific observations that a harsh general judgement might leave out.**

Immutable ID: `cbt.positive-evidence.v1`, approach `cbt`, version `1`.

1. `judgement`
   - Question: **Is there a general judgement about yourself that you would like to examine?**
   - Support: **You can name a thought in your own words or leave this blank. The thought does not have to be treated as a fact.**
2. `observation`
   - Question: **What specific observation would you like to record?**
   - Support: **Something small or ordinary counts: what you did, tried, noticed or heard. You do not have to find a success or make a difficult day sound positive.**
3. `meaning`
   - Question: **How, if at all, does this observation affect that judgement?**
   - Support: **Consider both what it suggests and what it cannot establish. An exception can matter without proving that everything is fine.**
4. `remember`
   - Question: **What fair description would you like to keep from this?**
   - Support: **Choose wording you can believe, including something mixed or uncertain. You can also keep just the observation.**

Optional output: one dated, versioned reflection. It is not a separate daily journal, a positivity quota, an automatically created win or an obligation to endorse praise.

## Values-to-Action Reflection: approved reuse

Catalogue label: **Values-to-action reflection**. The opened reflection keeps its canonical title **What matters, one small step**.

Reference the exact existing `act.values-action.v1` definition, version `1`, in [the immutable ACT asset](../../../../crates/journal-core/assets/act-templates.json). Keep its ACT framing, five optional questions and support copy unchanged, including person-chosen values and manageable action. D-031 already approves these contents.

Optional output and route: the existing ACT guided record and its existing optional action-plan link. No second definition, record format, approval, plan, outcome or review authority.

## Content rationale and limits

These are original application prompts, not reproduced clinical worksheets or a claim of clinical validation. The [NHS thought-record overview](https://www.nhs.uk/every-mind-matters/mental-wellbeing-tips/self-help-cbt-techniques/thought-record/) describes examining a situation, thoughts and evidence with a more realistic or neutral perspective. [CCI's self-esteem resources](https://www.cci.health.wa.gov.au/Resources/Looking-After-Yourself/Self-Esteem) include recording concrete examples and qualities. Those general ideas inform the bounded reflections; the application does not prescribe a therapeutic programme or claim that completing them will improve symptoms.

All new questions are optional. Authored answers remain separate from any later AI suggestion. Manual use makes no provider request, and the original thought record, activation/problem-solving plans and ACT contents remain available.
