import { canComplete } from "../../domain/entry";
import { isIsoDate } from "../../domain/dates";
import type { JournalPort } from "../ports/journal";
import type {
  CommandError,
  Entry,
  ErrorCode,
  Preferences,
  TrashItem,
} from "../types";
import type { Loaded, PersistedState, StoredEntry } from "./context";
import { MAX_REVISION, TRASH_RETENTION_SECONDS } from "./context";

export interface MemoryJournalContext {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  failure(code: ErrorCode): CommandError;
  normaliseEntry(input: unknown): Entry;
  normalisePreferences(input: unknown): Preferences;
  validateEntry(entry: Entry): void;
  copy<T>(value: T): T;
  entriesOf(state: PersistedState): StoredEntry[];
  findActive(state: PersistedState, id: string): StoredEntry | undefined;
  findTrashed(state: PersistedState, id: string): StoredEntry | undefined;
  slotTaken(state: PersistedState, entry: Entry, exceptId?: string): boolean;
  activeEntries(state: PersistedState): Entry[];
  purgeExpired(state: PersistedState): boolean;
}

function sortBySlot(a: StoredEntry, b: StoredEntry): number {
  return a.entry.slot === b.entry.slot
    ? 0
    : a.entry.slot === "morning"
      ? -1
      : 1;
}

export function createMemoryJournalAdapter(
  context: MemoryJournalContext,
): JournalPort {
  const {
    load,
    commit,
    requireReady,
    nowUnix,
    failure,
    normaliseEntry,
    validateEntry,
    copy,
    entriesOf,
    findActive,
    findTrashed,
    slotTaken,
    activeEntries,
    purgeExpired,
  } = context;

  return {
    async getPreferences() {
      requireReady();
      return copy(load().state.journal.preferences);
    },

    async setPreferences(input) {
      requireReady();
      const preferences = context.normalisePreferences(input);
      const loaded = load();
      loaded.state.journal.preferences = preferences;
      commit(loaded);
      return copy(preferences);
    },

    async entriesOn(date) {
      requireReady();
      if (!isIsoDate(date)) throw failure("date");
      return entriesOf(load().state)
        .filter((item) => item.trashedAt === null && item.entry.date === date)
        .sort(sortBySlot)
        .map((item) => copy(item.entry));
    },

    async listEntries() {
      return activeEntries(load().state).map(copy);
    },

    async saveEntry(input) {
      requireReady();
      const entry = normaliseEntry(input);
      validateEntry(entry);
      const loaded = load();
      const { state } = loaded;
      const existing = entriesOf(state).find(
        (item) => item.entry.id === entry.id,
      );
      if (existing && existing.trashedAt !== null) throw failure("notFound");
      if ((existing?.entry.revision ?? 0) !== entry.revision)
        throw failure("conflict");
      let complete = entry.complete;
      if (complete && !canComplete(entry)) {
        if (existing?.entry.complete) complete = false;
        else throw failure("completion");
      }
      if (slotTaken(state, entry, entry.id)) throw failure("occupied");
      if (entry.revision >= MAX_REVISION) throw failure("conflict");
      const saved: Entry = { ...entry, complete, revision: entry.revision + 1 };
      if (existing) existing.entry = saved;
      else state.journal.entries.push({ entry: saved, trashedAt: null });
      commit(loaded);
      return copy(saved);
    },

    async trashEntry(id, revision) {
      requireReady();
      const loaded = load();
      const found = findActive(loaded.state, id);
      if (!found) throw failure("notFound");
      if (found.entry.revision !== revision) throw failure("conflict");
      found.trashedAt = nowUnix();
      commit(loaded);
    },

    async listTrash() {
      requireReady();
      return entriesOf(load().state)
        .filter(
          (item): item is StoredEntry & { trashedAt: number } =>
            item.trashedAt !== null,
        )
        .sort((a, b) => b.trashedAt - a.trashedAt)
        .map((item): TrashItem => ({
          entry: copy(item.entry),
          deletedAt: item.trashedAt,
          expiresAt: item.trashedAt + TRASH_RETENTION_SECONDS,
        }));
    },

    async restoreEntry(id) {
      requireReady();
      const loaded = load();
      const found = findTrashed(loaded.state, id);
      if (
        !found ||
        (found.trashedAt ?? 0) <= nowUnix() - TRASH_RETENTION_SECONDS
      ) {
        throw failure("notFound");
      }
      if (slotTaken(loaded.state, found.entry)) throw failure("occupied");
      if (found.entry.revision >= MAX_REVISION) throw failure("conflict");
      found.entry = { ...found.entry, revision: found.entry.revision + 1 };
      found.trashedAt = null;
      commit(loaded);
      return copy(found.entry);
    },

    async deleteEntryPermanently(id) {
      requireReady();
      const loaded = load();
      const found = findTrashed(loaded.state, id);
      if (!found) throw failure("notFound");
      loaded.state.journal.entries = entriesOf(loaded.state).filter(
        (item) => item !== found,
      );
      commit(loaded);
    },

    async purgeExpiredTrash() {
      requireReady();
      const loaded = load();
      if (purgeExpired(loaded.state)) commit(loaded);
    },
  };
}
