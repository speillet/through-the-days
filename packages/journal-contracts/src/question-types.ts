import type { Slot } from "./types";
import type {
  MemoryExcerpt,
  MemoryQuery,
  MemoryResult,
  MemorySourceRef,
} from "./memory-types";
export type QuestionKind =
  | "recollection"
  | "qualifyClaim"
  | "uncertainConclusion"
  | "supportedView"
  | "respectPreference"
  | "correctEarlierView";
export type QuestionMode =
  "answer" | "insufficientEvidence" | "urgentHumanSupport" | "pause";
export type QuestionReview = "unreviewed" | "rejected" | "hidden";
export interface QuestionInterpretation {
  kind: QuestionKind;
  passageIds: string[];
}
export interface QuestionModelReply {
  mode: QuestionMode;
  interpretations: QuestionInterpretation[];
}
export interface QuestionPassage {
  id: string;
  excerpt: MemoryExcerpt;
}
export interface QuestionManifest {
  question: string;
  query: MemoryQuery;
  retrievalMethod: string;
  offsets: string;
  contextVersion: string;
  scopeFingerprint: string;
  coverage: MemoryResult["coverage"];
  passages: QuestionPassage[];
  fingerprint: string;
}
export interface QuestionMethod {
  model: string;
  promptVersion: string;
  schemaVersion: string;
}
export interface QuestionStatus {
  enabled: boolean;
  ready: boolean;
  model: string | null;
  promptVersion: string;
  schemaVersion: string;
}
export interface QuestionPreview {
  id: string;
  model: string;
  manifest: QuestionManifest;
  input: {
    question: string;
    scope: { from: string; to: string; slot: Slot | null };
    passages: {
      id: string;
      date: string;
      slot: Slot;
      field: string;
      quote: string;
    }[];
  };
}
export interface QuestionResult extends QuestionMethod {
  id: string;
  output: QuestionModelReply;
}
export interface QuestionSourcePointer {
  id: string;
  source: MemorySourceRef;
  date: string;
  slot: Slot;
}
export interface QuestionAnswer {
  id: string;
  revision: number;
  createdAt: number;
  title: string;
  from: string;
  to: string;
  slot: Slot | null;
  method: QuestionMethod;
  contextVersion: string;
  offsets: string;
  scopeFingerprint: string;
  fingerprint: string;
  coverage: MemoryResult["coverage"];
  sources: QuestionSourcePointer[];
  interpretations: {
    interpretation: QuestionInterpretation;
    review: QuestionReview;
  }[];
}
export interface QuestionAnswerView {
  answer: QuestionAnswer;
  current: boolean;
  passages: QuestionPassage[];
}
export interface QuestionKeep {
  index: number;
  review: QuestionReview;
}
export interface QuestionPort {
  journalQuestionStatus(): Promise<QuestionStatus>;
  prepareJournalQuestion(
    model: string,
    question: string,
    query: MemoryQuery,
    chosen: MemorySourceRef[],
  ): Promise<QuestionPreview>;
  sendJournalQuestion(id: string): Promise<QuestionResult>;
  saveQuestionAnswer(
    id: string,
    operationId: string,
    title: string,
    keep: QuestionKeep[],
  ): Promise<QuestionAnswerView>;
  getQuestionAnswers(): Promise<QuestionAnswerView[]>;
  reviewQuestionInterpretation(
    id: string,
    revision: number,
    index: number,
    review: QuestionReview,
  ): Promise<QuestionAnswerView>;
  deleteQuestionAnswer(id: string, revision: number): Promise<void>;
  cancelJournalQuestion(): Promise<void>;
}
