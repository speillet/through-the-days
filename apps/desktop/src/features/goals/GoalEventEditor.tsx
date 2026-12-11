import { useRef, useState } from "react";
import type { Goal, GoalEventInput } from "@through-the-days/contracts";
import { toCommandError, useGoalPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { useGoalFormGuard } from "./GoalFormGuard";
export function GoalEventEditor({
  goal,
  initial,
  correcting,
  close,
  saved,
}: {
  goal: Goal;
  initial: GoalEventInput;
  correcting: boolean;
  close(): void;
  saved(): void;
}) {
  const api = useGoalPort(),
    pending = useRef(false);
  const [event, setEvent] = useState(initial),
    [confirm, setConfirm] = useState(false),
    [busy, setBusy] = useState(false),
    [error, setError] = useState<string | null>(null);
  const lapse = event.kind === "lapse";
  useGoalFormGuard(
    busy || JSON.stringify(event) !== JSON.stringify(initial) || confirm,
    () => setError("Save this event or cancel the form before leaving."),
  );
  async function save() {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError(null);
    try {
      await api.changeGoal(
        correcting
          ? {
              action: "correct",
              goalId: goal.definition.id,
              revision: goal.revision,
              event,
              voided: false,
              confirmedLapse: confirm,
            }
          : {
              action: "record",
              goalId: goal.definition.id,
              revision: goal.revision,
              event,
              confirmedLapse: confirm,
            },
      );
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
      title={
        correcting
          ? `Correct ${event.kind}`
          : lapse
            ? "Record a lapse"
            : `Record ${event.kind}`
      }
      onClose={() => {
        if (!pending.current) close();
      }}
      description={
        lapse
          ? `This starts a new period for “${goal.definition.title}” only. Previous periods remain in your journey. You can undo it.`
          : "Only this explicit record affects this goal. Urges and commitments never reset a period."
      }
    >
      <form
        className="goal-form"
        onSubmit={(e) => {
          e.preventDefault();
          void save();
        }}
      >
        {error ? <Notice tone="error">{error}</Notice> : null}
        <label>
          Date and time ({goal.definition.timeZone})
          <input
            tabIndex={TAB_STOP}
            type="datetime-local"
            min={goal.definition.startedLocalTime}
            max="9999-12-31T23:59"
            required
            value={event.localTime}
            disabled={busy}
            onChange={(e) => setEvent({ ...event, localTime: e.target.value })}
          />
        </label>
        {event.kind === "occurrence" ? (
          <label>
            Occurrences
            <input
              tabIndex={TAB_STOP}
              type="number"
              min="1"
              max="1000000"
              required
              disabled={busy}
              value={event.amount}
              onChange={(e) =>
                setEvent({ ...event, amount: Number(e.target.value) })
              }
            />
          </label>
        ) : null}
        <label>
          Notes (optional)
          <textarea
            tabIndex={TAB_STOP}
            maxLength={2000}
            value={event.notes}
            disabled={busy}
            onChange={(e) => setEvent({ ...event, notes: e.target.value })}
          />
        </label>
        <small>
          Past dates are welcome. Future, repeated or nonexistent local times
          are refused.
        </small>
        {lapse ? (
          <label className="goal-check">
            <input
              tabIndex={TAB_STOP}
              type="checkbox"
              checked={confirm}
              disabled={busy}
              onChange={(e) => setConfirm(e.target.checked)}
            />
            I confirm this lapse for this goal.
          </label>
        ) : null}
        <div className="goal-actions">
          <Button type="submit" disabled={busy || (lapse && !confirm)}>
            {lapse
              ? "Confirm lapse"
              : correcting
                ? "Save correction"
                : "Save event"}
          </Button>
          <Button disabled={busy} variant="quiet" onClick={close}>
            Cancel
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
