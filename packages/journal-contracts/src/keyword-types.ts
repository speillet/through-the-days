import type { Slot } from "./types";
export type KeywordMethod = "exact" | "lexicalFamily";
export interface Keyword {
  id: string;
  revision: number;
  term: string;
  forms: string[];
  caseSensitive: boolean;
  hidden: boolean;
  tagId: string | null;
}
export type KeywordSelection =
  | { kind: "text"; term: string; caseSensitive: boolean }
  | { kind: "saved"; id: string; method: KeywordMethod };
export interface KeywordRequest {
  from: string;
  to: string;
  selection: KeywordSelection;
}
export interface KeywordCounts {
  occurrences: number;
  matchingEntries: number;
  matchingDays: number;
  words: number;
  entries: number;
  recordedDays: number;
  calendarDays: number;
  perThousand: number | null;
}
export interface KeywordDay {
  date: string;
  occurrences: number;
  words: number;
  entries: number;
}
export interface KeywordMatch {
  entryId: string;
  entryRevision: number;
  date: string;
  slot: Slot;
  field: string;
  label: string;
  startOffset: number;
  endOffset: number;
  quote: string;
  excerpt: string;
  excerptStartOffset: number;
  term: string;
}
export interface KeywordSourceRevision {
  entryId: string;
  revision: number;
}
export interface KeywordRun {
  id: string;
  keywordId: string;
  keywordRevision: number;
  method: KeywordMethod;
  from: string;
  to: string;
  createdAt: number;
  algorithm: string;
  tokenization: string;
  normalization: string;
  offsets: string;
  terms: string[];
  sourceFingerprint: string;
  sourceRevisions: KeywordSourceRevision[];
  counts: KeywordCounts | null;
}
export interface KeywordLibrary {
  revision: number;
  keywords: Keyword[];
  runs: KeywordRun[];
}
export interface KeywordTagSuggestion {
  keywordId: string;
  keywordRevision: number;
  method: KeywordMethod;
  tagId: string;
  passage: KeywordMatch;
}
export interface KeywordReport {
  from: string;
  to: string;
  method: KeywordMethod;
  algorithm: string;
  tokenization: string;
  normalization: string;
  offsets: string;
  source: "journal";
  sourceFingerprint: string;
  sourceRevisions: KeywordSourceRevision[];
  counts: KeywordCounts;
  days: KeywordDay[];
  matches: KeywordMatch[];
  suggestions: KeywordTagSuggestion[];
  run: KeywordRun | null;
}
export interface KeywordTagProvenance {
  keywordId: string;
  keywordRevision: number;
  entryRevision: number;
  method: KeywordMethod;
  field: string;
  startOffset: number;
  endOffset: number;
  explanation: string;
}
