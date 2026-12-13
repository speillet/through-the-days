import { useState } from "react";
import type {
  MemoryCardView,
  MemoryExcerpt,
  MemoryQuery,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { SLOT_LABELS, pluralise } from "../../domain/copy";
import {
  FIRST_JOURNAL_DATE,
  LAST_JOURNAL_DATE,
  stepDays,
} from "../../domain/dates";
import { useToday } from "../../state/clock";
import { usePreferences } from "../../state/preferences";
import { useMemories } from "./useMemories";
import "./memory.css";

export function LookingBack({
  initialQuery,
  onOpen,
}: {
  initialQuery?: MemoryQuery;
  onOpen(excerpt: MemoryExcerpt, query: MemoryQuery): void;
}) {
  const { today } = useToday();
  const { preferences } = usePreferences();
  const [query, setQuery] = useState<MemoryQuery>(
    initialQuery ?? {
      text: "",
      from: stepDays(today, -29) ?? FIRST_JOURNAL_DATE,
      to: today,
      slot: null,
    },
  );
  const [showHidden, setShowHidden] = useState(false);
  const session = useMemories(showHidden);
  const [draft, setDraft] = useState<{
    id: string;
    title: string;
    excerpt: MemoryExcerpt;
    card: MemoryCardView | null;
  } | null>(null);
  const [removing, setRemoving] = useState<MemoryCardView | null>(null);
  const result =
    session.result &&
    session.result.query.text === query.text &&
    session.result.query.from === query.from &&
    session.result.query.to === query.to &&
    session.result.query.slot === query.slot
      ? session.result
      : null;
  const cards = (session.cards ?? []).filter(
    (c) => showHidden || !c.card.hidden,
  );
  const validTitle =
    !!draft?.title.trim() &&
    [...draft.title].length <= 120 &&
    !/[\u0000-\u001f\u007f-\u009f]/u.test(draft.title);
  function quotation(excerpt: MemoryExcerpt) {
    return (
      <>
        <p className="reading-meta">
          {excerpt.date} · {SLOT_LABELS[excerpt.slot]} · {excerpt.label}
        </p>
        <p className="memory-attribution">You wrote</p>
        <blockquote>{excerpt.quote}</blockquote>
        <Button size="small" onClick={() => onOpen(excerpt, query)}>
          Read original source
        </Button>
      </>
    );
  }
  return (
    <div className="view reading-view memory-view">
      <header className="view-header">
        <h1 className="view-title">Looking Back</h1>
        <p className="view-subtitle">
          Return to your own words. Keep the moments you choose.
        </p>
      </header>
      <form
        className="memory-search"
        onSubmit={(event) => {
          event.preventDefault();
          void session.search(query);
        }}
      >
        <label className="memory-search__words">
          Words to find
          <input
            type="search"
            value={query.text}
            tabIndex={TAB_STOP}
            disabled={session.busy}
            onChange={(event) =>
              setQuery({ ...query, text: event.target.value })
            }
          />
        </label>
        <div className="memory-search__range">
          <label>
            From
            <input
              type="date"
              min={FIRST_JOURNAL_DATE}
              max={LAST_JOURNAL_DATE}
              tabIndex={TAB_STOP}
              value={query.from}
              disabled={session.busy}
              onChange={(event) =>
                setQuery({ ...query, from: event.target.value })
              }
            />
          </label>
          <label>
            To
            <input
              type="date"
              min={FIRST_JOURNAL_DATE}
              max={LAST_JOURNAL_DATE}
              tabIndex={TAB_STOP}
              value={query.to}
              disabled={session.busy}
              onChange={(event) =>
                setQuery({ ...query, to: event.target.value })
              }
            />
          </label>
          <label>
            Entries
            <select
              value={query.slot ?? ""}
              tabIndex={TAB_STOP}
              disabled={session.busy}
              onChange={(event) =>
                setQuery({
                  ...query,
                  slot: (event.target.value || null) as MemoryQuery["slot"],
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
            disabled={!query.text.trim()}
          >
            Find passages
          </Button>
        </div>
        <p className="reading-meta">
          Local search in saved entries included in insights. Use words or
          phrases; results preserve the original language.
        </p>
      </form>
      {session.error ? <Notice tone="error">{session.error}</Notice> : null}
      {session.changed ? (
        <Notice>
          Sources may have changed. Find passages again to refresh your search.
        </Notice>
      ) : null}
      {session.busy ? <p role="status">Checking your journal…</p> : null}
      {result ? (
        <section aria-label="Matching passages" className="memory-results">
          <h2>Matching passages</h2>
          {!preferences.gentle ? (
            <p className="reading-meta" aria-label="Search coverage">
              {pluralise(
                result.coverage.eligibleEntries,
                "eligible entry",
                "eligible entries",
              )}{" "}
              on {pluralise(result.coverage.recordedDates, "recorded date")} in
              this {result.coverage.calendarDays}-day period.{" "}
              {pluralise(result.coverage.matchingFields, "matching field")};
              showing up to five excerpts.
            </p>
          ) : null}
          {!result.excerpts.length ? (
            <p>
              No matching permitted passages in this period. Try other words or
              a different period. This does not mean the experience was absent.
            </p>
          ) : null}
          <div className="memory-passages">
            {result.excerpts.map((excerpt) => (
              <article
                key={excerpt.source.entryId + ":" + excerpt.source.field}
                aria-label="Journal passage"
              >
                {quotation(excerpt)}
                <Button
                  size="small"
                  disabled={session.busy}
                  onClick={() =>
                    setDraft({
                      id: crypto.randomUUID(),
                      title: "A moment worth remembering",
                      excerpt,
                      card: null,
                    })
                  }
                >
                  Pin this moment
                </Button>
              </article>
            ))}
          </div>
          <details className="reading-meta">
            <summary>About these passages</summary>
            <p>
              Literal word matches help you find writing; they do not establish
              an event, a pattern or improvement. An excerpt is part of a
              matching field. Read the original for full context.
            </p>
            <p>
              Method: {result.method}. Source revisions and original text ranges
              are checked locally.
            </p>
          </details>
        </section>
      ) : !session.changed ? (
        <p className="memory-invitation">
          A word, a place, a small moment. Search when you want to look back.
        </p>
      ) : null}
      <section aria-label="Pinned memories" className="memory-pins">
        <div className="reading-row">
          <h2>Pinned memories</h2>
          <label className="memory-hidden">
            <input
              type="checkbox"
              checked={showHidden}
              tabIndex={TAB_STOP}
              disabled={session.busy}
              onChange={(event) => setShowHidden(event.target.checked)}
            />
            Show hidden cards
          </label>
        </div>
        {session.loading ? (
          <p role="status">Checking pinned memories…</p>
        ) : session.cards === null ? (
          <div>
            <p>Pinned memories could not be checked.</p>
            <Button onClick={session.retryCards}>Retry pinned memories</Button>
          </div>
        ) : !cards.length ? (
          <p>
            No memories pinned here. Choose a passage and give it a title of
            your own.
          </p>
        ) : null}
        <div className="memory-passages">
          {cards.map((card) => (
            <article key={card.card.id} aria-label="Pinned memory">
              <h3>{card.card.title}</h3>
              {card.excerpt ? (
                quotation(card.excerpt)
              ) : (
                <>
                  <p className="reading-meta">
                    {card.card.date} · {SLOT_LABELS[card.card.slot]}
                  </p>
                  <p>
                    {card.card.hidden
                      ? "This card is hidden."
                      : "Source changed or unavailable. The old excerpt is not retained."}
                  </p>
                </>
              )}
              <div className="reading-actions">
                <Button
                  size="small"
                  disabled={session.busy}
                  onClick={() =>
                    setDraft({
                      id: card.card.id,
                      title: card.card.title,
                      excerpt: card.excerpt ?? {
                        source: card.card.source,
                        date: card.card.date,
                        slot: card.card.slot,
                        label: "",
                        quote: "",
                      },
                      card,
                    })
                  }
                >
                  Edit title
                </Button>
                <Button
                  size="small"
                  disabled={session.busy}
                  onClick={() =>
                    void session.update(
                      card,
                      card.card.title,
                      !card.card.hidden,
                    )
                  }
                >
                  {card.card.hidden ? "Show card" : "Hide card"}
                </Button>
                <Button
                  size="small"
                  variant="quiet"
                  disabled={session.busy}
                  onClick={() => setRemoving(card)}
                >
                  Remove card
                </Button>
              </div>
            </article>
          ))}
        </div>
      </section>
      <Dialog
        open={draft !== null}
        title={draft?.card ? "Edit memory title" : "Pin a moment"}
        onClose={() => {
          if (!session.busy) setDraft(null);
        }}
      >
        {draft ? (
          <form
            className="memory-editor"
            onSubmit={(event) => {
              event.preventDefault();
              if (!validTitle || session.busy) return;
              const save = draft.card
                ? session.update(
                    draft.card,
                    draft.title,
                    draft.card.card.hidden,
                  )
                : session.pin(draft.id, draft.title, draft.excerpt.source);
              void save.then((ok) => {
                if (ok) setDraft(null);
              });
            }}
          >
            <p>
              The card stays local. It links to the original entry without
              copying its excerpt.
            </p>
            {!session.changed && draft.excerpt.quote ? (
              <blockquote>{draft.excerpt.quote}</blockquote>
            ) : null}
            {session.changed && !draft.card ? (
              <Notice>
                Sources may have changed. Keep or copy your title, then close
                this draft and find the passage again before pinning.
              </Notice>
            ) : null}
            <label>
              Memory title
              <input
                type="text"
                value={draft.title}
                tabIndex={TAB_STOP}
                disabled={session.busy}
                onChange={(event) =>
                  setDraft({ ...draft, title: event.target.value })
                }
              />
            </label>
            <p className="reading-meta">
              Choose a title of up to 120 characters.
            </p>
            {session.error ? (
              <Notice tone="error">{session.error}</Notice>
            ) : null}
            <div className="reading-actions">
              <Button
                type="submit"
                variant="primary"
                busy={session.busy}
                disabled={!validTitle || (!draft.card && session.changed)}
              >
                {draft.card ? "Save title" : "Pin memory"}
              </Button>
              <Button disabled={session.busy} onClick={() => setDraft(null)}>
                Cancel
              </Button>
            </div>
          </form>
        ) : null}
      </Dialog>
      <Dialog
        open={removing !== null}
        title="Remove this memory card?"
        onClose={() => {
          if (!session.busy) setRemoving(null);
        }}
      >
        <p>
          The card and its title will be removed. Your original journal entry
          stays unchanged.
        </p>
        <div className="reading-actions">
          <Button
            variant="danger"
            busy={session.busy}
            onClick={() => {
              if (removing)
                void session.remove(removing).then((ok) => {
                  if (ok) setRemoving(null);
                });
            }}
          >
            Remove memory
          </Button>
          <Button disabled={session.busy} onClick={() => setRemoving(null)}>
            Cancel
          </Button>
        </div>
      </Dialog>
    </div>
  );
}
