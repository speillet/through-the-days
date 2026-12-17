import type { CbtActionPlan, CbtSession } from './cbt-types';
import type { GuidedExercise } from './guided-types';
import type { Slot } from './types';

export type CbtSourceField =
  'writing' | 'intention' | 'proudOf' | 'difficulty' | 'nextStep' | 'helped' | 'learned';
export interface CbtSourceSelection {
  entryId: string;
  revision: number;
  field: CbtSourceField;
}
export interface CbtJournalSource extends CbtSourceSelection {
  date: string;
  slot: Slot;
  text: string;
}
export interface CbtSourceManifest {
  sources: CbtJournalSource[];
  fingerprint: string;
  characters: number;
  days: number;
  bytes: number;
}
export type CbtExercise = 'thoughtRecord' | 'smallAction' | 'problemSolving'
  | 'copingEstimate' | 'positiveEvidence'
  | 'actDefusion' | 'actPresentMoment' | 'actAcceptance' | 'actValuesAction';
export type CbtApproach = 'cbt' | 'act' | 'both';
export type CbtHypothesisKind =
  | 'broadConclusion'
  | 'prediction'
  | 'othersView'
  | 'demandingStandard'
  | 'avoidance'
  | 'rumination'
  | 'actExperience';
export interface CbtQuote {
  source: string;
  quote: string;
}
export interface CbtCycle {
  situation: CbtQuote | null;
  thought: CbtQuote | null;
  feeling: CbtQuote | null;
  response: CbtQuote | null;
  shortTerm: CbtQuote | null;
  longerTerm: CbtQuote | null;
}
export interface CbtHypothesis {
  kind: CbtHypothesisKind;
  recurring: boolean;
  evidence: CbtQuote[];
  qualifying: CbtQuote[];
  cycle: CbtCycle;
  exercises: CbtExercise[];
}
export interface CbtRetainedSource {
  selection: CbtSourceSelection;
  date: string;
  slot: Slot;
}
export interface CbtRetainedAnalysis {
  /** Older retained analyses are CBT. */
  approach?: CbtApproach;
  model: string;
  promptVersion: string;
  schemaVersion: string;
  hypothesis: CbtHypothesis;
  sources: CbtRetainedSource[];
}
export interface CbtPractice {
  id: string;
  revision: number;
  target: string;
  targetOrigin: 'person' | 'aiAccepted';
  exercise: CbtExercise;
  notes: string;
  status: 'active' | 'paused' | 'finished';
  reviewLocalTime: string;
  reviewTimeZone: string;
  reviewAt: number | null;
  createdAt: number;
  updatedAt: number;
  finishedAt: number | null;
  analysis: CbtRetainedAnalysis | null;
}
export interface CbtPracticeAttempt {
  session: CbtSession | null;
  plan: CbtActionPlan | null;
  /** Absent in older preview snapshots; current native responses return null when unused. */
  guided?: GuidedExercise | null;
}
export interface CbtPracticeCreated {
  practice: CbtPractice;
  attempt: CbtPracticeAttempt;
}
export interface CbtPracticeTrash {
  practice: CbtPractice;
  deletedAt: number;
  expiresAt: number;
}
export type CbtAnalysisStance =
  'explore' | 'insufficientEvidence' | 'supported' | 'preference' | 'selfCorrection' | 'pause';
export interface CbtAnalysisOutput {
  acuteSupport: boolean;
  stance: CbtAnalysisStance;
  hypotheses: CbtHypothesis[];
}
export interface CbtAnalysisPreview {
  approach?: CbtApproach;
  id: string;
  model: string;
  manifest: CbtSourceManifest;
}
export interface CbtAnalysisResult extends CbtAnalysisOutput {
  approach?: CbtApproach;
  id: string;
  model: string;
  promptVersion: string;
  schemaVersion: string;
}
export interface CbtAnalysisAcceptance {
  id: string;
  candidate: number;
  target: string;
  date: string;
  exercise: CbtExercise;
  operationId: string;
}
export interface CbtAnalysisStatus {
  approach?: CbtApproach;
  enabled: boolean;
  ready: boolean;
  model: string | null;
  promptVersion: string;
  schemaVersion: string;
}
export interface CbtPracticeApi {
  createCbtPractice(request: {
    operationId: string;
    target: string;
    date: string;
    exercise: CbtExercise;
  }): Promise<CbtPracticeCreated>;
  cbtJournalSources(from: string, to: string): Promise<CbtJournalSource[]>;
  cbtSourceManifest(selections: CbtSourceSelection[]): Promise<CbtSourceManifest>;
  cbtPractices(): Promise<CbtPractice[]>;
  cbtPractice(id: string): Promise<CbtPractice>;
  saveCbtPractice(practice: CbtPractice): Promise<CbtPractice>;
  clearCbtPracticeAnalysis(id: string, revision: number): Promise<CbtPractice>;
  cbtPracticeHistory(id: string): Promise<CbtPractice[]>;
  cbtPracticeAttempts(id: string): Promise<CbtPracticeAttempt[]>;
  createCbtPracticeAttempt(
    id: string,
    revision: number,
    date: string,
    exercise: CbtExercise,
    operationId: string,
  ): Promise<CbtPracticeAttempt>;
  trashCbtPractice(id: string, revision: number): Promise<void>;
  cbtPracticeTrash(): Promise<CbtPracticeTrash[]>;
  restoreCbtPractice(id: string): Promise<CbtPractice>;
  deleteCbtPracticePermanently(id: string): Promise<void>;
  cbtAnalysisStatus(approach?: CbtApproach): Promise<CbtAnalysisStatus>;
  prepareCbtJournalAnalysis(
    model: string,
    selections: CbtSourceSelection[],
    approach?: CbtApproach,
  ): Promise<CbtAnalysisPreview>;
  sendCbtJournalAnalysis(id: string): Promise<CbtAnalysisResult>;
  acceptCbtJournalAnalysis(request: CbtAnalysisAcceptance): Promise<CbtPracticeCreated>;
  cancelCbtJournalAnalysis(): Promise<void>;
}
