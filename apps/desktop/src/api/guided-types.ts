import type { CbtActionPlan, CbtStatus } from './cbt-types';
import type { CbtExercise } from './practice-types';

export interface GuidedStep { key: string; label: string; question: string; support?: string }
export interface GuidedTemplate {
  id: string;
  exercise: CbtExercise;
  title: string;
  purpose: string;
  steps: readonly GuidedStep[];
}

/** Independent authored answers; the immutable template owns the meaning of each key. */
export interface GuidedExercise {
  id: string;
  date: string;
  sourceEntryId: string | null;
  templateId: string;
  revision: number;
  step: string;
  status: CbtStatus;
  answers: Record<string, string>;
  createdAt: number;
  updatedAt: number;
  completedAt: number | null;
  includeInInsights: boolean;
}

export interface GuidedTrash { exercise: GuidedExercise; deletedAt: number; expiresAt: number }
export interface GuidedActionRequest { guidedId: string; revision: number; operationId: string; step: string }
export interface GuidedApi {
  guidedExercises(): Promise<GuidedExercise[]>;
  guidedExercise(id: string): Promise<GuidedExercise>;
  saveGuidedExercise(exercise: GuidedExercise): Promise<GuidedExercise>;
  guidedExerciseHistory(id: string): Promise<GuidedExercise[]>;
  trashGuidedExercise(id: string, revision: number): Promise<void>;
  guidedTrash(): Promise<GuidedTrash[]>;
  restoreGuidedExercise(id: string): Promise<GuidedExercise>;
  deleteGuidedExercise(id: string): Promise<void>;
  createActionFromGuided(request: GuidedActionRequest): Promise<CbtActionPlan>;
}
