import type { Dispatch, SetStateAction } from "react";
import { Button } from "../../../components/Button";
import { TAB_STOP } from "../../../components/keyboard";
import { isJournalDate } from "../../../domain/dates";
import { RANGES } from "./range";

interface RangeControlsProps {
  range: number;
  from: string;
  to: string;
  span: number;
  valid: boolean;
  todayFrom: string | null;
  setRange: Dispatch<SetStateAction<number>>;
  chooseRange(days: number): void;
  setCustomRange(value: { from: string; to: string }): void;
  zoom(direction: -1 | 1): void;
  panEarlier: (() => void) | null;
  panLater: (() => void) | null;
  endToday(): void;
}

export function RangeControls({
  range,
  from,
  to,
  span,
  valid,
  setRange,
  chooseRange,
  setCustomRange,
  zoom,
  panEarlier,
  panLater,
  endToday,
  todayFrom,
}: RangeControlsProps) {
  return (
    <>
      <div className="reading-row">
        <div className="reading-actions">
          {RANGES.map((days) => (
            <Button
              key={days}
              aria-pressed={range === days}
              variant={range === days ? "primary" : "quiet"}
              onClick={() => chooseRange(days)}
            >
              {days === 365 ? "1 year" : `${days} days`}
            </Button>
          ))}
          <Button
            aria-pressed={range === 0}
            onClick={() => {
              setCustomRange({ from, to });
              setRange(0);
            }}
          >
            Custom range
          </Button>
        </div>
        <div className="reading-actions">
          <Button
            aria-label="Zoom in"
            disabled={!valid || (range === 0 ? span <= 7 : range === 7)}
            onClick={() => zoom(-1)}
          >
            Zoom in
          </Button>
          <Button
            aria-label="Zoom out"
            disabled={!valid || (range === 0 ? span >= 365 : range === 365)}
            onClick={() => zoom(1)}
          >
            Zoom out
          </Button>
        </div>
      </div>
      {range === 0 ? (
        <div className="reading-actions">
          <label className="reading-field">
            From
            <input
              type="date"
              tabIndex={TAB_STOP}
              lang="en-GB"
              value={from}
              onChange={(event) => {
                if (isJournalDate(event.target.value)) {
                  setCustomRange({ from: event.target.value, to });
                }
              }}
            />
          </label>
          <label className="reading-field">
            To
            <input
              type="date"
              tabIndex={TAB_STOP}
              lang="en-GB"
              value={to}
              onChange={(event) => {
                if (isJournalDate(event.target.value)) {
                  setCustomRange({ from, to: event.target.value });
                }
              }}
            />
          </label>
        </div>
      ) : null}
      <div className="reading-actions">
        <Button onClick={() => panEarlier?.()} disabled={!panEarlier}>
          Earlier range
        </Button>
        <Button onClick={() => panLater?.()} disabled={!panLater}>
          Later range
        </Button>
        <Button
          onClick={endToday}
          disabled={!valid || (range === 0 && !todayFrom)}
        >
          End today
        </Button>
      </div>
    </>
  );
}
