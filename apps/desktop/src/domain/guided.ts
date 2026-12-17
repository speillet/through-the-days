import registry from '../../../../crates/journal-core/assets/act-templates.json';
import cbtRegistry from '../../../../crates/journal-core/assets/cbt-templates.json';
import type { GuidedExercise, GuidedTemplate } from '../api/guided-types';
import type { CbtExercise } from '../api/practice-types';
import { newId } from './entry';

export const ACT_FRAMING = registry.framing;
export const ACT_TEMPLATES: readonly GuidedTemplate[] = registry.templates as GuidedTemplate[];
export const CBT_FRAMING = cbtRegistry.framing;
export const CBT_TEMPLATES: readonly GuidedTemplate[] = cbtRegistry.templates as GuidedTemplate[];
export const GUIDED_TEMPLATES: readonly GuidedTemplate[] = [...ACT_TEMPLATES, ...CBT_TEMPLATES];
export function isActExercise(exercise: CbtExercise): boolean {
  return ACT_TEMPLATES.some((template) => template.exercise === exercise);
}
export function guidedApproach(id: string): 'ACT' | 'CBT' {
  const template = guidedTemplate(id);
  return template && isActExercise(template.exercise) ? 'ACT' : 'CBT';
}
export function guidedFraming(id: string): string {
  return guidedApproach(id) === 'ACT' ? ACT_FRAMING : CBT_FRAMING;
}
export function guidedTemplate(id: string): GuidedTemplate | undefined {
  return GUIDED_TEMPLATES.find((template) => template.id === id);
}
export function templateForExercise(exercise: CbtExercise): GuidedTemplate | undefined {
  return GUIDED_TEMPLATES.find((template) => template.exercise === exercise);
}
export function newGuidedExercise(template: GuidedTemplate, date: string, sourceEntryId: string | null = null): GuidedExercise {
  return { id: newId(), date, sourceEntryId, templateId: template.id, revision: 0,
    step: template.steps[0].key, status: 'inProgress', answers: Object.fromEntries(template.steps.map((step) => [step.key, ''])),
    createdAt: 0, updatedAt: 0, completedAt: null, includeInInsights: true };
}
/** An authored excerpt, labelled by its actual template rather than as a legacy situation. */
export function guidedExcerpt(exercise: GuidedExercise): string {
  const template = guidedTemplate(exercise.templateId);
  const preferred = exercise.templateId === 'act.values-action.v1' ? ['value', 'action', 'context'] : exercise.templateId === 'cbt.positive-evidence.v1' ? ['observation', 'judgement', 'meaning', 'remember'] : template?.steps.map((step) => step.key) ?? [];
  const text = preferred.map((key) => exercise.answers[key] ?? '').find((text) => text.trim()) ?? '';
  return Array.from(text).slice(0, 280).join('');
}
