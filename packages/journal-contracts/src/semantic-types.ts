import type { Slot } from "./types";
export interface SemanticFieldSelection {
  entryId: string;
  revision: number;
  field: string;
}
export interface SemanticSelection {
  keywordId: string;
  keywordRevision: number;
  from: string;
  to: string;
  fields: SemanticFieldSelection[];
}
export interface SemanticSourceChoice {
  selection: SemanticFieldSelection;
  date: string;
  slot: Slot;
  label: string;
  bytes: number;
  words: number;
  preview: string;
}
export interface SemanticSource {
  id: string;
  choice: SemanticSourceChoice;
  text: string;
}
export interface SemanticPassage {
  id: string;
  sourceId: string;
  startOffset: number;
  endOffset: number;
  quote: string;
}
export interface SemanticManifest {
  selection: SemanticSelection;
  topicTerm: string;
  catalogueVersion: string;
  tokenization: string;
  offsets: string;
  sources: SemanticSource[];
  passages: SemanticPassage[];
  words: number;
  recordedDates: number;
  calendarDays: number;
  fingerprint: string;
}
export type SemanticRelation =
  "mention" | "qualified" | "deniedOrHypothetical" | "uncertain";
export type SemanticConfidence = "supported" | "tentative";
export type SemanticMode =
  "topics" | "insufficientEvidence" | "urgentHumanSupport" | "pause";
export type SemanticReview = "unreviewed" | "accepted" | "rejected";
export interface SemanticModelMatch {
  passageId: string;
  relation: SemanticRelation;
  confidence: SemanticConfidence;
}
export interface SemanticModelReply {
  mode: SemanticMode;
  matches: SemanticModelMatch[];
}
export interface SemanticMethod {
  model: string;
  promptVersion: string;
  schemaVersion: string;
}
export interface SemanticRun {
  id: string;
  revision: number;
  createdAt: number;
  method: SemanticMethod;
  selection: SemanticSelection;
  fingerprint: string;
  catalogueVersion: string;
  tokenization: string;
  offsets: string;
  mode: SemanticMode;
  matches: { interpretation: SemanticModelMatch; review: SemanticReview }[];
}
export interface SemanticCounts {
  proposedPassages: number;
  acceptedAssociations: number;
  rejectedAssociations: number;
  matchingEntries: number;
  matchingDates: number;
  selectedWords: number;
  recordedDates: number;
  calendarDays: number;
  proposedPerThousandWords: number | null;
}
export interface SemanticRunView {
  run: SemanticRun;
  current: boolean;
  counts: SemanticCounts | null;
  sources: SemanticSourceChoice[];
  passages: SemanticPassage[];
}
export interface TopicStatus {
  enabled: boolean;
  ready: boolean;
  model: string | null;
  promptVersion: string;
  schemaVersion: string;
}
export interface TopicPreview {
  id: string;
  model: string;
  manifest: SemanticManifest;
}
export interface TopicResult extends SemanticMethod {
  id: string;
  output: SemanticModelReply;
}
export interface SemanticTopicPort {
  semanticTopicStatus(): Promise<TopicStatus>;
  semanticTopicSources(
    from: string,
    to: string,
  ): Promise<SemanticSourceChoice[]>;
  prepareSemanticTopics(
    model: string,
    selection: SemanticSelection,
  ): Promise<TopicPreview>;
  sendSemanticTopics(id: string): Promise<TopicResult>;
  saveSemanticTopics(id: string, operationId: string): Promise<SemanticRunView>;
  getSemanticRuns(keywordId: string): Promise<SemanticRunView[]>;
  reviewSemanticMatch(
    id: string,
    revision: number,
    passageId: string,
    review: SemanticReview,
  ): Promise<SemanticRunView>;
  deleteSemanticRun(id: string, revision: number): Promise<void>;
}
