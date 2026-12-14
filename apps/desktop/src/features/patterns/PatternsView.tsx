import { useEffect, useState } from "react";
import type {
  PatternGrouping,
  PatternRange,
  PatternRequest,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { ACTION_CATEGORIES } from "../../domain/actions";
import {
  FIRST_JOURNAL_DATE,
  LAST_JOURNAL_DATE,
  isJournalDate,
  stepDays,
} from "../../domain/dates";
import { useToday } from "../../state/clock";
import { usePreferences } from "../../state/preferences";
import { PatternResults, type OpenPatternSource } from "./PatternResults";
import { usePatterns } from "./usePatterns";
import "./patterns.css";

export function PatternsView({
  initialRequest,
  onOpen,
}: {
  initialRequest?: PatternRequest;
  onOpen: OpenPatternSource;
}) {
  const { today } = useToday(),
    { preferences } = usePreferences();
  const initial: PatternRequest = {
    grouping: {
      kind: "periods",
      first: {
        from: stepDays(today, -55) ?? FIRST_JOURNAL_DATE,
        to: stepDays(today, -28) ?? FIRST_JOURNAL_DATE,
      },
      second: { from: stepDays(today, -27) ?? FIRST_JOURNAL_DATE, to: today },
    },
    keyword: null,
    goal: null,
  };
  const [request, setRequest] = useState<PatternRequest>(
    initialRequest ?? initial,
  );
  const session = usePatterns();
  const [selectionChanged, setSelectionChanged] = useState(false);
  const grouping = request.grouping;
  function patch(next: PatternRequest) {
    session.reset();
    setSelectionChanged(false);
    setRequest(next);
  }
  function setGrouping(next: PatternGrouping) {
    patch({
      ...request,
      grouping: next,
      goal: next.kind === "activity" ? null : request.goal,
    });
  }
  useEffect(() => {
    if (!session.options) return;
    const keywordChanged =
      request.keyword &&
      !session.options.keywords.some(
        (k) =>
          k.id === request.keyword?.id &&
          k.revision === request.keyword.revision,
      );
    const goalChanged =
      request.goal &&
      !session.options.goals.some(
        (g) =>
          g.id === request.goal?.id && g.revision === request.goal.revision,
      );
    if (keywordChanged || goalChanged) {
      session.reset();
      setSelectionChanged(true);
      setRequest((r) => ({
        ...r,
        keyword: keywordChanged ? null : r.keyword,
        goal: goalChanged ? null : r.goal,
      }));
    }
  }, [session.options, request.keyword, request.goal, session.reset]);
  const validRange = (r: PatternRange) =>
    isJournalDate(r.from) &&
    isJournalDate(r.to) &&
    r.from <= r.to &&
    (Date.parse(r.to + "T00:00:00Z") - Date.parse(r.from + "T00:00:00Z")) /
      86400000 <
      36600;
  const valid =
    grouping.kind === "periods"
      ? validRange(grouping.first) &&
        validRange(grouping.second) &&
        (grouping.first.to < grouping.second.from ||
          grouping.second.to < grouping.first.from)
      : validRange(grouping.range);
  const titles: [string, string] =
    grouping.kind === "periods"
      ? ["Period A", "Period B"]
      : grouping.category
        ? [
            `${ACTION_CATEGORIES.find((c) => c.id === grouping.category)?.label ?? "Activity"} reported`,
            "No selected activity reported",
          ]
        : ["Activity reported", "No activity reported"];
  function dates(
    label: string,
    r: PatternRange,
    onChange: (r: PatternRange) => void,
  ) {
    return (
      <fieldset className="pattern-range">
        <legend>{label}</legend>
        <label>
          From
          <input
            type="date"
            aria-label={`${label} from`}
            tabIndex={TAB_STOP}
            min={FIRST_JOURNAL_DATE}
            max={LAST_JOURNAL_DATE}
            value={r.from}
            onChange={(e) => onChange({ ...r, from: e.target.value })}
          />
        </label>
        <label>
          To
          <input
            type="date"
            aria-label={`${label} to`}
            tabIndex={TAB_STOP}
            min={FIRST_JOURNAL_DATE}
            max={LAST_JOURNAL_DATE}
            value={r.to}
            onChange={(e) => onChange({ ...r, to: e.target.value })}
          />
        </label>
      </fieldset>
    );
  }
  return (
    <div className="view reading-view pattern-view">
      <header className="view-header">
        <h1 className="view-title">Personal Patterns</h1>
        <p className="view-subtitle">
          Compare what you recorded, with room for what is missing.
        </p>
      </header>
      <p>
        Local comparisons of saved journal entries included in insights. Morning
        and Evening stay separate.
      </p>
      <form
        className="pattern-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (valid && !preferences.gentle) void session.compare(request);
        }}
      >
        <label>
          Compare
          <select
            aria-label="Compare"
            tabIndex={TAB_STOP}
            value={grouping.kind}
            onChange={(e) => {
              if (e.target.value === "activity" && grouping.kind === "periods")
                setGrouping({
                  kind: "activity",
                  range: grouping.second,
                  category: "",
                });
              else if (grouping.kind === "activity")
                setGrouping({
                  kind: "periods",
                  first: {
                    from:
                      stepDays(grouping.range.from, -28) ?? FIRST_JOURNAL_DATE,
                    to: stepDays(grouping.range.from, -1) ?? FIRST_JOURNAL_DATE,
                  },
                  second: grouping.range,
                });
            }}
          >
            <option value="periods">Two periods</option>
            <option value="activity">Reported activity and scores</option>
          </select>
        </label>
        <div className="pattern-ranges">
          {grouping.kind === "periods" ? (
            <>
              {dates("Period A", grouping.first, (first) =>
                setGrouping({ ...grouping, first }),
              )}
              {dates("Period B", grouping.second, (second) =>
                setGrouping({ ...grouping, second }),
              )}
            </>
          ) : (
            dates("Journal period", grouping.range, (range) =>
              setGrouping({ ...grouping, range }),
            )
          )}
        </div>
        {grouping.kind === "activity" ? (
          <>
            <label>
              Reported activity
              <select
                aria-label="Reported activity"
                value={grouping.category}
                tabIndex={TAB_STOP}
                onChange={(e) =>
                  setGrouping({ ...grouping, category: e.target.value })
                }
              >
                <option value="">Any reported activity</option>
                {ACTION_CATEGORIES.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.label}
                  </option>
                ))}
              </select>
            </label>
            <p className="reading-meta">
              Each entry belongs to one group. No activity reported means no
              such report in that entry; it does not mean the person was
              inactive. Independent goal snapshots and plan outcomes remain in
              period comparisons.
            </p>
          </>
        ) : null}
        {!valid ? (
          <Notice>
            Choose valid date ranges of at most 36,600 days. Period A and Period
            B must not overlap.
          </Notice>
        ) : null}
        {!preferences.gentle ? (
          <>
            <div className="pattern-options">
              <label>
                Optional keyword
                <select
                  aria-label="Optional keyword"
                  tabIndex={TAB_STOP}
                  disabled={!session.options}
                  value={request.keyword?.id ?? ""}
                  onChange={(e) => {
                    const selected = session.options?.keywords.find(
                      (k) => k.id === e.target.value,
                    );
                    patch({
                      ...request,
                      keyword: selected
                        ? {
                            id: selected.id,
                            revision: selected.revision,
                            method: "exact",
                          }
                        : null,
                    });
                  }}
                >
                  <option value="">No keyword</option>
                  {session.options?.keywords.map((k) => (
                    <option key={k.id} value={k.id}>
                      {k.term}
                    </option>
                  ))}
                </select>
              </label>
              {grouping.kind === "periods" ? (
                <label>
                  Optional goal snapshot
                  <select
                    aria-label="Optional goal snapshot"
                    tabIndex={TAB_STOP}
                    disabled={!session.options}
                    value={request.goal?.id ?? ""}
                    onChange={(e) => {
                      const selected = session.options?.goals.find(
                        (g) => g.id === e.target.value,
                      );
                      patch({
                        ...request,
                        goal: selected
                          ? { id: selected.id, revision: selected.revision }
                          : null,
                      });
                    }}
                  >
                    <option value="">No goal</option>
                    {session.options?.goals.map((g) => (
                      <option key={g.id} value={g.id}>
                        {g.title}
                      </option>
                    ))}
                  </select>
                </label>
              ) : null}
            </div>
            {request.keyword &&
            session.options?.keywords.find((k) => k.id === request.keyword?.id)
              ?.hasFamily ? (
              <label className="pattern-family">
                <input
                  type="checkbox"
                  tabIndex={TAB_STOP}
                  checked={request.keyword.method === "lexicalFamily"}
                  onChange={(e) => {
                    if (request.keyword)
                      patch({
                        ...request,
                        keyword: {
                          ...request.keyword,
                          method: e.target.checked ? "lexicalFamily" : "exact",
                        },
                      });
                  }}
                />
                Use my approved word family
              </label>
            ) : null}
            {grouping.kind === "periods" ? (
              <p className="reading-meta">
                A goal is included only when you choose it for this comparison.
                Its saved visibility settings stay as chosen.
              </p>
            ) : null}
            {session.optionsError ? (
              <Notice tone="error">
                Optional choices could not be checked. Journal comparisons
                remain available.{" "}
                <Button
                  size="small"
                  onClick={() => void session.retryOptions()}
                >
                  Retry optional choices
                </Button>
              </Notice>
            ) : null}
            {selectionChanged ? (
              <Notice>
                An optional selection changed. Choose it again before including
                it.
              </Notice>
            ) : null}
            <Button
              type="submit"
              variant="primary"
              busy={session.busy}
              disabled={!valid}
            >
              Compare recorded data
            </Button>
          </>
        ) : (
          <Notice>
            Gentle view keeps numerical comparisons hidden. You can still read
            your journal.
          </Notice>
        )}
      </form>
      {preferences.gentle ? (
        <div className="reading-actions">
          {(grouping.kind === "periods"
            ? [grouping.first, grouping.second]
            : [grouping.range]
          ).map((r, i) => (
            <Button
              key={i}
              disabled={!valid}
              onClick={() => onOpen(r, "morning", null, request)}
            >
              Read{" "}
              {grouping.kind === "periods"
                ? `Period ${i === 0 ? "A" : "B"}`
                : "journal period"}
            </Button>
          ))}
        </div>
      ) : (
        <>
          {session.error ? <Notice tone="error">{session.error}</Notice> : null}
          {session.changed ? (
            <Notice>
              Sources may have changed. Compare again to use current records.
            </Notice>
          ) : null}
          {session.busy ? <p role="status">Checking recorded data…</p> : null}
          {session.report ? (
            <PatternResults
              report={session.report}
              request={request}
              titles={titles}
              onOpen={onOpen}
            />
          ) : (
            <p>
              Choose your periods or activity, then compare the available
              records. A descriptive difference needs 14 recorded dates in each
              group for that measure.
            </p>
          )}
        </>
      )}
    </div>
  );
}
