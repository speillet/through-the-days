import type { CbtApi } from "../cbt-types";
import type {
  CbtActionPlan,
  CbtPlanTrashItem,
  CbtSession,
  CbtTrashItem,
} from "../cbt-types";
import type { CbtEvidence } from "../cbt-types";
import type { GuidedApi, GuidedExercise, GuidedTrash } from "../guided-types";
import type { CbtPracticeApi } from "../practice-types";
import type {
  CbtAnalysisPreview,
  CbtAnalysisResult,
  CbtAnalysisStatus,
  CbtJournalSource,
  CbtPractice,
  CbtPracticeAttempt,
  CbtPracticeCreated,
  CbtPracticeTrash,
  CbtSourceManifest,
} from "../practice-types";
import { call } from "./shared";

export function createPracticeAdapter(): CbtApi & CbtPracticeApi & GuidedApi {
  return {
    guidedExercises: () => call<GuidedExercise[]>("guided_exercises"),
    guidedExercise: (id) => call<GuidedExercise>("guided_exercise", { id }),
    saveGuidedExercise: (exercise) =>
      call<GuidedExercise>("save_guided_exercise", { exercise }),
    guidedExerciseHistory: (id) =>
      call<GuidedExercise[]>("guided_exercise_history", { id }),
    trashGuidedExercise: async (id, revision) => {
      await call<null>("trash_guided_exercise", { id, revision });
    },
    guidedTrash: () => call<GuidedTrash[]>("guided_trash"),
    restoreGuidedExercise: (id) =>
      call<GuidedExercise>("restore_guided_exercise", { id }),
    deleteGuidedExercise: async (id) => {
      await call<null>("delete_guided_exercise", { id });
    },
    createActionFromGuided: (request) =>
      call<CbtActionPlan>("create_action_from_guided", { request }),
    createCbtPractice: (request) =>
      call<CbtPracticeCreated>("create_cbt_practice", { request }),
    cbtJournalSources: (from, to) =>
      call<CbtJournalSource[]>("cbt_journal_sources", { from, to }),
    cbtSourceManifest: (selections) =>
      call<CbtSourceManifest>("cbt_source_manifest", { selections }),
    cbtPractices: () => call<CbtPractice[]>("cbt_practices"),
    cbtPractice: (id) => call<CbtPractice>("cbt_practice", { id }),
    saveCbtPractice: (practice) =>
      call<CbtPractice>("save_cbt_practice", { practice }),
    clearCbtPracticeAnalysis: (id, revision) =>
      call<CbtPractice>("clear_cbt_practice_analysis", { id, revision }),
    cbtPracticeHistory: (id) =>
      call<CbtPractice[]>("cbt_practice_history", { id }),
    cbtPracticeAttempts: (id) =>
      call<CbtPracticeAttempt[]>("cbt_practice_attempts", { id }),
    createCbtPracticeAttempt: (id, revision, date, exercise, operationId) =>
      call<CbtPracticeAttempt>("create_cbt_practice_attempt", {
        id,
        revision,
        date,
        exercise,
        operationId,
      }),
    trashCbtPractice: async (id, revision) => {
      await call<null>("trash_cbt_practice", { id, revision });
    },
    cbtPracticeTrash: () => call<CbtPracticeTrash[]>("cbt_practice_trash"),
    restoreCbtPractice: (id) =>
      call<CbtPractice>("restore_cbt_practice", { id }),
    deleteCbtPracticePermanently: async (id) => {
      await call<null>("delete_cbt_practice_permanently", { id });
    },
    cbtAnalysisStatus: (approach = "cbt") =>
      call<CbtAnalysisStatus>("cbt_analysis_status", { approach }),
    prepareCbtJournalAnalysis: (model, selections, approach = "cbt") =>
      call<CbtAnalysisPreview>("prepare_cbt_journal_analysis", {
        model,
        selections,
        approach,
      }),
    sendCbtJournalAnalysis: (id) =>
      call<CbtAnalysisResult>("send_cbt_journal_analysis", { id }),
    acceptCbtJournalAnalysis: (request) =>
      call<CbtPracticeCreated>("accept_cbt_journal_analysis", { request }),
    cancelCbtJournalAnalysis: async () => {
      await call<null>("cancel_cbt_journal_analysis");
    },
    cbtEvidence: (from, to) => call<CbtEvidence>("cbt_evidence", { from, to }),
    cbtSessions: () => call<CbtSession[]>("cbt_sessions"),
    cbtSession: (id) => call<CbtSession>("cbt_session", { id }),
    saveCbtSession: (session) =>
      call<CbtSession>("save_cbt_session", { session }),
    cbtSessionHistory: (id) =>
      call<CbtSession[]>("cbt_session_history", { id }),
    trashCbtSession: async (id, revision) => {
      await call<null>("trash_cbt_session", { id, revision });
    },
    cbtTrash: () => call<CbtTrashItem[]>("cbt_trash"),
    restoreCbtSession: (id) => call<CbtSession>("restore_cbt_session", { id }),
    deleteCbtSessionPermanently: async (id) => {
      await call<null>("delete_cbt_session_permanently", { id });
    },
    cbtActionPlans: () => call<CbtActionPlan[]>("cbt_action_plans"),
    cbtActionPlan: (id) => call<CbtActionPlan>("cbt_action_plan", { id }),
    saveCbtActionPlan: (plan) =>
      call<CbtActionPlan>("save_cbt_action_plan", { plan }),
    cbtActionPlanHistory: (id) =>
      call<CbtActionPlan[]>("cbt_action_plan_history", { id }),
    trashCbtActionPlan: async (id, revision) => {
      await call<null>("trash_cbt_action_plan", { id, revision });
    },
    cbtPlanTrash: () => call<CbtPlanTrashItem[]>("cbt_plan_trash"),
    restoreCbtActionPlan: (id) =>
      call<CbtActionPlan>("restore_cbt_action_plan", { id }),
    deleteCbtActionPlanPermanently: async (id) => {
      await call<null>("delete_cbt_action_plan_permanently", { id });
    },
    cbtReviewReminders: () => call<CbtActionPlan[]>("cbt_review_reminders"),
    dismissCbtReviewReminder: (id, revision) =>
      call<CbtActionPlan>("dismiss_cbt_review_reminder", { id, revision }),
  };
}
