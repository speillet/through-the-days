import type {
  CommandError,
  Entry,
  ErrorCode,
  ExplorationPort,
} from "@through-the-days/contracts";
import {
  changePreviewTags,
  emptyTagLibrary,
  validateTagSnapshot,
} from "../tags-preview";
import type { Loaded, PersistedState } from "./context";
interface MemoryExplorationContext {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  failure(code: ErrorCode): CommandError;
  activeEntries(state: PersistedState): Entry[];
}

export function createMemoryExplorationAdapter(
  context: MemoryExplorationContext,
): ExplorationPort {
  const { load, commit, requireReady, failure, activeEntries } = context;
  return {
    async getTags() {
      requireReady();
      const journal = load().state.journal;
      const library = journal.tags ?? emptyTagLibrary();
      if (!validateTagSnapshot(journal)) throw failure("damaged");
      return library;
    },
    async changeTags(change, revision) {
      requireReady();
      const loaded = load();
      const library = loaded.state.journal.tags ?? emptyTagLibrary();
      if (!validateTagSnapshot(loaded.state.journal)) throw failure("damaged");
      if (library.revision !== revision || revision === 4_294_967_295)
        throw failure("conflict");
      if (
        (change.action === "assign" || change.action === "createAndAssign") &&
        change.target.kind === "entry" &&
        !activeEntries(loaded.state).some(
          (entry) =>
            change.target.kind === "entry" && entry.id === change.target.id,
        )
      )
        throw failure("notFound");
      try {
        changePreviewTags(library, change);
      } catch (error) {
        throw failure(
          error instanceof Error &&
            (error.message === "notFound" || error.message === "conflict")
            ? error.message
            : "document",
        );
      }
      library.revision += 1;
      loaded.state.journal.tags = library;
      commit(loaded);
      return library;
    },
  };
}
