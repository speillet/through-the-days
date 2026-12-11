import { useCallback, useEffect, useRef, useState } from "react";
import type {
  Goal,
  GoalReport,
  GoalSurface,
} from "@through-the-days/contracts";
import { toCommandError, useGoalPort } from "../../api/client";
export function useGoals(
  surface: GoalSurface,
  date?: string,
  includeDefinitions = false,
) {
  const api = useGoalPort();
  const [goals, setGoals] = useState<Goal[]>([]),
    [reports, setReports] = useState<GoalReport[]>([]),
    [error, setError] = useState<string | null>(null),
    [ready, setReady] = useState(false);
  const generation = useRef(0);
  const reload = useCallback(async () => {
    const version = ++generation.current;
    try {
      const [g, r] = await Promise.all([
        includeDefinitions ? api.getGoals() : Promise.resolve([]),
        api.goalReports(surface, date),
      ]);
      if (version === generation.current) {
        setGoals(g);
        setReports(r);
        setError(null);
        setReady(true);
      }
    } catch (reason) {
      if (version === generation.current) {
        setGoals([]);
        setReports([]);
        setError(toCommandError(reason).message);
        setReady(true);
      }
    }
  }, [api, surface, date, includeDefinitions]);
  useEffect(() => {
    const change = () => {
      generation.current++;
      setReports([]);
      setGoals([]);
      void reload();
    };
    void reload();
    const timer = window.setInterval(() => void reload(), 60000);
    window.addEventListener("goals-changed", change);
    window.addEventListener("journal-changed", change);
    window.addEventListener("focus", change);
    return () => {
      generation.current++;
      window.clearInterval(timer);
      window.removeEventListener("goals-changed", change);
      window.removeEventListener("journal-changed", change);
      window.removeEventListener("focus", change);
    };
  }, [reload]);
  return { goals, reports, error, ready, reload };
}
