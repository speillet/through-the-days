import type { Goal, GoalPeriod, GoalReport } from "@through-the-days/contracts";
import { isIsoDate, stepDays } from "../../domain/dates";
import { localDate, localInstant } from "./time";
export function calculateGoal(
  g: Goal,
  now: number,
  date?: string,
): GoalReport | null {
  const d = g.definition;
  const today = localDate(now, d.timeZone);
  if (date && !isIsoDate(date)) throw new Error("Invalid goal date");
  if (date && date > today) return null;
  const at =
    date && date < today
      ? localInstant(`${date}T23:59`, d.timeZone, true) + 59
      : now;
  const end = localDate(at, d.timeZone);
  const from = stepDays(end, 1 - d.targetDays) ?? "0001-01-01";
  const start = localInstant(d.startedLocalTime, d.timeZone);
  const active = g.events
    .filter((e) => e.voidedAt === null && e.occurredAt <= at)
    .sort(
      (a, b) =>
        a.occurredAt - b.occurredAt || a.input.id.localeCompare(b.input.id),
    );
  const periods: GoalPeriod[] = [];
  const add = (a: number, b: number, closed: boolean) => {
    const days = Math.max(
      0,
      d.unit === "completed24Hours"
        ? Math.floor((b - a) / 86400)
        : Math.round(
            (Date.parse(localDate(b, d.timeZone)) -
              Date.parse(localDate(a, d.timeZone))) /
              86400000,
          ),
    );
    periods.push({
      startedAt: a,
      endedAt: closed ? b : null,
      days,
      milestones: d.milestones.filter((m) => m <= days),
    });
  };
  if (d.mode === "avoid" && start <= at) {
    let previous = start;
    for (const e of active.filter((e) => e.input.kind === "lapse")) {
      add(previous, e.occurredAt, true);
      previous = e.occurredAt;
    }
    add(previous, at, false);
  }
  const window = active.filter((e) => {
    const day = localDate(e.occurredAt, d.timeZone);
    return day >= from && day <= end;
  });
  const reported =
    d.mode === "reduce"
      ? window
          .filter((e) => e.input.kind === "occurrence")
          .reduce((n, e) => n + e.input.amount, 0)
      : d.mode === "build"
        ? new Set(
            window
              .filter((e) => e.input.kind === "activity")
              .map((e) => e.input.localTime.slice(0, 10)),
          ).size
        : active.filter((e) => e.input.kind === "lapse").length;
  return {
    id: d.id,
    revision: g.revision,
    title: d.title,
    mode: d.mode,
    unit: d.unit,
    colour: d.colour,
    timeZone: d.timeZone,
    asOf: at,
    started: start <= at,
    periods,
    currentDays: periods.at(-1)?.days ?? 0,
    windowFrom: from,
    windowTo: end,
    reported,
    targetAmount: d.targetAmount,
    targetDays: d.targetDays,
    urges: active.filter((e) => e.input.kind === "urge").length,
    commitments: active.filter((e) => e.input.kind === "commitment").length,
    celebrations: d.celebrations,
    reminderDue:
      !date &&
      start <= at &&
      g.reminderDismissedAt === null &&
      !!d.reminderLocalTime &&
      localInstant(d.reminderLocalTime, d.timeZone) <= now,
  };
}
