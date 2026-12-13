import type { Slot } from "./types";
export interface MemoryQuery {
  text: string;
  from: string;
  to: string;
  slot: Slot | null;
}
export interface MemorySourceRef {
  entryId: string;
  entryRevision: number;
  field: string;
  startOffset: number;
  endOffset: number;
  fingerprint: string;
}
export interface MemoryExcerpt {
  source: MemorySourceRef;
  date: string;
  slot: Slot;
  label: string;
  quote: string;
}
export interface MemoryResult {
  query: MemoryQuery;
  method: string;
  offsets: string;
  coverage: {
    calendarDays: number;
    eligibleEntries: number;
    recordedDates: number;
    matchingFields: number;
  };
  excerpts: MemoryExcerpt[];
}
export interface MemoryCard {
  id: string;
  revision: number;
  createdAt: number;
  title: string;
  hidden: boolean;
  source: MemorySourceRef;
  date: string;
  slot: Slot;
  method: string;
  offsets: string;
}
export interface MemoryCardView {
  card: MemoryCard;
  current: boolean;
  excerpt: MemoryExcerpt | null;
}
export interface MemoryPort {
  lookingBack(query: MemoryQuery): Promise<MemoryResult>;
  pinMemory(
    id: string,
    title: string,
    source: MemorySourceRef,
  ): Promise<MemoryCardView>;
  getMemoryCards(includeHidden: boolean): Promise<MemoryCardView[]>;
  updateMemoryCard(
    id: string,
    revision: number,
    title: string,
    hidden: boolean,
  ): Promise<MemoryCardView>;
  deleteMemoryCard(id: string, revision: number): Promise<void>;
}
