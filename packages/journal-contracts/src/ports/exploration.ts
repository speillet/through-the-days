import type { TagChange, TagLibrary } from "../tag-types";
/** Intentional taxonomy and annotations, without journal writes or AI/provider access. */
export interface ExplorationPort {
  getTags(): Promise<TagLibrary>;
  changeTags(change: TagChange, revision: number): Promise<TagLibrary>;
}
