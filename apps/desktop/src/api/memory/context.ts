import type { CbtSnapshot } from "../cbt-preview";
import type { Milestone, Preferences } from "../types";
import type { PreviewReview } from "../reading-preview";

export const TRASH_RETENTION_SECONDS = 30 * 86_400;
export const MAX_REVISION = 4_294_967_295;

export interface StoredEntry {
  entry: import("../types").Entry;
  trashedAt: number | null;
}

export interface JournalSnapshot extends CbtSnapshot {
  questionAnswers?: import("@through-the-days/contracts").QuestionAnswer[];
  questionIds?: Record<string, string>;
  memoryCards?: import("@through-the-days/contracts").MemoryCard[];
  memoryIds?: Record<string, string>;
  semanticRuns?: import("@through-the-days/contracts").SemanticRun[];
  semanticIds?: string[];
  goals?: import("@through-the-days/contracts").Goal[];
  goalIds?: string[];
  keywords?: import("@through-the-days/contracts").KeywordLibrary;
  tags?: import("@through-the-days/contracts").TagLibrary;
  entries: StoredEntry[];
  preferences: Preferences;
  weeklyReviews?: Record<string, PreviewReview>;
  milestones?: Milestone[];
}

export interface SimulatedBackup {
  name: string;
  createdAt: number;
  sizeBytes: number;
  fingerprint: string;
  snapshot: JournalSnapshot;
}

export interface BackupPlan {
  folderChosen: boolean;
  lastSuccessDate: string | null;
  lastSuccessAt: number | null;
  retentionWarning: boolean;
  rememberedFingerprint: string | null;
}

export interface SetAsideJournal {
  name: string;
  journal: unknown;
}

export interface PersistedState {
  version: 1;
  journal: JournalSnapshot;
  plan: BackupPlan;
  folder: SimulatedBackup[];
  setAside: SetAsideJournal[];
}

export interface Loaded {
  state: PersistedState;
  damagedJournal: unknown;
  damagedPlan: unknown;
}
