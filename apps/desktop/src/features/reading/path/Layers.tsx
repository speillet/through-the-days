import type { Milestone, SearchRequest } from "../../../api/types";
import { Button } from "../../../components/Button";
import { TAB_STOP } from "../../../components/keyboard";
import { Notice } from "../../../components/Notice";
import { formatLongDate } from "../../../domain/dates";
import { useNavigation } from "../../../state/navigation";
import { CbtSources } from "../CbtSources";
import { EntryPreview } from "../shared";
import type { PathData, PathLayers } from "./data";
import { shownOn } from "./data";

export function LayerControls({
  layers,
  setLayers,
}: {
  layers: PathLayers;
  setLayers(value: PathLayers): void;
}) {
  return (
    <fieldset className="series-controls">
      <legend>Timeline layers</legend>
      <label>
        <input
          type="checkbox"
          tabIndex={TAB_STOP}
          checked={layers.scores}
          onChange={(event) =>
            setLayers({ ...layers, scores: event.target.checked })
          }
        />
        Journal and check-ins
      </label>
      <label>
        <input
          type="checkbox"
          tabIndex={TAB_STOP}
          checked={layers.wins}
          onChange={(event) =>
            setLayers({ ...layers, wins: event.target.checked })
          }
        />
        Approved small wins
      </label>
      <label>
        <input
          type="checkbox"
          tabIndex={TAB_STOP}
          checked={layers.milestones}
          onChange={(event) =>
            setLayers({ ...layers, milestones: event.target.checked })
          }
        />
        Private milestones
      </label>
      <label>
        <input
          type="checkbox"
          tabIndex={TAB_STOP}
          checked={layers.cbt}
          onChange={(event) =>
            setLayers({ ...layers, cbt: event.target.checked })
          }
        />
        CBT and ACT exercises and action plans
      </label>
    </fieldset>
  );
}

interface PathChronologyProps {
  data: PathData;
  layers: PathLayers;
  refreshing: boolean;
  loading: boolean;
  error: string | null;
  sourceRequest: SearchRequest;
  openBook(id: string): void;
  editMilestone(milestone: Milestone): void;
  deleteMilestone(milestone: Milestone): void;
}

export function PathChronology({
  data,
  layers,
  refreshing,
  loading,
  error,
  sourceRequest,
  openBook,
  editMilestone,
  deleteMilestone,
}: PathChronologyProps) {
  const { navigate } = useNavigation();
  if (error) return <Notice tone="error">{error}</Notice>;
  if (loading) return <p role="status">Opening recorded moments…</p>;
  return (
    <div className="path-chronology">
      {data.days.map((day, index) => {
        const sources = data.recordsOn.get(day.date) ?? [];
        const wins = sources.flatMap((entry) =>
          entry.wins
            .filter((win) => win.includeInInsights)
            .map((win) => ({ entry, win })),
        );
        const dated = layers.milestones
          ? (data.momentsOn.get(day.date) ?? [])
          : [];
        if (!shownOn(data, layers, day.date)) {
          if (layers.cbt && refreshing) return null;
          if (index > 0 && !shownOn(data, layers, data.days[index - 1].date)) {
            return null;
          }
          let end = index;
          while (
            end + 1 < data.days.length &&
            !shownOn(data, layers, data.days[end + 1].date)
          ) {
            end++;
          }
          return (
            <p className="path-gap" key={day.date}>
              No records in the selected layers from {formatLongDate(day.date)}
              {end === index
                ? ""
                : ` to ${formatLongDate(data.days[end].date)}`}
              .
            </p>
          );
        }
        return (
          <section className="path-day" key={day.date}>
            <div className="reading-row">
              <h2>{formatLongDate(day.date)}</h2>
              <Button
                size="small"
                variant="quiet"
                onClick={() => navigate("today", { date: day.date })}
              >
                Open day
              </Button>
            </div>
            {layers.scores
              ? sources.map((entry) => (
                  <EntryPreview
                    key={entry.id}
                    entry={entry}
                    origin="path"
                    bookRequest={sourceRequest}
                  />
                ))
              : null}
            {layers.wins && wins.length ? (
              <section aria-label="Approved small wins">
                <h3>Small wins</h3>
                <ul>
                  {wins.map(({ entry, win }) => (
                    <li key={win.id}>
                      <p>{win.text}</p>
                      <Button
                        size="small"
                        variant="quiet"
                        onClick={() => openBook(entry.id)}
                      >
                        Read source entry
                      </Button>
                    </li>
                  ))}
                </ul>
              </section>
            ) : null}
            {layers.cbt ? (
              <CbtSources
                worksheets={data.worksheetsOn.get(day.date) ?? []}
                plans={data.plansOn.get(day.date) ?? []}
                guided={data.guidedOn.get(day.date) ?? []}
              />
            ) : null}
            {dated.map((milestone) => (
              <section
                className="path-milestone"
                key={milestone.id}
                aria-label="Private milestone"
              >
                <h3>{milestone.title}</h3>
                <p>{milestone.notes}</p>
                <div className="reading-actions">
                  <Button size="small" onClick={() => editMilestone(milestone)}>
                    Edit milestone
                  </Button>
                  <Button
                    size="small"
                    variant="quiet"
                    onClick={() => deleteMilestone(milestone)}
                  >
                    Delete milestone
                  </Button>
                </div>
              </section>
            ))}
          </section>
        );
      })}
    </div>
  );
}
