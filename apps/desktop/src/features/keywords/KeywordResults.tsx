import { pluralise } from "../../domain/copy";
import { useState } from "react";
import type {
  KeywordLibrary,
  KeywordMatch,
  KeywordReport,
  KeywordRequest,
  TagLibrary,
} from "@through-the-days/contracts";
import { toCommandError, useKeywordPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { addDays, formatLongDate } from "../../domain/dates";
import { keywordMethodLabel } from "../../domain/keywords";
import { resolveTag } from "../../domain/tags";

export function KeywordResults({
  report,
  request,
  tags,
  showMetrics,
  onOpenSource,
}: {
  report: KeywordReport;
  request: KeywordRequest;
  tags: TagLibrary | null;
  showMetrics: boolean;
  onOpenSource(match: KeywordMatch, request: KeywordRequest): void;
}) {
  const api = useKeywordPort();
  const [page, setPage] = useState(0);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const c = report.counts;
  const byDate = new Map(report.days.map((d) => [d.date, d]));
  const days =
    c.calendarDays <= 90
      ? Array.from({ length: c.calendarDays }, (_, i) =>
          addDays(report.from, i),
        )
      : report.days.map((day) => day.date);
  return (
    <section aria-label="Keyword results" className="keyword-results">
      <header>
        <h2>{keywordMethodLabel(report.method)}</h2>
        <p>
          {formatLongDate(report.from)} to {formatLongDate(report.to)} · Journal
        </p>
      </header>
      {showMetrics ? (
        <dl className="keyword-stats">
          {[
            ["Occurrences", c.occurrences],
            ["Entries with a match", c.matchingEntries],
            ["Dates with a match", c.matchingDays],
            ["Words in scope", c.words],
            [
              "Matches per 1,000 words",
              c.perThousand === null
                ? "Not available — no words"
                : c.perThousand.toLocaleString("en-GB", {
                    maximumFractionDigits: 2,
                  }),
            ],
            [
              "Source coverage",
              `${c.recordedDays} of ${pluralise(c.calendarDays, "date")} · ${pluralise(c.entries, "entry")}`,
            ],
          ].map(([label, value]) => (
            <div key={label}>
              <dt>{label}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      ) : (
        <p>
          Gentle view hides counts and coverage. Source passages stay available.
        </p>
      )}
      <p>
        These are text matches, not reported episodes. Zero mentions do not
        demonstrate absence.
      </p>
      {showMetrics ? (
        <div
          className="keyword-days"
          role="list"
          aria-label="Recorded dates and missing observations"
        >
          {days.slice(0, 366).map((date) => {
            const day = byDate.get(date);
            const label = `${date}: ${day ? `${day.occurrences} matches in ${day.words} words` : "Not recorded"}`;
            return (
              <span
                key={date}
                role="listitem"
                title={label}
                aria-label={label}
                className={
                  day ? "keyword-day" : "keyword-day keyword-day--missing"
                }
              >
                {day ? day.occurrences : "·"}
              </span>
            );
          })}
        </div>
      ) : null}
      {showMetrics && days.length > 366 ? (
        <p>
          Showing the first 366 recorded dates; totals cover the complete
          selected period.
        </p>
      ) : null}
      <details>
        <summary tabIndex={TAB_STOP}>
          Counting method and source privacy
        </summary>
        <p>
          Literal characters,{" "}
          {report.normalization.includes("case-sensitive")
            ? "case-sensitive"
            : "case-insensitive"}
          , with accents and original spelling preserved. Related forms are
          counted only when approved. A longer matching form takes precedence
          over an overlapping shorter form.
        </p>
        <p>
          Words are letter/number runs, keeping combining marks and internal
          apostrophes. Han, kana, Hangul and Thai use character/grapheme units
          as an approximation for text without spaces. Punctuation separates
          units.
        </p>
        <p>
          Only saved journal entries included in insights and permitted small
          wins contribute. Missing dates have no observation. Journal dates
          follow their chosen civil dates; changing the display time zone does
          not reassign them.
        </p>
        <p>
          Passage positions use UTF-16 code units within the named original
          field. Runs retain counts and method metadata, not copies of source
          passages.
        </p>
        <p>
          Method: {report.algorithm} · {report.tokenization}
        </p>
      </details>
      {report.suggestions.length ? (
        <section aria-label="Pending tag suggestions">
          <h3>Tag suggestions — not added</h3>
          {error ? <Notice tone="error">{error}</Notice> : null}
          {report.suggestions.map((suggestion) => (
            <div
              key={suggestion.passage.entryId}
              className="keyword-suggestion"
            >
              <p>
                Suggest “
                {tags ? resolveTag(tags, suggestion.tagId)?.name : "tag"}”
                because “{suggestion.passage.quote}” appears in{" "}
                {suggestion.passage.label.toLowerCase()} on{" "}
                {suggestion.passage.date}.
              </p>
              <Button
                busy={pending}
                disabled={!tags}
                onClick={() =>
                  void (async () => {
                    if (!tags || pending) return;
                    setPending(true);
                    setError(null);
                    try {
                      await api.approveKeywordTag(suggestion, tags.revision);
                    } catch (reason) {
                      setError(toCommandError(reason).message);
                    } finally {
                      setPending(false);
                    }
                  })()
                }
              >
                Approve tag suggestion
              </Button>
            </div>
          ))}
        </section>
      ) : null}
      <h3>Current source passages</h3>
      {!report.matches.length ? (
        <p>No literal matches in the selected eligible journal sources.</p>
      ) : (
        <>
          <ol className="keyword-passages" start={page * 50 + 1}>
            {report.matches
              .slice(page * 50, (page + 1) * 50)
              .map((match, index) => {
                const start = match.startOffset - match.excerptStartOffset;
                const end = match.endOffset - match.excerptStartOffset;
                return (
                  <li
                    key={`${match.entryId}:${match.field}:${match.startOffset}:${index}`}
                  >
                    <p className="reading-meta">
                      {match.date} ·{" "}
                      {match.slot === "morning" ? "Morning" : "Evening"} ·{" "}
                      {match.label} · Journal
                    </p>
                    <blockquote>
                      {match.excerpt.slice(0, start)}
                      <mark>{match.quote}</mark>
                      {match.excerpt.slice(end)}
                    </blockquote>
                    <Button
                      size="small"
                      onClick={() => onOpenSource(match, request)}
                    >
                      Read source in Book View
                    </Button>
                  </li>
                );
              })}
          </ol>
          <div className="reading-row">
            <Button disabled={!page} onClick={() => setPage((p) => p - 1)}>
              Previous passages
            </Button>
            {showMetrics ? (
              <span>
                Passages {page * 50 + 1}–
                {Math.min((page + 1) * 50, report.matches.length)} of{" "}
                {report.matches.length}
              </span>
            ) : (
              <span>Source passages</span>
            )}
            <Button
              disabled={(page + 1) * 50 >= report.matches.length}
              onClick={() => setPage((p) => p + 1)}
            >
              Next passages
            </Button>
          </div>
        </>
      )}
    </section>
  );
}
export function KeywordHistory({
  library,
  keywordId,
  showMetrics,
}: {
  library: KeywordLibrary;
  keywordId: string;
  showMetrics: boolean;
}) {
  const keyword = library.keywords.find((k) => k.id === keywordId);
  if (!keyword || keyword.hidden) return null;
  const runs = library.runs
    .filter((run) => run.keywordId === keywordId)
    .slice(-20)
    .reverse();
  return (
    <details className="keyword-history">
      <summary tabIndex={TAB_STOP}>
        Previous runs{" "}
        {showMetrics ? (
          <>
            ({runs.length}
            {library.runs.filter((r) => r.keywordId === keywordId).length > 20
              ? " most recent"
              : ""}
            )
          </>
        ) : null}
      </summary>
      <p>
        Historical snapshots of the stated method and source coverage. Re-run to
        see current passages. Different methods and keyword versions remain
        separate.
      </p>
      {runs.map((run) => (
        <div key={run.id}>
          <p>
            {keywordMethodLabel(run.method)} · Keyword version{" "}
            {run.keywordRevision} · {run.from} to {run.to}
          </p>
          <p>Terms in this run: {run.terms.join(" · ")}</p>
          <p>
            {!showMetrics
              ? "Gentle view hides historical counts. Method metadata is retained."
              : run.counts
                ? `${run.counts.occurrences} matches · ${run.counts.words} words · ${run.counts.recordedDays}/${run.counts.calendarDays} dates`
                : "Sources changed; historical counts are hidden. Method metadata is retained."}{" "}
            · {run.algorithm}
          </p>
        </div>
      ))}
    </details>
  );
}
