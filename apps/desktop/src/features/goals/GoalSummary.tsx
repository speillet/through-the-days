import type { GoalReport, GoalSurface } from "@through-the-days/contracts";
import { GOAL_UNITS, goalHeadline } from "../../domain/goals";
import { Button } from "../../components/Button";
import { useGoals } from "./useGoals";
import { usePreferences } from "../../state/preferences";
import "./goals.css";
export function GoalProgress({ report: r }: { report: GoalReport }) {
  return (
    <div className={`goal-progress goal-progress--${r.colour}`}>
      <strong>{goalHeadline(r)}</strong>
      {r.mode !== "avoid" ? (
        <small>
          {r.windowFrom} – {r.windowTo} · rolling {r.targetDays} local calendar
          days
        </small>
      ) : null}
      <small>
        {r.timeZone}
        {r.mode === "avoid" ? ` · ${GOAL_UNITS[r.unit]}` : ""}
      </small>
      {r.celebrations &&
      r.mode === "avoid" &&
      r.periods.at(-1)?.milestones.length ? (
        <small>
          Milestones reached: {r.periods.at(-1)!.milestones.join(", ")}
        </small>
      ) : null}
    </div>
  );
}
/** Surface permission is applied by the authority before titles or progress arrive here. */
export function GoalSummary({
  surface,
  date,
}: {
  surface: Exclude<GoalSurface, "goals" | "export">;
  date?: string;
}) {
  const { preferences } = usePreferences();
  const { reports, error, reload } = useGoals(surface, date);
  if (preferences.gentle) return null;
  if (error)
    return (
      <div className="goal-summary">
        <small>Goal summary unavailable.</small>{" "}
        <Button size="small" variant="quiet" onClick={() => void reload()}>
          Retry goals
        </Button>
      </div>
    );
  if (!reports.length) return null;
  return (
    <aside className="goal-summary" aria-label="Pinned goals">
      {reports.map((r) => (
        <details key={r.id}>
          <summary>
            <span className={`goal-dot goal-dot--${r.colour}`} />
            {r.title} · {goalHeadline(r)}
          </summary>
          <GoalProgress report={r} />
        </details>
      ))}
    </aside>
  );
}
