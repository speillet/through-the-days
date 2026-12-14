import type {
  PatternGroup,
  PatternMetric,
  PatternReport,
  PatternRequest,
  PatternSlot,
  PatternSource,
  Slot,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { SLOT_LABELS, pluralise } from "../../domain/copy";
import { goalHeadline, GOAL_UNITS } from "../../domain/goals";
import { usePreferences } from "../../state/preferences";

const LABELS: Record<PatternMetric, string> = {
  mood: "Mood",
  energy: "Energy",
  pride: "Pride",
  progress: "Perceived progress",
  keywordRate: "Word frequency per 1,000 words",
};
const number = (n: number | null) =>
  n === null ? "Not recorded" : n.toFixed(1);
const difference = (n: number) => `${n > 0 ? "+" : ""}${n.toFixed(1)}`;
export type OpenPatternSource = (
  range: PatternGroup["range"],
  slot: Slot,
  source: PatternSource | null,
  request: PatternRequest,
) => void;
export function PatternResults({
  report,
  request,
  titles,
  onOpen,
}: {
  report: PatternReport;
  request: PatternRequest;
  titles: [string, string];
  onOpen: OpenPatternSource;
}) {
  const { preferences } = usePreferences();
  const visible = (metric: PatternMetric) =>
    metric === "keywordRate" ||
    (preferences.showScores && preferences.timelineMetrics.includes(metric));
  function value(slot: PatternSlot, metric: PatternMetric) {
    if (metric === "keywordRate")
      return (
        <>
          <strong>{number(slot.keyword?.counts.perThousand ?? null)}</strong>
          <small>{slot.keyword?.wordDates ?? 0} word-bearing dates</small>
        </>
      );
    const m = slot[metric];
    return (
      <>
        <strong>{number(m.mean)}</strong>
        <small>
          {m.recordedDays} scored dates · {slot.entries - m.observations}{" "}
          missing
        </small>
      </>
    );
  }
  return (
    <section aria-label="Recorded comparison" className="pattern-results">
      <h2>Recorded comparison</h2>
      <p>
        Descriptive associations in these entries only. These groups may differ
        in schedule, circumstances and how much you wrote. A difference does not
        establish a cause, a diagnosis or a change in wellbeing.
      </p>
      <p className="reading-meta">
        A difference needs {report.minimumRecordedDays} distinct recorded dates
        for that measure in each group. This display rule does not establish
        statistical significance. Differences are the second group minus the
        first.
      </p>
      {(["morning", "evening"] as const).map((slot, index) => {
        const rows = report.differences.filter(
          (r) => r.slot === slot && visible(r.metric),
        );
        return (
          <section
            key={slot}
            className="pattern-slot"
            aria-label={`${SLOT_LABELS[slot]} recorded data`}
          >
            <h3>{SLOT_LABELS[slot]}</h3>
            <div className="pattern-groups">
              {report.groups.map((group, i) => {
                const current = group.slots[index];
                return (
                  <div key={i}>
                    <h4>{titles[i]}</h4>
                    <p className="reading-meta">
                      {group.range.from} to {group.range.to}
                    </p>
                    <p>
                      {pluralise(current.recordedDates, "recorded date")} in{" "}
                      {pluralise(current.calendarDays, "calendar day")};{" "}
                      {pluralise(
                        current.entries,
                        "saved entry",
                        "saved entries",
                      )}
                      .
                    </p>
                    <p>{pluralise(current.actions, "reported action")}.</p>
                    <Button
                      size="small"
                      disabled={!current.firstSource}
                      onClick={() =>
                        onOpen(group.range, slot, current.firstSource, request)
                      }
                    >
                      {request.grouping.kind === "activity"
                        ? `Read full ${SLOT_LABELS[slot]} period from this group`
                        : `Read ${SLOT_LABELS[slot]} entries in ${titles[i]}`}
                    </Button>
                  </div>
                );
              })}
            </div>
            {rows.length ? (
              <div className="pattern-table-wrap">
                <table className="pattern-table">
                  <caption>{SLOT_LABELS[slot]} comparisons</caption>
                  <thead>
                    <tr>
                      <th scope="col">Measure</th>
                      <th scope="col">{titles[0]}</th>
                      <th scope="col">{titles[1]}</th>
                      <th scope="col">Difference</th>
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((row) => (
                      <tr key={row.metric}>
                        <th scope="row">{LABELS[row.metric]}</th>
                        <td>
                          {value(report.groups[0].slots[index], row.metric)}
                        </td>
                        <td>
                          {value(report.groups[1].slots[index], row.metric)}
                        </td>
                        <td>
                          {row.difference === null ? (
                            <span>Not enough data</span>
                          ) : (
                            <strong>{difference(row.difference)}</strong>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            ) : (
              <p>Score comparisons are hidden in your display settings.</p>
            )}
            {report.keyword ? (
              <section
                className="pattern-lexical"
                aria-label={`${SLOT_LABELS[slot]} lexical coverage`}
              >
                {report.groups.map((g, i) => {
                  const k = g.slots[index].keyword;
                  return k ? (
                    <p key={i}>
                      <strong>{titles[i]}:</strong>{" "}
                      {pluralise(k.counts.occurrences, "literal occurrence")} in{" "}
                      {pluralise(
                        k.counts.matchingEntries,
                        "matching entry",
                        "matching entries",
                      )}
                      , across{" "}
                      {pluralise(k.counts.matchingDays, "matching date")};{" "}
                      {pluralise(k.counts.words, "eligible word")} counted.
                      These are mentions, not episodes or goal events.
                    </p>
                  ) : null;
                })}
              </section>
            ) : null}
          </section>
        );
      })}
      {request.grouping.kind === "periods" ? (
        <>
          <section aria-label="Plan follow-up" className="pattern-slot">
            <h3>Plan follow-up</h3>
            <p>
              Current outcomes for plans dated in each period, including
              follow-up recorded later. Missing follow-up remains unknown.
            </p>
            <div className="pattern-groups">
              {report.groups.map((g, i) =>
                g.outcomes ? (
                  <div key={i}>
                    <h4>{titles[i]}</h4>
                    <p>
                      {pluralise(g.outcomes.plans, "plan")} on{" "}
                      {pluralise(g.outcomes.recordedDates, "recorded date")}.
                    </p>
                    <dl className="pattern-outcomes">
                      <dt>Done</dt>
                      <dd>{g.outcomes.done}</dd>
                      <dt>Partly</dt>
                      <dd>{g.outcomes.partly}</dd>
                      <dt>Not yet</dt>
                      <dd>{g.outcomes.notYet}</dd>
                      <dt>No longer relevant</dt>
                      <dd>{g.outcomes.noLongerRelevant}</dd>
                      <dt>Unknown</dt>
                      <dd>{g.outcomes.unknown}</dd>
                    </dl>
                  </div>
                ) : null,
              )}
            </div>
          </section>
          {request.goal ? (
            <section
              aria-label="Selected goal snapshots"
              className="pattern-slot"
            >
              <h3>Selected goal snapshots</h3>
              <p>
                Snapshots at the end of each period use the goal's current
                definition and actual calculation window. They are separate from
                totals for the chosen journal periods.
              </p>
              <div className="pattern-groups">
                {report.groups.map((g, i) => {
                  const r = g.goal;
                  return (
                    <div key={i}>
                      <h4>{titles[i]}</h4>
                      {r ? (
                        <>
                          <p>{r.title}</p>
                          <p>
                            <strong>{goalHeadline(r)}</strong>
                          </p>
                          <p className="reading-meta">
                            As of{" "}
                            {new Intl.DateTimeFormat("en-GB", {
                              dateStyle: "medium",
                              timeStyle: "short",
                              timeZone: r.timeZone,
                            }).format(new Date(r.asOf * 1000))}{" "}
                            · {r.timeZone}
                          </p>
                          {r.mode === "avoid" ? (
                            <p>
                              {r.reported} explicitly reported lapses through
                              this snapshot. Unit: {GOAL_UNITS[r.unit]}.
                            </p>
                          ) : (
                            <p>
                              Actual window: {r.windowFrom} to {r.windowTo} ·{" "}
                              {r.targetDays} local calendar days.
                            </p>
                          )}
                        </>
                      ) : (
                        <p>No snapshot available at this date.</p>
                      )}
                    </div>
                  );
                })}
              </div>
            </section>
          ) : null}
        </>
      ) : null}
      <details className="reading-meta">
        <summary>About this comparison</summary>
        <p>
          Saved drafts are included. Missing scores and absent dates remain
          missing. Quotes, summaries and review notes do not add independent
          observations. This temporary calculation does not create an analysis
          history.
        </p>
        <p>Method: {report.method}.</p>
        {report.keyword ? (
          <p>
            Keyword: {report.keyword.term}, revision {report.keyword.revision}.{" "}
            {report.keyword.method === "exact"
              ? "Exact text"
              : "Approved word family"}
            : {report.keyword.terms.join(", ")}.{" "}
            {report.groups[0].slots[0].keyword?.algorithm} ·{" "}
            {report.groups[0].slots[0].keyword?.tokenization} ·{" "}
            {report.groups[0].slots[0].keyword?.normalization}
          </p>
        ) : null}
      </details>
    </section>
  );
}
