import { useCallback, useState } from "react";
import { useApiPort } from "../../api/client";
import type { Milestone } from "../../api/types";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { formatLongDate } from "../../domain/dates";
import { newId } from "../../domain/entry";
import { useToday } from "../../state/clock";
import { useNavigation } from "../../state/navigation";
import { usePreferences } from "../../state/preferences";
import { Filters, insightSources } from "./shared";
import { useReading, useReadingQuery, useReadingSelection } from "./state";
import { pathData } from "./path/data";
import { LayerControls, PathChronology } from "./path/Layers";
import { MilestoneDialog } from "./path/MilestoneDialog";
import { RangeControls } from "./path/RangeControls";
import {
  currentPathRange,
  panPathRange,
  pathRangeEndingToday,
  zoomRange,
} from "./path/range";

export function PathView() {
  const api = useApiPort([
    "searchEntries",
    "readingReport",
    "cbtEvidence",
    "listMilestones",
    "deleteMilestone",
  ]);
  const { today } = useToday();
  const { navigate } = useNavigation();
  const { visibility, preferences } = usePreferences();
  const {
    date,
    setDate,
    filters,
    pathCustomRange,
    setPathCustomRange,
    range,
    setRange,
    layers,
    setLayers,
    setBookId,
    setReturnView,
    setBookRequest,
  } = useReading();
  const selected = date ?? today;
  const rangeState = currentPathRange(selected, range, pathCustomRange);
  const { from, to, span, valid } = rangeState;
  const sourceRequest = { ...filters, from, to };
  const request = useReadingSelection(sourceRequest);
  const key = JSON.stringify(request);
  const entries = useReadingQuery(
    useCallback(
      () => api.searchEntries({ ...JSON.parse(key), hasWin: null }),
      [api, key],
    ),
  );
  const report = useReadingQuery(
    useCallback(() => api.readingReport(JSON.parse(key)), [api, key]),
  );
  const cbt = useReadingQuery(
    useCallback(
      () =>
        layers.cbt
          ? api.cbtEvidence(from, to)
          : Promise.resolve({
              started: 0,
              completed: 0,
              worksheets: [],
              plans: [],
              guided: [],
            }),
      [api, from, to, layers.cbt],
    ),
  );
  const milestones = useReadingQuery(
    useCallback(() => api.listMilestones(), [api]),
  );
  const [editing, setEditing] = useState<Milestone | null>(null);
  const [deleting, setDeleting] = useState<Milestone | null>(null);
  const evidence = pathData(
    insightSources(entries.data ?? [], report.data),
    report.data,
    milestones.data ?? [],
    cbt.data,
    from,
    to,
    cbt.refreshing,
  );

  function chooseRange(next: number) {
    if (range === 0) setDate(to);
    setRange(next);
  }

  function zoom(direction: -1 | 1) {
    chooseRange(zoomRange(range, span, direction));
  }

  function pan(direction: -1 | 1): (() => void) | null {
    if (!valid) return null;
    const next = panPathRange(range, selected, from, to, span, direction);
    if (!next) return null;
    return typeof next === "string"
      ? () => setDate(next)
      : () => setPathCustomRange(next);
  }

  const panEarlier = pan(-1);
  const panLater = pan(1);
  const todayRange = pathRangeEndingToday(today, span, valid);
  function endToday() {
    if (range !== 0) setDate(null);
    else if (todayRange) setPathCustomRange(todayRange);
  }

  function openBook(id: string) {
    setBookId(id);
    setReturnView("path");
    setBookRequest(sourceRequest);
    navigate("book");
  }

  const queryError =
    entries.error || report.error || milestones.error || cbt.error || null;
  const loading =
    entries.loading || report.loading || milestones.loading || cbt.loading;

  return (
    <div className="view reading-view path-view">
      <header className="view-header reading-heading">
        <div>
          <h1 className="view-title">The Path So Far</h1>
          <p className="view-subtitle">
            Recorded days and moments you chose to keep.
          </p>
        </div>
        <Button
          onClick={() =>
            setEditing({
              id: newId(),
              date: selected,
              title: "",
              notes: "",
              revision: 0,
            })
          }
        >
          Add milestone
        </Button>
      </header>
      <Filters includeDates={false} />
      <RangeControls
        range={range}
        from={from}
        to={to}
        span={span}
        valid={valid}
        todayFrom={todayRange?.from ?? null}
        setRange={setRange}
        chooseRange={chooseRange}
        setCustomRange={setPathCustomRange}
        zoom={zoom}
        panEarlier={panEarlier}
        panLater={panLater}
        endToday={endToday}
      />
      <LayerControls layers={layers} setLayers={setLayers} />
      <p className="reading-meta">
        {formatLongDate(from)} to {formatLongDate(to)}. Tags, goals and imported
        conversations will appear only when those features are available.
      </p>
      {layers.cbt ? (
        <p className="reading-meta">
          CBT and ACT use chosen exercise and plan dates, current saved outcomes
          and insight inclusion. Journal filters apply to journal layers;
          exercise records and private milestones use the date range.
        </p>
      ) : null}
      {layers.cbt && cbt.refreshing ? (
        <p role="status">Refreshing exercise sources…</p>
      ) : null}
      <PathChronology
        data={evidence}
        layers={layers}
        refreshing={cbt.refreshing}
        loading={loading}
        error={queryError}
        sourceRequest={sourceRequest}
        openBook={openBook}
        editMilestone={setEditing}
        deleteMilestone={setDeleting}
      />
      {visibility.scores ? null : preferences.gentle ? (
        <p className="reading-meta">
          Gentle view hides numeric tracking while keeping your writing, wins
          and milestones accessible.
        </p>
      ) : (
        <p className="reading-meta">
          Scores are hidden in Settings, under Writing. Numeric tracking is not
          shown; your writing, wins and milestones stay accessible.
        </p>
      )}
      {editing ? (
        <MilestoneDialog
          key={editing.id}
          milestone={editing}
          onClose={() => setEditing(null)}
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title="Delete this milestone?"
        confirmLabel="Delete milestone"
        tone="danger"
        onCancel={() => setDeleting(null)}
        onConfirm={async () => {
          if (deleting) {
            await api.deleteMilestone(deleting.id, deleting.revision);
            setDeleting(null);
          }
        }}
      >
        This removes the selected milestone from your timeline.
      </ConfirmDialog>
    </div>
  );
}
