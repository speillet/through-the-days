import { addDays, isIsoDate, stepDays } from "../../../domain/dates";

export const RANGES = [7, 30, 90, 365] as const;

export interface PathRange {
  from: string;
  to: string;
  span: number;
  valid: boolean;
}

export function currentPathRange(
  selected: string,
  range: number,
  custom: { from: string; to: string } | null,
): PathRange {
  const from =
    range === 0
      ? custom?.from || addDays(selected, -29)
      : addDays(selected, 1 - range);
  const to = range === 0 ? custom?.to || selected : selected;
  const span =
    Math.round(
      (Date.parse(`${to}T12:00:00Z`) - Date.parse(`${from}T12:00:00Z`)) /
        86_400_000,
    ) + 1;
  return {
    from,
    to,
    span,
    valid:
      isIsoDate(from) && isIsoDate(to) && Number.isFinite(span) && span > 0,
  };
}

export function zoomRange(range: number, span: number, direction: -1 | 1) {
  if (range !== 0) {
    return RANGES[
      Math.max(
        0,
        Math.min(
          RANGES.length - 1,
          RANGES.indexOf(range as (typeof RANGES)[number]) + direction,
        ),
      )
    ];
  }
  const options = direction < 0 ? [...RANGES].reverse() : RANGES;
  return (
    options.find((days) => (direction < 0 ? days < span : days > span)) ??
    (direction < 0 ? 7 : 365)
  );
}

export function panPathRange(
  range: number,
  selected: string,
  from: string,
  to: string,
  span: number,
  direction: -1 | 1,
): { from: string; to: string } | string | null {
  if (range === 0) {
    const nextFrom = stepDays(from, direction * span);
    const nextTo = stepDays(to, direction * span);
    return nextFrom && nextTo ? { from: nextFrom, to: nextTo } : null;
  }
  return stepDays(selected, direction * range);
}

export function pathRangeEndingToday(
  today: string,
  span: number,
  valid: boolean,
) {
  const from = valid ? stepDays(today, 1 - span) : null;
  return from ? { from, to: today } : null;
}
