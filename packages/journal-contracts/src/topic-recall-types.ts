import type { Slot } from "./types";
import type {
  SemanticMethod,
  SemanticRelation,
  SemanticConfidence,
} from "./semantic-types";
export interface TopicRecallQuery {
  keywordId: string;
  from: string;
  to: string;
  slot: Slot | null;
}
export interface TopicRecallChoice {
  id: string;
  revision: number;
  term: string;
}
export interface TopicRecallSource {
  entryId: string;
  entryRevision: number;
  field: string;
  startOffset: number;
  endOffset: number;
}
export interface TopicRecallAnalysis {
  id: string;
  revision: number;
  createdAt: number;
  method: SemanticMethod;
  relation: SemanticRelation;
  confidence: SemanticConfidence;
  review: "accepted";
}
export interface TopicRecallExcerpt {
  source: TopicRecallSource;
  date: string;
  slot: Slot;
  label: string;
  quote: string;
  analyses: TopicRecallAnalysis[];
}
export interface TopicRecallCoverage {
  calendarDays: number;
  currentAnalyses: number;
  unavailableAnalyses: number;
  selectedFields: number;
  selectedEntries: number;
  selectedDates: number;
  selectedWords: number;
  matchingPassages: number;
  matchingEntries: number;
  matchingDates: number;
}
export interface TopicRecallReport {
  query: TopicRecallQuery;
  topicTerm: string;
  topicRevision: number;
  method: string;
  offsets: string;
  coverage: TopicRecallCoverage;
  excerpts: TopicRecallExcerpt[];
}
/** Local, transient retrieval of previously accepted associations; no provider or write capability. */
export interface TopicRecallPort {
  topicRecallOptions(): Promise<TopicRecallChoice[]>;
  recallTopic(query: TopicRecallQuery): Promise<TopicRecallReport>;
}
