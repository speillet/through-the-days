import type { Goal, GoalChange, GoalReport, GoalSurface } from "../goal-types";
/** Goals own self-reported events. Journal, annotation and AI ports cannot mutate them. */
export interface GoalPort {
  getGoals(): Promise<Goal[]>;
  changeGoal(change: GoalChange): Promise<Goal>;
  deleteGoal(id: string, revision: number): Promise<void>;
  goalReports(surface: GoalSurface, date?: string): Promise<GoalReport[]>;
}
