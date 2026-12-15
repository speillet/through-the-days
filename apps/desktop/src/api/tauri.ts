import { createPatternsAdapter } from "./tauri/patterns";
import { createTopicRecallAdapter } from "./tauri/topic-recall";
import {createSemanticTopicAdapter} from "./tauri/semantic";
import { createMemoryCardAdapter } from "./tauri/memories";
import { createQuestionAdapter } from "./tauri/questions";
import { createGoalAdapter } from "./tauri/goals";
import { createKeywordAdapter } from "./tauri/keywords";
// Native implementation of JournalApi. Argument objects use Tauri's camelCase parameters.
import { createExplorationAdapter } from "./tauri/exploration";
import type { JournalApi } from "./contracts";
import { createAiAdapter } from "./tauri/ai";
import { createDesktopAdapter } from "./tauri/desktop";
import { createJournalAdapter } from "./tauri/journal";
import { createPracticeAdapter } from "./tauri/practice";
import { createPreservationAdapter } from "./tauri/preservation";
import { createReadingAdapter } from "./tauri/reading";

export { FLUSH_REQUEST_EVENT } from "./tauri/desktop";
export { ENTRY_NOT_SENT } from "./tauri/shared";

export function createTauriApi(): JournalApi {
  return {
    ...createJournalAdapter(),
    ...createReadingAdapter(),
    ...createExplorationAdapter(),
    ...createKeywordAdapter(),
    ...createSemanticTopicAdapter(),
    ...createMemoryCardAdapter(),
    ...createQuestionAdapter(),
    ...createPatternsAdapter(),
    ...createTopicRecallAdapter(),
    ...createGoalAdapter(),
    ...createPreservationAdapter(),
    ...createPracticeAdapter(),
    ...createAiAdapter(),
    ...createDesktopAdapter(),
  };
}
