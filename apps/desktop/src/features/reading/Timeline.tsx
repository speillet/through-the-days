import { useCallback, useState, type ComponentProps } from 'react';
import { useReadingPort } from '../../api/client';
import type { Observation, ReadingReport, SearchRequest, TimelineMetric } from '../../api/types';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import { Notice } from '../../components/Notice';
import { pluralise, SLOT_LABELS } from '../../domain/copy';
import { addDays, formatLongDate } from '../../domain/dates';
import { TIMELINE_METRICS, TIMELINE_RANGES } from '../../domain/preferences';
import { usePreferences } from '../../state/preferences';
import { METRIC_LABELS } from './shared';
import { useReadingQuery } from './state';

const FORWARD_MEASURES: TimelineMetric[] = ['pride', 'activities'];

function SeriesControls({ focused, onToggle }: { focused: boolean; onToggle: () => void }) {
  const { preferences, update } = usePreferences();
  const selected = focused ? FORWARD_MEASURES : preferences.timelineMetrics;
  return (
    <fieldset className="series-controls">
      <legend>Visible measures</legend>
      {TIMELINE_METRICS.map((metric) => (
        <label key={metric}>
          <input
            type="checkbox"
            tabIndex={TAB_STOP}
            checked={selected.includes(metric)}
            disabled={focused}
            onChange={(event) => {
              const checked = event.target.checked;
              void update((current) => {
                const metrics = current.timelineMetrics;
                return {
                  timelineMetrics: checked
                    ? [...new Set([...metrics, metric])]
                    : metrics.filter((m) => m !== metric),
                };
              });
            }}
          />
          {metric === 'activities' ? 'Logged activities' : METRIC_LABELS[metric]}
        </label>
      ))}
      <Button size="small" variant={focused ? 'primary' : 'quiet'} aria-pressed={focused} onClick={onToggle}>
        See what moved forward
      </Button>
      {focused ? <span className="reading-meta">Select again to return to your saved measures.</span> : null}
    </fieldset>
  );
}

function ActivityCoverage({ report }: { report: ReadingReport }) {
  const days = report.days.filter((day) => day.observations.some((o) => o.activityCount != null));
  const slots = days.reduce(
    (sum, day) => sum + day.observations.filter((o) => o.activityCount != null).length,
    0,
  );
  return (
    <div>
      <dt>Logged activities</dt>
      <dd>
        <span>
          {slots ? `${pluralise(report.actions, 'activity', 'activities')}, n=${slots}` : 'No observations'}
        </span>{' '}
        <span className="reading-meta">
          {pluralise(days.length, 'recorded day')} of {report.calendarDays}
        </span>
      </dd>
    </div>
  );
}

export function Coverage({ report, focused = false }: { report: ReadingReport; focused?: boolean }) {
  const { visibility, preferences } = usePreferences();
  // Scores are hidden by Gentle view or by Show scores in Settings; the notice names the cause.
  if (!visibility.scores)
    return preferences.gentle ? (
      <p className="reading-meta">
        Gentle view keeps recorded dates visible and hides optional measures and counts.
      </p>
    ) : (
      <p className="reading-meta">
        Scores are hidden in Settings, under Writing. Recorded dates stay visible; optional measures and
        counts are not shown.
      </p>
    );
  const metrics = focused ? FORWARD_MEASURES : preferences.timelineMetrics;
  return (
    <div className="reading-coverage">
      <p>
        {pluralise(report.recordedDays, 'recorded day')} of {report.calendarDays};{' '}
        {pluralise(report.entries, 'saved entry', 'saved entries')}. Saved drafts are included. Missing scores
        are not zero.
      </p>
      <dl className="reading-measures">
        {metrics.map((metric) =>
          metric === 'activities' ? (
            <ActivityCoverage key={metric} report={report} />
          ) : (
            <div key={metric}>
              <dt>{METRIC_LABELS[metric]}</dt>
              <dd>
                <span>
                  {report[metric].mean == null
                    ? 'No observations'
                    : `Mean ${report[metric].mean.toLocaleString('en-GB', { maximumFractionDigits: 1 })}/10, n=${report[metric].observations}`}
                </span>{' '}
                <span className="reading-meta">
                  {pluralise(report[metric].recordedDays, 'recorded day')} of {report.calendarDays}
                </span>
              </dd>
            </div>
          ),
        )}
      </dl>
      <p className="reading-meta">
        {metrics.some((metric) => metric !== 'activities') && (
          <>
            Mood and energy: 0–10. Pride and perceived progress: 1–10. Each mean uses its own recorded
            observations.{' '}
          </>
        )}
        {metrics.includes('activities') && (
          <>
            Activities are totals. The sample size n counts entries with logged activities. A gap means none
            were logged.{' '}
          </>
        )}
        Entries excluded from insights are omitted.
      </p>
    </div>
  );
}

