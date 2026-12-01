import type { CbtActionPlan, CbtOutcome, CbtPlanKind, CbtSession } from '../api/cbt-types';
import { newId } from './entry';

export const CBT_STEPS = [
  { label: 'Situation', question: 'What happened, and when and where?' },
  { label: 'Emotions', question: 'What emotions did you notice, and how strong were they (0–10)?' },
  { label: 'Automatic thought', question: 'What thought went through your mind?' },
  { label: 'Supporting facts', question: 'What observable facts support that thought?' },
  { label: 'Another perspective', question: 'What facts or exceptions might offer another perspective?' },
  { label: 'Balanced thought', question: 'What balanced thought feels believable to you?' },
  { label: 'Afterwards', question: 'How do you feel now, and is there a small step you would like to try?' },
] as const;

export const CBT_OUTCOMES: readonly { value: CbtOutcome; label: string }[] = [
  { value: 'done', label: 'Done' }, { value: 'partly', label: 'Partly' },
  { value: 'notYet', label: 'Not yet' }, { value: 'noLongerRelevant', label: 'No longer relevant' },
];

export function newThoughtRecord(date: string, sourceEntryId: string | null = null): CbtSession {
  return { id: newId(), date, sourceEntryId, revision: 0, step: 0, status: 'inProgress',
    answers: CBT_STEPS.map(() => ({ text: '', intensity: null, nextStep: '' })),
    retainedPrompts: [], createdAt: 0, updatedAt: 0, completedAt: null, includeInInsights: true };
}

export function newActionPlan(date: string, kind: CbtPlanKind, timeZone: string, sessionId: string | null = null): CbtActionPlan {
  return { id: newId(), date, kind, sessionId, sourceEntryId: null, revision: 0,
    step: '', prediction: '', effort: null, problem: '', controllable: '', uncontrollable: '', options: ['', '', ''],
    plannedLocalTime: '', plannedTimeZone: timeZone, plannedAt: null,
    obstacles: '', adaptation: '', reviewLocalTime: '',
    reviewTimeZone: timeZone, reviewAt: null, reminderEnabled: false, reminderConsumedAt: null,
    outcome: null, observation: '', lesson: '', outcomeAt: null, createdAt: 0, updatedAt: 0,
    includeInInsights: true };
}

export function outcomeLabel(outcome: CbtOutcome | null): string {
  return CBT_OUTCOMES.find((item) => item.value === outcome)?.label ?? 'Not reviewed';
}
