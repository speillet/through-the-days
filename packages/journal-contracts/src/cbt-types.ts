import type { AiStatus } from "./types";
/** Authored CBT records. Timestamps and revisions are acknowledged by journal-core. */
export interface CbtAnswer { text: string; intensity: number | null; nextStep: string }
export interface RetainedCbtPrompt { id: string; step: number; text: string; sourceQuote: string; model: string; promptVersion: string; savedAt: number }
export type CbtStatus = 'inProgress' | 'paused' | 'completed';
export interface CbtSession {
  id: string; date: string; sourceEntryId: string | null; revision: number;
  step: number; status: CbtStatus; answers: CbtAnswer[]; retainedPrompts: RetainedCbtPrompt[];
  createdAt: number; updatedAt: number; completedAt: number | null;
  includeInInsights: boolean;
}
export type CbtPlanKind = 'activation' | 'problemSolving';
export type CbtEffort = 'low' | 'medium' | 'high';
export type CbtOutcome = 'done' | 'partly' | 'notYet' | 'noLongerRelevant';
export interface CbtActionPlan {
  id: string; date: string; sessionId: string | null; sourceEntryId: string | null;
  revision: number; kind: CbtPlanKind; step: string; prediction: string; effort: CbtEffort | null;
  problem: string; controllable: string; uncontrollable: string; options: string[];
  plannedLocalTime: string; plannedTimeZone: string; plannedAt: number | null;
  obstacles: string; adaptation: string; reviewLocalTime: string; reviewTimeZone: string;
  reviewAt: number | null; reminderEnabled: boolean; reminderConsumedAt: number | null;
  outcome: CbtOutcome | null; observation: string; lesson: string; outcomeAt: number | null;
  createdAt: number; updatedAt: number; includeInInsights: boolean;
  /** Typed guided-reflection origin; legacy sessionId keeps its original meaning. */
  guidedExerciseId?: string | null;
}
export interface CbtTrashItem { session: CbtSession; deletedAt: number; expiresAt: number }
export interface CbtPlanTrashItem { plan: CbtActionPlan; deletedAt: number; expiresAt: number }

export interface CbtWorksheetSource {
  id: string; date: string; revision: number; status: CbtStatus; situation: string;
  createdAt: number; updatedAt: number; completedAt: number | null;
  sourceEntryId: string | null; sourceEntryRevision: number | null;
}
export interface CbtPlanSource {
  id: string; date: string; revision: number; kind: CbtPlanKind;
  step: string; prediction: string; outcome: CbtOutcome | null; observation: string; lesson: string;
  createdAt: number; updatedAt: number; outcomeAt: number | null; reviewTimeZone: string;
  sourceEntryId: string | null; sourceEntryRevision: number | null;
  sessionId: string | null; sessionRevision: number | null;
  guidedExerciseId?: string | null; guidedExerciseRevision?: number | null;
}
export interface GuidedSource {
  id: string; date: string; revision: number; templateId: string; title: string; excerpt: string; status: CbtStatus;
  createdAt: number; updatedAt: number; completedAt: number | null;
  sourceEntryId: string | null; sourceEntryRevision: number | null;
}
export interface CbtEvidence { started: number; completed: number; worksheets: CbtWorksheetSource[]; plans: CbtPlanSource[]; guided?: GuidedSource[] }

export interface CbtApi {
  cbtEvidence(from: string, to: string): Promise<CbtEvidence>;
  cbtSessions(): Promise<CbtSession[]>;
  cbtSession(id: string): Promise<CbtSession>;
  saveCbtSession(session: CbtSession): Promise<CbtSession>;
  cbtSessionHistory(id: string): Promise<CbtSession[]>;
  trashCbtSession(id: string, revision: number): Promise<void>;
  cbtTrash(): Promise<CbtTrashItem[]>;
  restoreCbtSession(id: string): Promise<CbtSession>;
  deleteCbtSessionPermanently(id: string): Promise<void>;
  cbtActionPlans(): Promise<CbtActionPlan[]>;
  cbtActionPlan(id: string): Promise<CbtActionPlan>;
  saveCbtActionPlan(plan: CbtActionPlan): Promise<CbtActionPlan>;
  cbtActionPlanHistory(id: string): Promise<CbtActionPlan[]>;
  trashCbtActionPlan(id: string, revision: number): Promise<void>;
  cbtPlanTrash(): Promise<CbtPlanTrashItem[]>;
  restoreCbtActionPlan(id: string): Promise<CbtActionPlan>;
  deleteCbtActionPlanPermanently(id: string): Promise<void>;
  cbtReviewReminders(): Promise<CbtActionPlan[]>;
  dismissCbtReviewReminder(id: string, revision: number): Promise<CbtActionPlan>;
}

export interface CbtSuggestion { kind: 'evidence' | 'context' | 'exceptions' | 'supported' | 'preference' | 'selfCorrection' | 'smallAction' | 'pause'; text: string; sourceQuote: string }
export interface CbtRequest { reflectionId?: string; model: string; step: number; text: string }
export interface CbtResult { support: boolean; suggestions: CbtSuggestion[]; model: string; promptVersion: string }
export interface OpenAiApi {
  openaiStatus(): Promise<AiStatus>;
  saveOpenaiKey(key: string): Promise<AiStatus>;
  checkOpenaiKey(): Promise<AiStatus>;
  removeOpenaiKey(): Promise<AiStatus>;
  selectOpenaiModel(model: string): Promise<AiStatus>;
  requestCbtSuggestions(request: CbtRequest): Promise<CbtResult>;
  cancelOpenaiRequest(): Promise<void>;
}
