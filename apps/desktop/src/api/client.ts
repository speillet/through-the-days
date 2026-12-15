// React composition for the journal adapters. Contracts/errors stay independent of this module.
import {
  createContext,
  createElement,
  useContext,
  useMemo,
  type ReactNode,
} from "react";
import type { JournalApi } from "./contracts";
import type { MemoryPort, QuestionPort, PatternsPort } from "@through-the-days/contracts";

// Compatibility exports for existing renderer callers. Adapters import the leaf modules directly.
export type {
  ExplorationPort,
  KeywordPort,
  GoalPort,
  AiAssistancePort,
  DesktopLifecyclePort,
  JournalApi,
  JournalPort,
  PreservationPort,
  PracticePort,
  ReadingPort,
} from "./contracts";
import type {
  ExplorationPort,
  KeywordPort,
  GoalPort,
  AiAssistancePort,
  DesktopLifecyclePort,
  JournalPort,
  PreservationPort,
  PracticePort,
  ReadingPort,
} from "./contracts";
export {
  isCommandError,
  toCommandError,
  UNKNOWN_ERROR_MESSAGE,
} from "./errors";

/** True inside the Tauri webview, false in a plain browser or jsdom. */
export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const ApiContext = createContext<JournalApi | null>(null);

export function ApiProvider({
  api,
  children,
}: {
  api: JournalApi;
  children?: ReactNode;
}) {
  const observable = useMemo(() => {
    const semanticMutations = new Set(["saveSemanticTopics", "reviewSemanticMatch", "deleteSemanticRun"]);
    const mutations = new Set([
      "saveEntry",
      "changeTags",
      "saveKeyword",
      "deleteKeyword",
      "approveKeywordTag",
      "trashEntry",
      "restoreEntry",
      "deleteEntryPermanently",
      "restoreBackup",
      "eraseAppData",
      "saveMilestone",
      "deleteMilestone",
      "clearReadingSummaries",
      "saveCbtSession",
      "trashCbtSession",
      "restoreCbtSession",
      "deleteCbtSessionPermanently",
      "saveCbtActionPlan",
      "trashCbtActionPlan",
      "restoreCbtActionPlan",
      "deleteCbtActionPlanPermanently",
      "dismissCbtReviewReminder",
      "saveGuidedExercise",
      "trashGuidedExercise",
      "restoreGuidedExercise",
      "deleteGuidedExercise",
      "createActionFromGuided",
      "saveCbtPractice",
      "clearCbtPracticeAnalysis",
      "createCbtPracticeAttempt",
      "trashCbtPractice",
      "restoreCbtPractice",
      "deleteCbtPracticePermanently",
      "acceptCbtJournalAnalysis",
    ]);
    return new Proxy(api, {
      get(target, property) {
        const original = Reflect.get(target, property);
        if (
          typeof original !== "function" ||
          (!mutations.has(String(property)) &&
            !semanticMutations.has(String(property)) &&
            !["changeGoal", "deleteGoal"].includes(String(property)))
        )
          return original;
        return async (...args: unknown[]) => {
          const result = await original.apply(target, args);
          window.dispatchEvent(
            new Event(
              semanticMutations.has(String(property))
                ? "semantic-topics-changed"
                : ["changeGoal", "deleteGoal"].includes(String(property))
                ? "goals-changed"
                : "journal-changed",
            ),
          );
          return result;
        };
      },
    });
  }, [api]);
  return createElement(ApiContext.Provider, { value: observable }, children);
}

export function useApi(): JournalApi {
  const api = useContext(ApiContext);
  if (!api) throw new Error("useApi must be used inside <ApiProvider>.");
  return api;
}

export function useApiPort<const K extends keyof JournalApi>(
  _: readonly K[],
): Pick<JournalApi, K> {
  return useApi();
}

export function useJournalPort(): JournalPort {
  return useApi();
}

export function useReadingPort(): ReadingPort {
  return useApi();
}
export function useMemoryPort(): MemoryPort {
  return useApi();
}
export function useQuestionPort(): QuestionPort {
  return useApi();
}

export function usePracticePort(): PracticePort {
  return useApi();
}

export function usePreservationPort(): PreservationPort {
  return useApi();
}

export function useAiPort(): AiAssistancePort {
  return useApi();
}

export function useDesktopPort(): DesktopLifecyclePort {
  return useApi();
}

export function useExplorationPort(): ExplorationPort {
  return useApi();
}

export function useKeywordPort(): KeywordPort {
  return useApi();
}

export function useGoalPort(): GoalPort {
  return useApi();
}

export function useSemanticTopicPort(): import("@through-the-days/contracts").SemanticTopicPort {return useApi();}

export function usePatternsPort(): PatternsPort { return useApi(); }
export function useTopicRecallPort(): import("@through-the-days/contracts").TopicRecallPort { return useApi(); }
