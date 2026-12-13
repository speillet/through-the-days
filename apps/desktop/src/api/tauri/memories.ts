import type { MemoryPort, MemoryResult, MemoryCardView } from "@through-the-days/contracts";
import { call } from "./shared";
export function createMemoryCardAdapter(): MemoryPort {
  return {
    lookingBack: (query) => call<MemoryResult>("looking_back", { query }),
    pinMemory: (id, title, source) => call<MemoryCardView>("pin_memory", { id, title, source }),
    getMemoryCards: (includeHidden) => call<MemoryCardView[]>("get_memory_cards", { includeHidden }),
    updateMemoryCard: (id, revision, title, hidden) => call<MemoryCardView>("update_memory_card", { id, revision, title, hidden }),
    deleteMemoryCard: (id, revision) => call<void>("delete_memory_card", { id, revision }),
  };
}
