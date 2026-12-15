import { useEffect, useState } from "react";
import type {
  TopicRecallExcerpt,
  TopicRecallQuery,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import {
  FIRST_JOURNAL_DATE,
  LAST_JOURNAL_DATE,
  isJournalDate,
  stepDays,
} from "../../domain/dates";
import { SLOT_LABELS, pluralise } from "../../domain/copy";
import { useToday } from "../../state/clock";
import { usePreferences } from "../../state/preferences";
import { useTopicRecall } from "./useTopicRecall";
import {
  SEMANTIC_RELATIONS,
  semanticConfidenceLabel,
} from "../../domain/semantic";
export function TopicRecall({
  initialQuery,
  onOpen,
}: {
  initialQuery?: TopicRecallQuery;
  onOpen(excerpt: TopicRecallExcerpt, query: TopicRecallQuery): void;
}) {
  const { today } = useToday(),
    { preferences } = usePreferences();
  const [query, setQuery] = useState<TopicRecallQuery>(
    initialQuery ?? {
      keywordId: "",
      from: stepDays(today, -29) ?? FIRST_JOURNAL_DATE,
      to: today,
      slot: null,
    },
  );
  const session = useTopicRecall();
  function change(next: TopicRecallQuery) {
    session.reset();
    setQuery(next);
  }
  useEffect(() => {
    if (
      session.choices &&
      query.keywordId &&
      !session.choices.some((k) => k.id === query.keywordId)
    ) {
      session.reset();
      setQuery((q) => ({ ...q, keywordId: "" }));
    }
  }, [session.choices, query.keywordId, session.reset]);
  const valid =
    !!query.keywordId &&
    isJournalDate(query.from) &&
    isJournalDate(query.to) &&
    query.from <= query.to &&
    (Date.parse(query.to) - Date.parse(query.from)) / 86400000 < 36600;
  const report = session.report;
  return (
    <details className="topic-recall" open={!!initialQuery}>
      <summary>Find by reviewed topic</summary>
      <p>
        Find original passages from topic associations you previously accepted.
        This works locally with saved analyses; it does not send writing or scan
        unanalysed entries.
      </p>
      {session.choiceError ? (
        <Notice tone="error">
          Saved topics could not be checked.{" "}
          <Button size="small" onClick={() => void session.retry()}>
            Retry saved topics
          </Button>
        </Notice>
      ) : null}
      {session.choices?.length === 0 ? (
        <p>
          No saved topic analyses are available. You can create and review
          optional analyses in Keywords &amp; Tags. Word search remains
          available.
        </p>
      ) : null}
      <form
        className="memory-search"
        onSubmit={(e) => {
          e.preventDefault();
          if (valid) void session.search(query);
        }}
      >
        <label>
          Saved reviewed topic
          <select
            aria-label="Saved reviewed topic"
            tabIndex={TAB_STOP}
            value={query.keywordId}
            disabled={!session.choices}
            onChange={(e) => change({ ...query, keywordId: e.target.value })}
          >
            <option value="">Choose a saved topic</option>
            {session.choices?.map((k) => (
              <option key={k.id} value={k.id}>
                {k.term}
              </option>
            ))}
          </select>
        </label>
        <div className="memory-search__range">
          <label>
            From
            <input
              type="date"
              aria-label="Topic from"
              tabIndex={TAB_STOP}
              min={FIRST_JOURNAL_DATE}
              max={LAST_JOURNAL_DATE}
              value={query.from}
              onChange={(e) => change({ ...query, from: e.target.value })}
            />
          </label>
          <label>
            To
            <input
              type="date"
              aria-label="Topic to"
              tabIndex={TAB_STOP}
              min={FIRST_JOURNAL_DATE}
              max={LAST_JOURNAL_DATE}
              value={query.to}
              onChange={(e) => change({ ...query, to: e.target.value })}
            />
          </label>
          <label>
            Entries
            <select
              aria-label="Topic entries"
              tabIndex={TAB_STOP}
              value={query.slot ?? ""}
              onChange={(e) =>
                change({
                  ...query,
                  slot: (e.target.value || null) as TopicRecallQuery["slot"],
                })
              }
            >
              <option value="">Morning and Evening</option>
              <option value="morning">Morning</option>
              <option value="evening">Evening</option>
            </select>
          </label>
          <Button
            type="submit"
            variant="primary"
            busy={session.busy}
            disabled={!valid}
          >
            Find reviewed passages
          </Button>
        </div>
      </form>
      {session.changed ? (
        <Notice>
          Analyses or sources may have changed. Find passages again to use
          current evidence.
        </Notice>
      ) : null}
      {session.error ? <Notice tone="error">{session.error}</Notice> : null}
      {session.busy ? <p role="status">Checking saved analyses…</p> : null}
      {report ? (
        <section
          aria-label="Reviewed topic passages"
          className="memory-results"
        >
          <h2>Reviewed topic passages</h2>
          <p>
            Associations accepted in selected saved analyses, not a complete
            scan of your journal. These are interpretations of writing, not
            confirmed events or diagnoses.
          </p>
          {!preferences.gentle ? (
            <p className="reading-meta" aria-label="Reviewed topic coverage">
              {pluralise(
                report.coverage.currentAnalyses,
                "current analysis",
                "current analyses",
              )}{" "}
              · {pluralise(report.coverage.selectedFields, "selected field")} on{" "}
              {pluralise(report.coverage.selectedDates, "selected date")} ·{" "}
              {pluralise(report.coverage.selectedWords, "selected word")}.{" "}
              {pluralise(
                report.coverage.matchingPassages,
                "distinct matching passage",
              )}
              ; showing up to five. Unanalysed writing is not negative evidence.
            </p>
          ) : null}
          {report.coverage.unavailableAnalyses > 0 ? (
            <p>
              Some saved analyses have changed or unavailable sources. Their old
              quotations are not shown.
            </p>
          ) : null}
          {!report.excerpts.length ? (
            <p>
              No current reviewed passage is available in these saved analyses
              for this period. This does not mean the topic was absent from your
              journal or your life.
            </p>
          ) : null}
          <div className="memory-passages">
            {report.excerpts.map((excerpt) => (
              <article
                key={JSON.stringify(excerpt.source)}
                aria-label="Reviewed topic passage"
              >
                <p className="reading-meta">
                  {excerpt.date} · {SLOT_LABELS[excerpt.slot]} · {excerpt.label}
                </p>
                <p className="memory-attribution">You wrote</p>
                <blockquote>{excerpt.quote}</blockquote>
                <Button size="small" onClick={() => onOpen(excerpt, query)}>
                  Read original source
                </Button>
                <details className="reading-meta">
                  <summary>Accepted associations and methods</summary>
                  {excerpt.analyses.map((a) => (
                    <div key={a.id}>
                      <p>
                        Accepted in this analysis ·{" "}
                        {SEMANTIC_RELATIONS[a.relation]} ·{" "}
                        {semanticConfidenceLabel(a.confidence)}
                      </p>
                      <p>
                        {new Date(a.createdAt * 1000)
                          .toISOString()
                          .slice(0, 10)}{" "}
                        · {a.method.model} · {a.method.promptVersion} ·{" "}
                        {a.method.schemaVersion}
                      </p>
                      <p>
                        Analysis {a.id}, revision {a.revision}. Review choices
                        remain separate between analyses.
                      </p>
                    </div>
                  ))}
                </details>
              </article>
            ))}
          </div>
          <p className="reading-meta">
            Topic: {report.topicTerm}, revision {report.topicRevision}. Method:{" "}
            {report.method}. Source revisions and original text ranges are
            checked locally.
          </p>
        </section>
      ) : null}
    </details>
  );
}
