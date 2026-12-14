import { scrubTagSources } from "../tags-preview";
import { DEFAULT_PREFERENCES } from "../../domain/preferences";
import { normalizeGuidedSnapshot } from "../guided-preview";
import { MEMORY_STORAGE_KEY } from "../memory-key";
import {
  normalizePracticeSnapshot,
  scrubPracticeSources,
} from "../practice-preview";
import type { CommandError, ErrorCode, Preferences } from "../types";
import type {
  BackupPlan,
  JournalSnapshot,
  Loaded,
  PersistedState,
  StoredEntry,
} from "./context";

export interface MemoryStore {
  load(): Loaded;
  commit(loaded: Loaded): void;
}

export function emptyPlan(): BackupPlan {
  return {
    folderChosen: false,
    lastSuccessDate: null,
    lastSuccessAt: null,
    retentionWarning: false,
    rememberedFingerprint: null,
  };
}

export function initialState(): PersistedState {
  return {
    version: 1,
    journal: { entries: [], preferences: { ...DEFAULT_PREFERENCES } },
    plan: emptyPlan(),
    folder: [],
    setAside: [],
  };
}

/** A Storage held in memory, for tests and browsers that block Web Storage. */
export function createMemoryStorage(): Storage {
  const items = new Map<string, string>();
  return {
    get length() {
      return items.size;
    },
    clear: () => items.clear(),
    getItem: (key) => items.get(key) ?? null,
    key: (index) => Array.from(items.keys())[index] ?? null,
    removeItem: (key) => {
      items.delete(key);
    },
    setItem: (key, value) => {
      items.set(key, String(value));
    },
  };
}

export function defaultStorage(): Storage {
  try {
    return window.localStorage;
  } catch {
    return createMemoryStorage();
  }
}

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isStoredEntry(item: unknown): item is StoredEntry {
  return (
    isRecord(item) &&
    isRecord(item.entry) &&
    (item.trashedAt === null || typeof item.trashedAt === "number")
  );
}

/** Like journal-core, an entry saved before the insights choice existed is included. */
function withEntryDefaults(item: unknown): StoredEntry {
  if (!isStoredEntry(item) || item.entry.includeInInsights !== undefined) {
    return item as StoredEntry;
  }
  return { ...item, entry: { ...item.entry, includeInInsights: true } };
}

export function entriesOf(
  state: PersistedState,
  failure: (code: ErrorCode) => CommandError,
): StoredEntry[] {
  if (!state.journal.entries.every(isStoredEntry)) throw failure("damaged");
  return state.journal.entries;
}

function readJournal(value: unknown): JournalSnapshot | undefined {
  if (
    !isRecord(value) ||
    !Array.isArray(value.entries) ||
    !isRecord(value.preferences)
  ) {
    return undefined;
  }
  const journal: JournalSnapshot = {
    questionAnswers: value.questionAnswers as JournalSnapshot["questionAnswers"],
    questionIds: value.questionIds as JournalSnapshot["questionIds"],
    memoryCards: value.memoryCards as JournalSnapshot["memoryCards"],
    memoryIds: value.memoryIds as JournalSnapshot["memoryIds"],
    entries: value.entries.map(withEntryDefaults),
    preferences: {
      ...DEFAULT_PREFERENCES,
      ...value.preferences,
    } as Preferences,
    weeklyReviews: (value.weeklyReviews ??
      {}) as JournalSnapshot["weeklyReviews"],
    tags: value.tags as JournalSnapshot["tags"],
    goals: value.goals as JournalSnapshot["goals"],
    goalIds: value.goalIds as JournalSnapshot["goalIds"],
    semanticRuns:value.semanticRuns as JournalSnapshot["semanticRuns"],
    semanticIds:value.semanticIds as JournalSnapshot["semanticIds"],
    keywords: value.keywords as JournalSnapshot["keywords"],
    milestones: (value.milestones ?? []) as JournalSnapshot["milestones"],
    cbtSessions: (value.cbtSessions ?? []) as JournalSnapshot["cbtSessions"],
    cbtPlans: (value.cbtPlans ?? []) as JournalSnapshot["cbtPlans"],
    cbtSessionHistory: (value.cbtSessionHistory ??
      {}) as JournalSnapshot["cbtSessionHistory"],
    cbtPlanHistory: (value.cbtPlanHistory ??
      {}) as JournalSnapshot["cbtPlanHistory"],
    cbtPractices: (value.cbtPractices ?? []) as JournalSnapshot["cbtPractices"],
    cbtPracticeHistory: (value.cbtPracticeHistory ??
      {}) as JournalSnapshot["cbtPracticeHistory"],
    cbtPracticeLinks: (value.cbtPracticeLinks ??
      []) as JournalSnapshot["cbtPracticeLinks"],
    cbtPracticeOperations: (value.cbtPracticeOperations ??
      []) as JournalSnapshot["cbtPracticeOperations"],
    cbtPracticeCreationIds:
      value.cbtPracticeCreationIds as JournalSnapshot["cbtPracticeCreationIds"],
    guidedExerciseIds:
      value.guidedExerciseIds as JournalSnapshot["guidedExerciseIds"],
    guidedExercises: (value.guidedExercises ??
      []) as JournalSnapshot["guidedExercises"],
    guidedHistory: (value.guidedHistory ??
      {}) as JournalSnapshot["guidedHistory"],
    guidedActions: (value.guidedActions ??
      []) as JournalSnapshot["guidedActions"],
  };
  normalizeGuidedSnapshot(journal);
  normalizePracticeSnapshot(journal);
  return journal;
}

