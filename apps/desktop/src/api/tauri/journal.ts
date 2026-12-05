import type { JournalPort } from "../ports/journal";
import type { Entry, Preferences, TrashItem } from "../types";
import { ENTRY_NOT_SENT, call } from "./shared";

export function createJournalAdapter(): JournalPort {
  return {
    getPreferences: () => call<Preferences>("get_preferences"),
    setPreferences: (preferences) =>
      call<Preferences>("set_preferences", { preferences }),
    entriesOn: (date) => call<Entry[]>("entries_on", { date }),
    listEntries: () => call<Entry[]>("list_entries"),
    saveEntry: (entry) => call<Entry>("save_entry", { entry }, ENTRY_NOT_SENT),
    trashEntry: async (id, revision) => {
      await call<null>("trash_entry", { id, revision });
    },
    listTrash: () => call<TrashItem[]>("list_trash"),
    restoreEntry: (id) => call<Entry>("restore_entry", { id }),
    deleteEntryPermanently: async (id) => {
      await call<null>("delete_entry_permanently", { id });
    },
    purgeExpiredTrash: async () => {
      await call<null>("purge_expired_trash");
    },
  };
}
