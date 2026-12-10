import type { ExplorationPort, TagLibrary } from "@through-the-days/contracts";
import { call } from "./shared";
export function createExplorationAdapter(): ExplorationPort {
  return {
    getTags: () => call<TagLibrary>("get_tags"),
    changeTags: (change, revision) =>
      call<TagLibrary>("change_tags", { change, revision }),
  };
}
