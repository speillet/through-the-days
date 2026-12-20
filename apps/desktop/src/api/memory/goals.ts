import type {
  CommandError,
  ErrorCode,
  GoalEvent,
  GoalPort,
} from "@through-the-days/contracts";
import type { Loaded } from "./context";
import { calculateGoal } from "../goal-preview/calculation";
import { localInstant } from "../goal-preview/time";
import {
  eventInstant,
  previewFingerprint,
  validateDefinition,
  validateGoal,
} from "../goal-preview/validation";
interface Context {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  failure(code: ErrorCode): CommandError;
}
export function createMemoryGoalAdapter(c: Context): GoalPort {
  const read = () => {
    c.requireReady();
    return c.load();
  };
  return {
    async getGoals() {
      return read().state.journal.goals ?? [];
    },
    async goalReports(surface, date) {
      try {
        return (read().state.journal.goals ?? [])
          .filter(
            (g) =>
              g.definition.visibility[
                surface === "export" ? "exports" : surface
              ],
          )
          .flatMap((g) => {
            const r = calculateGoal(g, c.nowUnix(), date);
            return r ? [r] : [];
          });
      } catch {
        throw c.failure("goal");
      }
    },
    async changeGoal(change) {
      const loaded = read(),
        s = loaded.state.journal,
        now = c.nowUnix();
      s.goals ??= [];
      s.goalIds ??= [];
      const id =
        change.action === "save" ? change.definition.id : change.goalId;
      let g = s.goals.find((g) => g.definition.id === id);
      if (!g) {
        if (
          change.action !== "save" ||
          change.revision !== 0 ||
          s.goalIds.includes(id)
        )
          throw c.failure("notFound");
        try {
          validateDefinition(change.definition);
        } catch {
          throw c.failure("goal");
        }
        g = {
          definition: change.definition,
          revision: 0,
          createdAt: now,
          updatedAt: now,
          creationFingerprint: previewFingerprint(change.definition),
          reminderDismissedAt: null,
          events: [],
          audit: [],
        };
        s.goalIds.push(id);
        s.goals.push(g);
      }
      if (
        change.action === "save" &&
        change.revision === 0 &&
        g.revision > 0 &&
        g.creationFingerprint === previewFingerprint(change.definition)
      )
        return g;
      if (change.action === "record") {
        const old = g.events.find((e) => e.input.id === change.event.id);
        if (old) {
          if (
            old.requestFingerprint === previewFingerprint(change.event) &&
            (change.event.kind !== "lapse" || change.confirmedLapse)
          )
            return g;
          throw c.failure("conflict");
        }
      }
      if (g.revision !== change.revision || g.revision === 4294967295)
        throw c.failure("conflict");
      const audit = (action: string, e?: GoalEvent) =>
        g.audit.push({
          at: now,
          action,
          eventId: e?.input.id ?? null,
          previousAt: e?.occurredAt ?? null,
          previousAmount: e?.input.amount ?? null,
          previousVoided: e ? e.voidedAt !== null : null,
        });
      try {
        if (change.action === "save") {
          validateDefinition(change.definition);
          const d = change.definition;
          if (
            g.events.length &&
            (d.mode !== g.definition.mode ||
              d.unit !== g.definition.unit ||
              d.timeZone !== g.definition.timeZone ||
              g.definition.milestones.some((m) => !d.milestones.includes(m)))
          )
            throw new Error("Immutable history convention");
          audit(g.revision === 0 ? "created" : "settingsChanged");
          g.audit.at(-1)!.previousAt = localInstant(
            g.definition.startedLocalTime,
            g.definition.timeZone,
          );
          if (d.reminderLocalTime !== g.definition.reminderLocalTime)
            g.reminderDismissedAt = null;
          g.definition = d;
        } else if (change.action === "dismissReminder") {
          g.reminderDismissedAt = now;
          audit("reminderDismissed");
        } else {
          const at = eventInstant(change.event, g.definition, now);
          if (
            change.event.kind === "lapse" &&
            !(change.action === "correct" && change.voided) &&
            !change.confirmedLapse
          )
            throw new Error("Confirm lapse");
          if (change.action === "record") {
            const event = {
              input: change.event,
              occurredAt: at,
              createdAt: now,
              updatedAt: now,
              voidedAt: null,
              requestFingerprint: previewFingerprint(change.event),
            };
            audit("recorded", event);
            g.events.push(event);
          } else {
            const i = g.events.findIndex((e) => e.input.id === change.event.id);
            if (i < 0) throw c.failure("notFound");
            const old = g.events[i];
            if (old.input.kind !== change.event.kind)
              throw new Error("Event kind changed");
            audit(change.voided ? "undone" : "corrected", old);
            g.events[i] = {
              ...old,
              input: change.event,
              occurredAt: at,
              updatedAt: now,
              voidedAt: change.voided ? now : null,
            };
          }
        }
        g.revision++;
        g.updatedAt = now;
        validateGoal(g);
      } catch {
        throw c.failure("goal");
      }
      c.commit(loaded);
      return structuredClone(g);
    },
    async deleteGoal(id, revision) {
      const loaded = read(),
        s = loaded.state.journal,
        g = s.goals?.find((g) => g.definition.id === id);
      if (g && g.revision !== revision) throw c.failure("conflict");
      s.goals = s.goals?.filter((g) => g.definition.id !== id);
      c.commit(loaded);
    },
  };
}
