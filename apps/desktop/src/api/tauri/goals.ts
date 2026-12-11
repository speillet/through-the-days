import type { Goal, GoalPort, GoalReport } from "@through-the-days/contracts";
import { call } from "./shared";
export function createGoalAdapter(): GoalPort {
  return {
    getGoals: () => call<Goal[]>("get_goals"),
    changeGoal: (change) => call<Goal>("change_goal", { change }),
    deleteGoal: (id, revision) => call<void>("delete_goal", { id, revision }),
    goalReports: (surface, date) =>
      call<GoalReport[]>("goal_reports", { surface, date: date ?? null }),
  };
}
