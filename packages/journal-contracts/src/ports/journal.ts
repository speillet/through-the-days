import type { Entry, Preferences, TrashItem } from "../types";

/** Authority for journal entries and their independently persisted preferences. */
export interface JournalPort {
  getPreferences(): Promise<Preferences>;
  setPreferences(preferences: Preferences): Promise<Preferences>;
  entriesOn(date: string): Promise<Entry[]>;
  listEntries(): Promise<Entry[]>;
  saveEntry(entry: Entry): Promise<Entry>;
  trashEntry(id: string, revision: number): Promise<void>;
  listTrash(): Promise<TrashItem[]>;
  restoreEntry(id: string): Promise<Entry>;
  deleteEntryPermanently(id: string): Promise<void>;
  purgeExpiredTrash(): Promise<void>;
}
