import { useRef, useState } from "react";
import type {
  Goal,
  GoalDefinition,
  GoalVisibility,
} from "@through-the-days/contracts";
import { toCommandError, useGoalPort } from "../../api/client";
import { Dialog } from "../../components/Dialog";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { GOAL_UNITS } from "../../domain/goals";
import { useGoalFormGuard } from "./GoalFormGuard";
export function GoalEditor({
  initial,
  goal,
  close,
  saved,
}: {
  initial: GoalDefinition;
  goal?: Goal;
  close(): void;
  saved(): void;
}) {
  const api = useGoalPort(),
    pending = useRef(false);
  const [d, setD] = useState(initial),
    [milestones, setMilestones] = useState(initial.milestones.join(", ")),
    [busy, setBusy] = useState(false),
    [error, setError] = useState<string | null>(null);
  const dirty =
    JSON.stringify(d) !== JSON.stringify(initial) ||
    milestones !== initial.milestones.join(", ");
  useGoalFormGuard(dirty || busy, () =>
    setError("Save this goal or cancel the form before leaving."),
  );
  const patch = (p: Partial<GoalDefinition>) => setD({ ...d, ...p });
  const history = !!goal?.events.length;
  async function save() {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError(null);
    try {
      const values = milestones.trim()
        ? milestones.split(",").map((v) => Number(v.trim()))
        : [];
      if (values.some((v) => !Number.isInteger(v) || v < 1)) {
        setError("Use positive whole milestone days separated by commas.");
        return;
      }
      await api.changeGoal({
        action: "save",
        definition: {
          ...d,
          milestones: [...new Set(values)].sort((a, b) => a - b),
        },
        revision: goal?.revision ?? 0,
      });
      saved();
    } catch (e) {
      setError(toCommandError(e).message);
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }
  return (
    <Dialog
      open
      title={goal ? "Edit goal" : "New goal"}
      onClose={() => {
        if (!pending.current) close();
      }}
      description="A private goal, with progress based only on what you explicitly record."
    >
      <form
        className="goal-form"
        onSubmit={(e) => {
          e.preventDefault();
          void save();
        }}
      >
        {error ? <Notice tone="error">{error}</Notice> : null}
        <fieldset disabled={busy}>
          <label>
            Goal title
            <input
              tabIndex={TAB_STOP}
              value={d.title}
              maxLength={100}
              required
              onChange={(e) => patch({ title: e.target.value })}
            />
          </label>
          <label>
            Tracking mode
            <select
              tabIndex={TAB_STOP}
              value={d.mode}
              disabled={history}
              onChange={(e) =>
                patch({ mode: e.target.value as GoalDefinition["mode"] })
              }
            >
              <option value="avoid">Avoid · elapsed time</option>
              <option value="reduce">Reduce · reported occurrences</option>
              <option value="build">Build · reported activity days</option>
            </select>
          </label>
          <div className="goal-fields">
            <label>
              Start date and time
              <input
                tabIndex={TAB_STOP}
                type="datetime-local"
                min="0001-01-01T00:00"
                max="9999-12-31T23:59"
                value={d.startedLocalTime}
                required
                onChange={(e) => patch({ startedLocalTime: e.target.value })}
              />
            </label>
            <label>
              Time zone
              <input
                tabIndex={TAB_STOP}
                value={d.timeZone}
                disabled={history}
                required
                onChange={(e) => patch({ timeZone: e.target.value })}
              />
            </label>
          </div>
          <small>
            Dates use this goal’s time zone. Choose another clock time if
            daylight saving makes it repeated or nonexistent.
          </small>
          {d.mode === "avoid" ? (
            <label>
              Day convention
              <select
                tabIndex={TAB_STOP}
                value={d.unit}
                disabled={history}
                onChange={(e) =>
                  patch({ unit: e.target.value as GoalDefinition["unit"] })
                }
              >
                {Object.entries(GOAL_UNITS).map(([v, label]) => (
                  <option key={v} value={v}>
                    {label}
                  </option>
                ))}
              </select>
              <small>
                24-hour intervals measure elapsed time. Calendar days count
                local date boundaries.
              </small>
            </label>
          ) : (
            <div className="goal-fields">
              <label>
                {d.mode === "reduce"
                  ? "Target maximum occurrences"
                  : "Target minimum activity days"}
                <input
                  tabIndex={TAB_STOP}
                  type="number"
                  min={d.mode === "reduce" ? 0 : 1}
                  max={d.mode === "build" ? d.targetDays : 1000000}
                  value={d.targetAmount}
                  required
                  onChange={(e) =>
                    patch({ targetAmount: Number(e.target.value) })
                  }
                />
              </label>
              <label>
                Rolling window in days
                <input
                  tabIndex={TAB_STOP}
                  type="number"
                  min="1"
                  max="365"
                  value={d.targetDays}
                  required
                  onChange={(e) =>
                    patch({ targetDays: Number(e.target.value) })
                  }
                />
              </label>
            </div>
          )}
          <label>
            Personal reason (optional)
            <textarea
              tabIndex={TAB_STOP}
              value={d.reason}
              maxLength={2000}
              onChange={(e) => patch({ reason: e.target.value })}
            />
          </label>
          <label>
            Colour
            <select
              tabIndex={TAB_STOP}
              value={d.colour}
              onChange={(e) =>
                patch({ colour: e.target.value as GoalDefinition["colour"] })
              }
            >
              {["iris", "sage", "amber", "rose", "slate"].map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </select>
          </label>
          {d.mode === "avoid" ? (
            <>
              <label>
                Milestone days
                <input
                  tabIndex={TAB_STOP}
                  value={milestones}
                  onChange={(e) => setMilestones(e.target.value)}
                />
                <small>
                  {history
                    ? "Retain previous milestones; you can add new ones."
                    : "Optional; separate days with commas."}
                </small>
              </label>
              <label className="goal-check">
                <input
                  tabIndex={TAB_STOP}
                  type="checkbox"
                  checked={d.celebrations}
                  onChange={(e) => patch({ celebrations: e.target.checked })}
                />
                Show quiet milestone celebrations
              </label>
            </>
          ) : null}
          <fieldset>
            <legend>Visibility</legend>
            {(
              [
                ["goals", "Goals page"],
                ["today", "Today"],
                ["calendar", "Calendar"],
                ["book", "Book View"],
                ["exports", "Exports (explicit permission)"],
              ] as [keyof GoalVisibility, string][]
            ).map(([key, label]) => (
              <label className="goal-check" key={key}>
                <input
                  tabIndex={TAB_STOP}
                  type="checkbox"
                  checked={d.visibility[key]}
                  onChange={(e) =>
                    patch({
                      visibility: { ...d.visibility, [key]: e.target.checked },
                    })
                  }
                />
                {label}
              </label>
            ))}
            <small>
              Every surface can be hidden. File and screenshot export tools are
              a later milestone; this permission gates their future data access.
            </small>
          </fieldset>
          <label>
            One-off in-app reminder (optional)
            <input
              tabIndex={TAB_STOP}
              type="datetime-local"
              min="0001-01-01T00:00"
              max="9999-12-31T23:59"
              value={d.reminderLocalTime}
              onChange={(e) => patch({ reminderLocalTime: e.target.value })}
            />
            <small>
              Shown on the Goals page. Dismissing it records no activity or
              lapse.
            </small>
          </label>
        </fieldset>
        <div className="goal-actions">
          <Button type="submit" disabled={busy || !d.title.trim()}>
            Save goal
          </Button>
          <Button disabled={busy} variant="quiet" onClick={close}>
            Cancel
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
