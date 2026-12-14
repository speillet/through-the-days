import type { Measure, ScoreMetric, Slot } from "./types";
import type { GoalReport } from "./goal-types";
import type { KeywordCounts, KeywordMethod } from "./keyword-types";

export interface PatternRange {
  from: string;
  to: string;
}
export type PatternGrouping =
  | { kind: "periods"; first: PatternRange; second: PatternRange }
  | { kind: "activity"; range: PatternRange; category: string };
export interface PatternSelection {
  id: string;
  revision: number;
}
export interface PatternKeywordSelection extends PatternSelection {
  method: KeywordMethod;
}
export interface PatternRequest {
  grouping: PatternGrouping;
  keyword: PatternKeywordSelection | null;
  goal: PatternSelection | null;
}
export interface PatternSource {
  id: string;
  date: string;
  slot: Slot;
}
export interface PatternKeywordCounts {
  counts: KeywordCounts;
  wordDates: number;
  algorithm: string;
  tokenization: string;
  normalization: string;
  offsets: string;
}
export interface PatternSlot {
  slot: Slot;
  entries: number;
  recordedDates: number;
  calendarDays: number;
  actions: number;
  wins: number;
  mood: Measure;
  energy: Measure;
  pride: Measure;
  progress: Measure;
  firstSource: PatternSource | null;
  keyword: PatternKeywordCounts | null;
}
export interface PatternOutcomes {
  plans: number;
  recordedDates: number;
  done: number;
  partly: number;
  notYet: number;
  noLongerRelevant: number;
  unknown: number;
}
export interface PatternGroup {
  range: PatternRange;
  slots: [PatternSlot, PatternSlot];
  goal: GoalReport | null;
  outcomes: PatternOutcomes | null;
}
export type PatternMetric = ScoreMetric | "keywordRate";
export interface PatternDifference {
  slot: Slot;
  metric: PatternMetric;
  firstDates: number;
  secondDates: number;
  difference: number | null;
}
export interface PatternKeywordMeta extends PatternKeywordSelection {
  term: string;
  terms: string[];
}
export interface PatternReport {
  method: string;
  minimumRecordedDays: number;
  sourceFingerprint: string;
  groups: [PatternGroup, PatternGroup];
  differences: PatternDifference[];
  keyword: PatternKeywordMeta | null;
  generatedAt: number;
}
export interface PatternOptions {
  keywords: {
    id: string;
    revision: number;
    term: string;
    hasFamily: boolean;
  }[];
  goals: { id: string; revision: number; title: string }[];
}
/** Local read-only comparison. This port cannot write records or contact a provider. */
export interface PatternsPort {
  patternOptions(): Promise<PatternOptions>;
  personalPatterns(request: PatternRequest): Promise<PatternReport>;
}
