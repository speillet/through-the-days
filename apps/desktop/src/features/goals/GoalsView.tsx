import { useRef, useState } from "react";
import type {
  Goal,
  GoalDefinition,
  GoalEventInput,
  GoalEventKind,
} from "@through-the-days/contracts";
import { toCommandError, useGoalPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import {
  GOAL_UNITS,
  goalLocalNow,
  newGoal,
  newGoalEvent,
} from "../../domain/goals";
import { usePreferences } from "../../state/preferences";
import { GoalEditor } from "./GoalEditor";
import { GoalEventEditor } from "./GoalEventEditor";
import { GoalProgress } from "./GoalSummary";
import { useGoals } from "./useGoals";
import "./goals.css";
export function GoalsView() {
  const api = useGoalPort(),
    { preferences } = usePreferences(),
    data = useGoals("goals", undefined, true),
    pending = useRef(false);
  const [editor, setEditor] = useState<{
      initial: GoalDefinition;
      goal?: Goal;
    } | null>(null),
    [eventEditor, setEventEditor] = useState<{
      goal: Goal;
      initial: GoalEventInput;
      correcting: boolean;
    } | null>(null),
    [showHidden, setShowHidden] = useState(false),
    [deleting, setDeleting] = useState<Goal | null>(null),
    [busy, setBusy] = useState(false),
    [error, setError] = useState<string | null>(null);
  const saved = () => {
    setEditor(null);
    setEventEditor(null);
    void data.reload();
  };
  async function mutate(work: () => Promise<unknown>) {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError(null);
    try {
      await work();
      setDeleting(null);
      await data.reload();
    } catch (e) {
      setError(toCommandError(e).message);
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }
  const record = (g: Goal, kind: GoalEventKind) =>
    setEventEditor({
      goal: g,
      initial: newGoalEvent(kind, goalLocalNow(g.definition.timeZone)),
      correcting: false,
    });
  return (
    <div className="view goals-view">
      <header className="view-header">
        <div>
          <h1 className="view-title">Goals &amp; Counters</h1>
          <p className="view-subtitle">Your own goals, at your own pace.</p>
        </div>
        <Button
          onClick={() =>
            setEditor({
              initial: newGoal(
                goalLocalNow(preferences.timeZone),
                preferences.timeZone,
              ),
            })
          }
        >
          New goal
        </Button>
      </header>
      <p>
        Only events you explicitly record affect progress. Journal text, tags
        and AI interpretations never change a counter.
      </p>
      {error || data.error ? (
        <Notice
          tone="error"
          actions={
            <Button onClick={() => void data.reload()}>Reload goals</Button>
          }
        >
          {error ?? data.error}
        </Notice>
      ) : null}
      <label className="goal-check">
        <input
          tabIndex={TAB_STOP}
          type="checkbox"
          checked={showHidden}
          onChange={(e) => setShowHidden(e.target.checked)}
        />
        Manage hidden goals
      </label>
      {!data.ready ? (
        <p role="status">Loading goals…</p>
      ) : !data.goals.length ? (
        <p>No goals yet. You can create one whenever it is useful.</p>
      ) : null}
      {data.goals
        .filter((g) => g.definition.visibility.goals || showHidden)
        .map((g) => {
          const d = g.definition,
            r = data.reports.find((r) => r.id === d.id);
          return (
            <article
              className={`goal-card goal-card--${d.colour}`}
              key={d.id}
              aria-label={d.title}
            >
              <header className="goal-actions">
                <h2>{d.title}</h2>
                <Button
                  size="small"
                  variant="quiet"
                  disabled={busy}
                  onClick={() => setEditor({ initial: d, goal: g })}
                >
                  Edit goal
                </Button>
                <Button
                  size="small"
                  variant="quiet"
                  disabled={busy}
                  onClick={() => setDeleting(g)}
                >
                  Delete goal
                </Button>
              </header>
              {!d.visibility.goals ? (
                <p>
                  Hidden on the Goals page. Edit visibility to show its
                  progress.
                </p>
              ) : preferences.gentle ? (
                <>
                  {d.reason ? <p className="goal-reason">{d.reason}</p> : null}
                  <p>
                    Gentle view keeps goal progress, event prompts and reminders
                    hidden.
                  </p>
                </>
              ) : r ? (
                <>
                  {d.mode === "avoid" ? <h3>Current period</h3> : null}
                  <GoalProgress report={r} />
                  {d.reason ? <p className="goal-reason">{d.reason}</p> : null}
                  {r.reminderDue ? (
                    <Notice
                      actions={
                        <Button
                          disabled={busy}
                          onClick={() =>
                            void mutate(() =>
                              api.changeGoal({
                                action: "dismissReminder",
                                goalId: d.id,
                                revision: g.revision,
                              }),
                            )
                          }
                        >
                          Dismiss reminder
                        </Button>
                      }
                    >
                      Your optional reminder for this goal is due.
                    </Notice>
                  ) : null}
                  <div className="goal-actions">
                    <Button
                      disabled={busy}
                      onClick={() =>
                        record(
                          g,
                          d.mode === "avoid"
                            ? "lapse"
                            : d.mode === "reduce"
                              ? "occurrence"
                              : "activity",
                        )
                      }
                    >
                      {d.mode === "avoid"
                        ? "Record a lapse"
                        : d.mode === "reduce"
                          ? "Record occurrences"
                          : "Record activity"}
                    </Button>
                    <Button
                      variant="quiet"
                      disabled={busy}
                      onClick={() => record(g, "urge")}
                    >
                      Log an urge
                    </Button>
                    <Button
                      variant="quiet"
                      disabled={busy}
                      onClick={() => record(g, "commitment")}
                    >
                      Log a commitment
                    </Button>
                  </div>
                  <details>
                    <summary>Overall journey &amp; history</summary>
                    <p>
                      Started {d.startedLocalTime.replace("T", " ")} ·{" "}
                      {d.timeZone}
                    </p>
                    {d.mode === "avoid" ? (
                      <>
                        <p>
                          {r.reported} explicitly reported lapses · {r.urges}{" "}
                          urges · {r.commitments} commitments
                        </p>
                        <ol>
                          {r.periods.map((p, i) => (
                            <li key={`${p.startedAt}:${i}`}>
                              {p.endedAt === null
                                ? "Current period"
                                : "Previous period"}
                              : {p.days} {GOAL_UNITS[d.unit]}
                              {p.milestones.length
                                ? ` · milestones ${p.milestones.join(", ")}`
                                : ""}
                            </li>
                          ))}
                        </ol>
                      </>
                    ) : (
                      <p>
                        {r.urges} urges · {r.commitments} commitments. Reported
                        history is retained beyond the rolling window.
                      </p>
                    )}
                    <ul className="goal-history">
                      {[...g.events]
                        .sort((a, b) => b.occurredAt - a.occurredAt)
                        .map((e) => (
                          <li key={e.input.id}>
                            <p>
                              {e.input.localTime.replace("T", " ")} ·{" "}
                              {e.input.kind}
                              {e.input.kind === "occurrence"
                                ? ` × ${e.input.amount}`
                                : ""}
                              {e.voidedAt !== null ? " · undone" : ""}
                            </p>
                            {e.input.notes ? <p>{e.input.notes}</p> : null}
                            <div className="goal-actions">
                              <Button
                                size="small"
                                variant="quiet"
                                disabled={busy}
                                onClick={() =>
                                  setEventEditor({
                                    goal: g,
                                    initial: e.input,
                                    correcting: true,
                                  })
                                }
                              >
                                {e.voidedAt === null
                                  ? "Correct event"
                                  : "Restore event"}
                              </Button>
                              {e.voidedAt === null ? (
                                <Button
                                  size="small"
                                  variant="quiet"
                                  disabled={busy}
                                  onClick={() =>
                                    void mutate(() =>
                                      api.changeGoal({
                                        action: "correct",
                                        goalId: d.id,
                                        revision: g.revision,
                                        event: e.input,
                                        voided: true,
                                        confirmedLapse: false,
                                      }),
                                    )
                                  }
                                >
                                  Undo event
                                </Button>
                              ) : null}
                            </div>
                          </li>
                        ))}
                    </ul>
                    <details>
                      <summary>Correction audit ({g.audit.length})</summary>
                      <ul>
                        {g.audit.map((a, i) => (
                          <li key={i}>
                            {new Date(a.at * 1000).toISOString()} ·{" "}
                            {(
                              {
                                created: "Goal created",
                                settingsChanged: "Settings changed",
                                recorded: "Event recorded",
                                corrected: "Event corrected",
                                undone: "Event undone",
                                reminderDismissed: "Reminder dismissed",
                              } as Record<string, string>
                            )[a.action] ?? a.action}
                            {a.previousAt !== null
                              ? ` · previous time ${new Date(a.previousAt * 1000).toISOString()}`
                              : ""}
                            {a.previousAmount !== null
                              ? ` · previous amount ${a.previousAmount}`
                              : ""}
                          </li>
                        ))}
                      </ul>
                    </details>
                  </details>
                </>
              ) : null}
            </article>
          );
        })}
      {editor ? (
        <GoalEditor {...editor} close={() => setEditor(null)} saved={saved} />
      ) : null}
      {eventEditor ? (
        <GoalEventEditor
          {...eventEditor}
          close={() => setEventEditor(null)}
          saved={saved}
        />
      ) : null}
      {deleting ? (
        <Dialog
          open
          title="Delete this goal?"
          onClose={() => {
            if (!busy) setDeleting(null);
          }}
          description="This removes the goal, its events and correction history. Existing independent backups keep their previous contents."
          footer={
            <>
              <Button
                disabled={busy}
                onClick={() =>
                  void mutate(() =>
                    api.deleteGoal(deleting.definition.id, deleting.revision),
                  )
                }
              >
                Delete permanently
              </Button>
              <Button
                variant="quiet"
                disabled={busy}
                onClick={() => setDeleting(null)}
              >
                Cancel
              </Button>
            </>
          }
        >
          {error ? <Notice tone="error">{error}</Notice> : null}
          <p>{deleting.definition.title}</p>
        </Dialog>
      ) : null}
    </div>
  );
}