const PLAN_KEYS = [
  "folderChosen",
  "lastSuccessDate",
  "lastSuccessAt",
  "retentionWarning",
  "rememberedFingerprint",
];

function readPlan(value: unknown): BackupPlan | undefined {
  if (value === undefined) return emptyPlan();
  if (
    !isRecord(value) ||
    Object.keys(value).some((key) => !PLAN_KEYS.includes(key))
  ) {
    return undefined;
  }
  const plan = { ...emptyPlan(), ...value } as Record<string, unknown>;
  const nullable = (field: unknown, type: "string" | "number") =>
    field === null || typeof field === type;
  if (
    typeof plan.folderChosen !== "boolean" ||
    typeof plan.retentionWarning !== "boolean" ||
    !nullable(plan.lastSuccessDate, "string") ||
    !nullable(plan.lastSuccessAt, "number") ||
    !nullable(plan.rememberedFingerprint, "string")
  ) {
    return undefined;
  }
  return plan as unknown as BackupPlan;
}

export function createMemoryStore(
  storage: Storage,
  failure: (code: ErrorCode) => CommandError,
): MemoryStore {
  const load = (): Loaded => {
    let raw: string | null = null;
    try {
      raw = storage.getItem(MEMORY_STORAGE_KEY);
    } catch {
      raw = null;
    }
    if (!raw) {
      return {
        state: initialState(),
        damagedJournal: undefined,
        damagedPlan: undefined,
      };
    }
    let parsed: unknown;
    try {
      parsed = JSON.parse(raw);
    } catch {
      parsed = undefined;
    }
    if (!isRecord(parsed) || parsed.version !== 1) {
      return {
        state: initialState(),
        damagedJournal: raw,
        damagedPlan: raw,
      };
    }
    const fresh = initialState();
    const journal = readJournal(parsed.journal);
    const plan = readPlan(parsed.plan);
    return {
      state: {
        version: 1,
        journal: journal ?? fresh.journal,
        plan: plan ?? fresh.plan,
        folder: Array.isArray(parsed.folder)
          ? (parsed.folder as PersistedState["folder"])
          : [],
        setAside: Array.isArray(parsed.setAside)
          ? (parsed.setAside as PersistedState["setAside"])
          : [],
      },
      damagedJournal: journal ? undefined : parsed.journal,
      damagedPlan: plan ? undefined : parsed.plan,
    };
  };

  const commit = (loaded: Loaded): void => {
    if (loaded.state.journal) {
      scrubTagSources(loaded.state.journal);
      scrubPracticeSources(
        loaded.state.journal,
        new Set(entriesOf(loaded.state, failure).map((row) => row.entry.id)),
      );
    }
    const { state, damagedJournal, damagedPlan } = loaded;
    const stored = {
      ...state,
      journal: damagedJournal === undefined ? state.journal : damagedJournal,
      plan: damagedPlan === undefined ? state.plan : damagedPlan,
    };
    try {
      storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    } catch {
      throw failure("storage");
    }
  };

  return { load, commit };
}
