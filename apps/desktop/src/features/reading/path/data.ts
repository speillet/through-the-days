import type {
  CbtEvidence,
  Entry,
  Milestone,
  ReadingReport,
} from "../../../api/types";

export interface PathLayers {
  scores: boolean;
  wins: boolean;
  milestones: boolean;
  cbt: boolean;
}

export function byDate<T extends { date: string }>(
  items: readonly T[],
): Map<string, T[]> {
  const groups = new Map<string, T[]>();
  for (const item of items) {
    const group = groups.get(item.date);
    if (group) group.push(item);
    else groups.set(item.date, [item]);
  }
  return groups;
}

export function pathData(
  entries: readonly Entry[],
  report: ReadingReport | null | undefined,
  milestones: readonly Milestone[],
  cbt: CbtEvidence | null | undefined,
  from: string,
  to: string,
  refreshing: boolean,
) {
  const moments = milestones.filter(
    (milestone) => milestone.date >= from && milestone.date <= to,
  );
  return {
    days: report?.days ?? [],
    recordsOn: byDate(entries),
    momentsOn: byDate(moments),
    worksheetsOn: byDate(refreshing ? [] : (cbt?.worksheets ?? [])),
    guidedOn: byDate(refreshing ? [] : (cbt?.guided ?? [])),
    plansOn: byDate(refreshing ? [] : (cbt?.plans ?? [])),
  };
}

export type PathData = ReturnType<typeof pathData>;

export function shownOn(
  data: PathData,
  layers: PathLayers,
  date: string,
): boolean {
  const sources = data.recordsOn.get(date);
  return Boolean(
    (layers.scores && sources) ||
    (layers.wins &&
      sources?.some((entry) =>
        entry.wins.some((win) => win.includeInInsights),
      )) ||
    (layers.milestones && data.momentsOn.has(date)) ||
    (layers.cbt &&
      (data.worksheetsOn.has(date) ||
        data.plansOn.has(date) ||
        data.guidedOn.has(date))),
  );
}
