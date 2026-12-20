import { pluralise } from "./copy";
import type {
  GoalDefinition,
  GoalEventInput,
  GoalEventKind,
  GoalReport,
} from "@through-the-days/contracts";
export const GOAL_UNITS = {
  completed24Hours: "completed 24-hour intervals",
  localCalendarDays: "local calendar days",
} as const;
export function newGoal(local: string, zone: string): GoalDefinition {
  return {
    id: crypto.randomUUID(),
    title: "",
    mode: "avoid",
    startedLocalTime: local,
    timeZone: zone,
    unit: "completed24Hours",
    targetAmount: 3,
    targetDays: 7,
    reason: "",
    colour: "iris",
    visibility: {
      goals: true,
      today: false,
      calendar: false,
      book: false,
      exports: false,
    },
    milestones: [1, 3, 7, 14, 30, 60, 90],
    celebrations: true,
    reminderLocalTime: "",
  };
}
export function newGoalEvent(
  kind: GoalEventKind,
  local: string,
): GoalEventInput {
  return {
    id: crypto.randomUUID(),
    kind,
    localTime: local,
    amount: 1,
    notes: "",
  };
}
export function goalHeadline(r: GoalReport): string {
  if (!r.started) return "Not started yet";
  if (r.mode === "avoid")
    return pluralise(
      r.currentDays,
      GOAL_UNITS[r.unit].slice(0, -1),
      GOAL_UNITS[r.unit],
    );
  return r.mode === "reduce"
    ? `${pluralise(r.reported, "reported occurrence")} · target at most ${r.targetAmount}`
    : `${pluralise(r.reported, "activity day")} · target at least ${r.targetAmount}`;
}
export function goalLocalNow(zone: string): string {
  const f = Object.fromEntries(
    new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
    })
      .formatToParts(new Date())
      .map((p) => [p.type, p.value]),
  );
  return `${f.year}-${f.month}-${f.day}T${f.hour}:${f.minute}`;
}