function measureText(observation: Observation, metric: TimelineMetric) {
  if (metric === 'activities') return `Activities ${observation.activityCount ?? '—'}`;
  const score = observation[metric];
  return `${METRIC_LABELS[metric]} ${score == null ? '—' : `${score}/10`}`;
}

export function Timeline({
  report,
  onSelect,
  showCoverage = false,
  filters,
}: {
  report: ReadingReport;
  onSelect: (date: string) => void;
  showCoverage?: boolean;
  filters?: SearchRequest;
}) {
  const { preferences, visibility } = usePreferences();
  const [focused, setFocused] = useState(false);
  const metrics = focused ? FORWARD_MEASURES : preferences.timelineMetrics;
  return (
    <>
      {visibility.scores ? <SeriesControls focused={focused} onToggle={() => setFocused(!focused)} /> : null}
      {showCoverage ? <Coverage report={report} focused={focused} /> : null}
      <div className="day-timeline" role="list" aria-label="Recorded days and gaps">
        {report.days.map((day) => {
          const outside =
            (filters?.from && day.date < filters.from) || (filters?.to && day.date > filters.to);
          const fullDate = formatLongDate(day.date);
          return (
            <div key={day.date} role="listitem">
              <button
                type="button"
                tabIndex={TAB_STOP}
                className="timeline-day"
                data-gap={outside || day.observations.length === 0 || undefined}
                onClick={() => onSelect(day.date)}
                title={fullDate}
              >
                <span className="visually-hidden">Open this day, {fullDate}</span>
                <time dateTime={day.date} aria-hidden="true">
                  {Number(day.date.slice(-2))}{' '}
                  {new Intl.DateTimeFormat('en-GB', { month: 'short', timeZone: 'UTC' }).format(
                    new Date(`${day.date}T12:00:00Z`),
                  )}
                </time>
                {outside ? (
                  <span className="reading-meta">Outside filters</span>
                ) : day.observations.length ? (
                  day.observations.map((o) => (
                    <span key={o.id} className="timeline-observation">
                      <strong>{SLOT_LABELS[o.slot]}</strong>
                      {visibility.scores && metrics.length ? (
                        metrics.map((metric) => (
                          <span key={metric} className="timeline-value" data-metric={metric}>
                            {measureText(o, metric)}
                          </span>
                        ))
                      ) : (
                        <span>Recorded</span>
                      )}
                    </span>
                  ))
                ) : (
                  <span className="reading-meta">No entry</span>
                )}
              </button>
            </div>
          );
        })}
      </div>
    </>
  );
}

/** The 7, 14 and 30-day range buttons of Trends and the Today timeline; the choice is saved as a preference. */
export function RangeButtons({
  range,
  size,
}: { range: number } & Pick<ComponentProps<typeof Button>, 'size'>) {
  const { update } = usePreferences();
  return (
    <div className="reading-actions">
      {TIMELINE_RANGES.map((days) => (
        <Button
          key={days}
          size={size}
          variant={days === range ? 'primary' : 'quiet'}
          aria-pressed={days === range}
          onClick={() => void update({ timelineDays: days })}
        >
          {days} days
        </Button>
      ))}
    </div>
  );
}

export function MiniTimeline({
  date,
  onSelect,
  filters,
}: {
  date: string;
  onSelect: (date: string) => void;
  filters?: SearchRequest;
}) {
  const api = useReadingPort();
  const { preferences } = usePreferences();
  const range = preferences.timelineDays;
  const from = addDays(date, 1 - range);
  const key = JSON.stringify({ ...filters, from, to: date });
  const { data, error } = useReadingQuery(useCallback(() => api.readingReport(JSON.parse(key)), [api, key]));
  return (
    <section className="mini-timeline" aria-label="Recent journal days">
      <div className="reading-row">
        <h2>Through these days</h2>
        <RangeButtons range={range} size="small" />
      </div>
      {error ? (
        <Notice tone="error">{error}</Notice>
      ) : data ? (
        <Timeline report={data} onSelect={onSelect} filters={filters} />
      ) : (
        <p role="status">Opening recent days…</p>
      )}
    </section>
  );
}
