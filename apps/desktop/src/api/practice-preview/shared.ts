import type { CbtSnapshot } from "../cbt-preview";
import type { CbtActionPlan, CbtSession } from "../cbt-types";
import type { GuidedExercise } from "../guided-types";
import type {
  CbtAnalysisOutput,
  CbtApproach,
  CbtExercise,
  CbtPractice,
  CbtSourceManifest,
} from "../practice-types";

export interface JournalAnalysisFixture {
  model: string;
  respond(
    manifest: CbtSourceManifest,
    approach?: CbtApproach,
  ): Promise<CbtAnalysisOutput>;
}

export interface PracticeSnapshot {
  cbtPractices?: {
    record: CbtPractice;
    trashedAt: number | null;
    operationId: string;
  }[];
  cbtPracticeHistory?: Record<string, CbtPractice[]>;
  cbtPracticeLinks?: {
    operationId: string;
    practiceId: string;
    sessionId: string | null;
    planId: string | null;
    guidedId?: string | null;
  }[];
  cbtPracticeOperations?: {
    operationId: string;
    practiceId: string;
    date: string;
    exercise: CbtExercise;
  }[];
  cbtPracticeCreationIds?: string[];
}

export type Access = <T>(work: (data: CbtSnapshot) => T, write?: boolean) => T;

export interface Writers {
  session(data: CbtSnapshot, input: CbtSession): CbtSession;
  plan(data: CbtSnapshot, input: CbtActionPlan): CbtActionPlan;
  guided(data: CbtSnapshot, input: GuidedExercise): GuidedExercise;
  instant(local: string, zone: string): number | null;
}

export const UUID =
  /^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i;

export const clone = <T>(value: T): T => structuredClone(value);

export function fail(
  code:
    | "cbt"
    | "date"
    | "conflict"
    | "notFound"
    | "aiNotReady"
    | "aiInvalidOutput"
    | "aiCancelled"
    | "aiRepeated",
): never {
  throw {
    code,
    message:
      code === "conflict"
        ? "This record changed. Reopen it before saving."
        : code === "notFound"
          ? "This record is no longer available."
          : code === "aiNotReady"
            ? "Journal analysis requires a connected, separately evaluated model in the native app."
            : code === "aiRepeated"
              ? "These selected inputs and this approach have already been explored. Choose a manual exercise, add new information or pause."
              : "Check your selection, dates and saved inputs, then try again.",
  };
}
