import type {
  Goal,
  GoalDefinition,
  GoalEventInput,
} from "@through-the-days/contracts";
import { localInstant } from "./time";
const uuid = (id: string) =>
  /^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(id);
const bytes = (s: string) => new TextEncoder().encode(s).length;
export function validateDefinition(d: GoalDefinition): void {
  if (
    [
      d.title,
      d.reason,
      d.startedLocalTime,
      d.timeZone,
      d.reminderLocalTime,
    ].some((v) => typeof v !== "string")
  )
    throw new Error("Invalid goal settings");
  if (
    !uuid(d.id) ||
    !d.title.trim() ||
    bytes(d.title) > 400 ||
    bytes(d.reason) > 8000 ||
    !["avoid", "reduce", "build"].includes(d.mode) ||
    !["completed24Hours", "localCalendarDays"].includes(d.unit) ||
    !["iris", "sage", "amber", "rose", "slate"].includes(d.colour) ||
    !Number.isInteger(d.targetDays) ||
    d.targetDays < 1 ||
    d.targetDays > 365 ||
    !Number.isInteger(d.targetAmount) ||
    d.targetAmount < 0 ||
    d.targetAmount > 1000000 ||
    (d.mode === "build" &&
      (d.targetAmount < 1 || d.targetAmount > d.targetDays)) ||
    d.milestones.length > 50 ||
    d.milestones.some(
      (n, i) =>
        !Number.isInteger(n) ||
        n < 1 ||
        n > 36500 ||
        (i > 0 && n <= d.milestones[i - 1]),
    ) ||
    [
      d.visibility.goals,
      d.visibility.today,
      d.visibility.calendar,
      d.visibility.book,
      d.visibility.exports,
      d.celebrations,
    ].some((v) => typeof v !== "boolean")
  )
    throw new Error("Invalid goal settings");
  localInstant(d.startedLocalTime, d.timeZone);
  if (d.reminderLocalTime) localInstant(d.reminderLocalTime, d.timeZone);
}
export function eventInstant(
  e: GoalEventInput,
  d: GoalDefinition,
  now: number,
): number {
  const at = localInstant(e.localTime, d.timeZone);
  if (
    typeof e.notes !== "string" ||
    !uuid(e.id) ||
    bytes(e.notes) > 8000 ||
    at > now ||
    at < localInstant(d.startedLocalTime, d.timeZone) ||
    !Number.isInteger(e.amount) ||
    e.amount < 1 ||
    e.amount > 1000000 ||
    (e.kind !== "occurrence" && e.amount !== 1) ||
    ![
      "urge",
      "commitment",
      d.mode === "avoid"
        ? "lapse"
        : d.mode === "reduce"
          ? "occurrence"
          : "activity",
    ].includes(e.kind)
  )
    throw new Error("Invalid goal event");
  return at;
}
export function validateGoal(g: Goal): void {
  validateDefinition(g.definition);
  if (
    [g.createdAt, g.updatedAt, ...g.audit.map((a) => a.at)].some(
      (at) => !Number.isSafeInteger(at),
    )
  )
    throw new Error("Invalid goal timestamps");
  if (
    !Number.isInteger(g.revision) ||
    g.revision < 1 ||
    g.revision > 4294967295 ||
    g.audit.length !== g.revision ||
    g.creationFingerprint.length !== 64 ||
    g.updatedAt < g.createdAt ||
    g.events.length > 100000 ||
    new Set(g.events.map((e) => e.input.id)).size !== g.events.length
  )
    throw new Error("Invalid goal history");
  const eventIds = new Set(g.events.map((e) => e.input.id));
  if (
    g.audit.some(
      (a) =>
        ![
          "created",
          "settingsChanged",
          "recorded",
          "corrected",
          "undone",
          "reminderDismissed",
        ].includes(a.action) ||
        a.at < g.createdAt ||
        a.at > g.updatedAt ||
        (a.eventId !== null && !eventIds.has(a.eventId)),
    )
  )
    throw new Error("Invalid goal audit");
  for (const e of g.events)
    if (
      eventInstant(e.input, g.definition, g.updatedAt) !== e.occurredAt ||
      e.requestFingerprint.length !== 64 ||
      e.createdAt < g.createdAt ||
      e.updatedAt > g.updatedAt ||
      [e.createdAt, e.updatedAt, e.occurredAt].some(
        (at) => !Number.isSafeInteger(at),
      ) ||
      (e.voidedAt !== null &&
        (!Number.isSafeInteger(e.voidedAt) ||
          e.voidedAt < e.createdAt ||
          e.voidedAt > g.updatedAt)) ||
      e.updatedAt < e.createdAt
    )
      throw new Error("Invalid goal history");
}
export function validGoalSnapshot(s: {
  goals?: Goal[];
  goalIds?: string[];
}): boolean {
  try {
    const ids = s.goalIds ?? [];
    if (!ids.every(uuid) || new Set(ids).size !== ids.length) return false;
    const goals = s.goals ?? [];
    if (new Set(goals.map((g) => g.definition.id)).size !== goals.length)
      return false;
    for (const g of goals) {
      validateGoal(g);
      if (!ids.includes(g.definition.id)) return false;
    }
    return true;
  } catch {
    return false;
  }
}
/** Content-free deterministic identity for synthetic preview retries, not a production digest. */
export function previewFingerprint(value: unknown): string {
  const text = JSON.stringify(value, (_key, item) =>
    item && typeof item === "object" && !Array.isArray(item)
      ? Object.fromEntries(
          Object.keys(item)
            .sort()
            .map((key) => [key, item[key]]),
        )
      : item,
  );
  let hash = 2166136261;
  for (let i = 0; i < text.length; i++)
    hash = Math.imul(hash ^ text.charCodeAt(i), 16777619);
  return (hash >>> 0).toString(16).padStart(8, "0").repeat(8);
}
