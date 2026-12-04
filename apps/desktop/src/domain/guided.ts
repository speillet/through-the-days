import registry from '../../../../crates/journal-core/assets/act-templates.json';
import type { GuidedExercise, GuidedTemplate } from '../api/guided-types';
import type { CbtExercise } from '../api/practice-types';
import { newId } from './entry';

export const ACT_FRAMING = registry.framing;
export const ACT_TEMPLATES: readonly GuidedTemplate[] = registry.templates as GuidedTemplate[];
export function guidedTemplate(id: string): GuidedTemplate | undefined {
  return ACT_TEMPLATES.find((template) => template.id === id);
}
export function templateForExercise(exercise: CbtExercise): GuidedTemplate | undefined {
  return ACT_TEMPLATES.find((template) => template.exercise === exercise);
}
export function newGuidedExercise(template: GuidedTemplate, date: string, sourceEntryId: string | null = null): GuidedExercise {
  return { id: newId(), date, sourceEntryId, templateId: template.id, revision: 0,
    step: template.steps[0].key, status: 'inProgress', answers: Object.fromEntries(template.steps.map((step) => [step.key, ''])),
    createdAt: 0, updatedAt: 0, completedAt: null, includeInInsights: true };
}
/** An authored excerpt, labelled by its actual ACT template rather than as a CBT situation. */
export function guidedExcerpt(exercise: GuidedExercise): string {
  const template = guidedTemplate(exercise.templateId);
  const preferred = exercise.templateId === 'act.values-action.v1' ? ['value', 'action', 'context'] : template?.steps.map((step) => step.key) ?? [];
  const text = preferred.map((key) => exercise.answers[key] ?? '').find((text) => text.trim()) ?? '';
  return Array.from(text).slice(0, 280).join('');
}
