import { useEffect, useRef, useState } from "react";
import type {
  MemoryExcerpt,
  MemoryQuery,
  QuestionAnswerView,
  QuestionReview,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { FIRST_JOURNAL_DATE, stepDays } from "../../domain/dates";
import { SLOT_LABELS, pluralise } from "../../domain/copy";
import { useToday } from "../../state/clock";
import { usePreferences } from "../../state/preferences";
import { MemorySearchForm } from "../memory/MemorySearchForm";
import { HumanSupport } from "../../components/HumanSupport";
import {
  QuestionEvidence,
  QuestionInterpretations,
  QUESTION_FRAMINGS,
} from "./QuestionEvidence";
import { useQuestions } from "./useQuestions";
import "../memory/memory.css";
import "./questions.css";

export interface QuestionLocation {
  query: MemoryQuery;
  question: string;
}
export function QuestionsView({
  initialLocation,
  onOpen,
}: {
  initialLocation?: QuestionLocation;
  onOpen(excerpt: MemoryExcerpt, location: QuestionLocation): void;
}) {
  const { today } = useToday(),
    { preferences } = usePreferences();
  const [query, setQuery] = useState<MemoryQuery>(
    initialLocation?.query ?? {
      text: "",
      from: stepDays(today, -29) ?? FIRST_JOURNAL_DATE,
      to: today,
      slot: null,
    },
  );
  const [question, setQuestion] = useState(initialLocation?.question ?? "");
  const [omitted, setOmitted] = useState<string[]>([]);
  const [reviews, setReviews] = useState<Record<string, QuestionReview[]>>({});
  const [draft, setDraft] = useState<{
    id: string;
    title: string;
    keep: number[];
  } | null>(null);
  const [removing, setRemoving] = useState<QuestionAnswerView | null>(null);
  const session = useQuestions();
  const local = session.local;
  const key = (e: MemoryExcerpt) => e.source.entryId + ":" + e.source.field;
  const chosen = (local?.excerpts ?? []).filter(
    (e) => !omitted.includes(key(e)),
  );
  const raw = session.result;
  const support = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (raw?.output.mode === "urgentHumanSupport") {
      support.current?.focus({ preventScroll: true });
      support.current?.scrollIntoView?.({ block: "start" });
    }
  }, [raw?.id, raw?.output.mode]);
  const items =
    raw?.output.interpretations.map((interpretation, index) => ({
      interpretation,
      review: reviews[raw.id]?.[index] ?? ("unreviewed" as QuestionReview),
    })) ?? [];
  const questionBytes = new TextEncoder().encode(question).length;
  const validQuestion = !!question.trim() && questionBytes <= 1024;
  const validTitle =
    !!draft?.title.trim() &&
    [...draft.title].length <= 120 &&
    !/[\u0000-\u001f\u007f-\u009f]/u.test(draft.title);
  const read = (excerpt: MemoryExcerpt) => onOpen(excerpt, { query, question });
  function temporaryReview(index: number, review: QuestionReview) {
    if (!raw) return;
    const next = items.map((i) => i.review);
    next[index] = review;
    setReviews({ ...reviews, [raw.id]: next });
  }
  function coverage(value: {
    calendarDays: number;
    eligibleEntries: number;
    recordedDates: number;
    matchingFields: number;
  }) {
    return !preferences.gentle ? (
      <p className="reading-meta" aria-label="Question coverage">
        Search coverage:{" "}
        {pluralise(value.eligibleEntries, "eligible entry", "eligible entries")}{" "}
        on {pluralise(value.recordedDates, "recorded date")} in this{" "}
        {value.calendarDays}-day period.{" "}
        {pluralise(value.matchingFields, "matching field")}.
      </p>
    ) : null;
  }
  return (
    <div className="view reading-view memory-view question-view">
      <header className="view-header">
        <h1 className="view-title">Ask My Journal</h1>
        <p className="view-subtitle">
          A question, selected passages and room for uncertainty.
        </p>
      </header>
      {raw?.output.mode === "urgentHumanSupport" ? (
        <div
          ref={support}
          tabIndex={-1}
          role="alert"
          aria-label="Human support"
        >
          <HumanSupport urgent />
        </div>
      ) : null}
      <MemorySearchForm
        query={query}
        busy={session.busy}
        onChange={(next) => {
          session.resetSearch();
          setQuery(next);
          setOmitted([]);
        }}
        onSearch={async (next) => {
          if (await session.search(next)) setOmitted([]);
        }}
      />
      {!draft && !removing && session.error ? (
        <Notice tone="error">{session.error}</Notice>
      ) : null}
      {session.changed ? (
        <Notice>
          Sources may have changed. Find passages again before another question.
        </Notice>
      ) : null}
      {session.busy ? <p role="status">Checking your question…</p> : null}
      {local ? (
        <section
          aria-label="Passages for your question"
          className="question-section"
        >
          <h2>Passages for your question</h2>
          <p>
            Scope: saved journal entries included in insights. Only the passages
            you choose below can be sent.
          </p>
          {coverage(local.coverage)}
          {!local.excerpts.length ? (
            <p>
              No matching permitted passages in this period. Try different words
              or dates. This does not mean the experience was absent.
            </p>
          ) : null}
          <div className="memory-passages">
            {local.excerpts.map((e) => (
              <article key={key(e)}>
                <label>
                  <input
                    type="checkbox"
                    checked={!omitted.includes(key(e))}
                    tabIndex={TAB_STOP}
                    disabled={session.busy}
                    onChange={(event) => {
                      session.cancel();
                      setOmitted(
                        event.target.checked
                          ? omitted.filter((id) => id !== key(e))
                          : [...omitted, key(e)],
                      );
                    }}
                  />{" "}
                  Use source from {e.date} · {SLOT_LABELS[e.slot]} · {e.label}
                </label>
                <blockquote>{e.quote}</blockquote>
                <Button size="small" onClick={() => read(e)}>
                  Read original source
                </Button>
              </article>
            ))}
          </div>
        </section>
      ) : (
        <p className="memory-invitation">
          Find passages first, then ask a question about the selected writing.
        </p>
      )}
      <section
        className="question-section question-prompt"
        aria-label="Ask from selected writing"
      >
        <h2>Ask from selected writing</h2>
        <label>
          Your question
          <textarea
            value={question}
            tabIndex={TAB_STOP}
            disabled={session.busy}
            onChange={(event) => {
              session.cancel();
              setQuestion(event.target.value);
            }}
          />
        </label>
        <p className="reading-meta">
          Ask one short question. Your question stays temporary; nothing is sent
          until you approve the preview.
        </p>
        {questionBytes > 1024 ? (
          <Notice>Shorten your question before continuing.</Notice>
        ) : null}
        {session.status && !session.status.ready ? (
          <p>
            {session.status.enabled
              ? "Connect OpenAI and choose the tested model in Settings. You can still search and read your journal."
              : "AI answers are unavailable in this version. Local journal search and saved source reading remain available."}
          </p>
        ) : null}
        <div className="reading-actions">
          <Button
            variant="primary"
            disabled={
              !session.status?.ready ||
              !validQuestion ||
              !chosen.length ||
              session.busy
            }
            onClick={() => {
              if (session.status?.model)
                void session.prepare(
                  session.status.model,
                  question,
                  query,
                  chosen.map((e) => e.source),
                );
            }}
          >
            Preview question and sources
          </Button>
          {session.busy ? (
            <Button onClick={session.cancel}>Stop this request</Button>
          ) : null}
        </div>
      </section>
      {raw && session.manifest ? (
        <section aria-label="Temporary answer" className="question-section">
          <h2>Temporary answer</h2>
          <p>
            AI interpretation of selected writing. It can be wrong and does not
            establish a pattern, diagnosis or improvement. Search coverage
            includes unselected fields; only the cited passages support each
            interpretation.
          </p>
          {raw.output.mode === "insufficientEvidence" ? (
            <p>
              The selected passages do not provide enough evidence to answer
              this question. Try another selection or return to your journal.
            </p>
          ) : null}
          {raw.output.mode === "pause" ? (
            <p>
              You can stop here or return to writing. No interpretation needs to
              be accepted.
            </p>
          ) : null}
          <QuestionInterpretations
            items={items}
            disabled={session.busy}
            onReview={temporaryReview}
            passages={session.manifest.passages}
            onOpen={read}
          />
          {raw.output.mode !== "urgentHumanSupport" ? (
            <>
              <h3>Selected original passages</h3>
              <QuestionEvidence
                passages={session.manifest.passages}
                onOpen={read}
              />
            </>
          ) : null}
          <details className="reading-meta">
            <summary>About this answer</summary>
            <p>
              Exploratory answer about the selected excerpts only. Search
              coverage is not evidence that an unmentioned experience was
              absent. Weekly summaries, exercises and imported conversations are
              not independent sources here.
            </p>
            {coverage(session.manifest.coverage)}
            <p>
              OpenAI · {raw.model} · {raw.promptVersion} · {raw.schemaVersion}
            </p>
          </details>
          {raw.output.mode === "answer" ? (
            <Button
              disabled={session.busy}
              onClick={() =>
                setDraft({
                  id: crypto.randomUUID(),
                  title: "An answer I chose",
                  keep: items.flatMap((i, n) =>
                    i.review === "unreviewed" ? [n] : [],
                  ),
                })
              }
            >
              Save selected answer
            </Button>
          ) : null}
        </section>
      ) : null}
      <section aria-label="Saved answers" className="question-section">
        <h2>Saved answers</h2>
        {session.loading ? (
          <p role="status">Checking saved answers…</p>
        ) : session.answers === null ? (
          <div>
            <p>Saved answers could not be checked.</p>
            <Button onClick={session.retry}>Retry saved answers</Button>
          </div>
        ) : !session.answers.length ? (
          <p>No answers saved here. Receiving an answer does not save it.</p>
        ) : null}
        {(session.answers ?? []).map((record) => (
          <article
            className="question-saved"
            key={record.answer.id}
            aria-label="Saved journal answer"
          >
            <h3>{record.answer.title}</h3>
            <p className="reading-meta">
              {record.answer.from} to {record.answer.to} · journal entries only
            </p>
            {record.current ? (
              <>
                <QuestionInterpretations
                  items={record.answer.interpretations}
                  disabled={session.busy}
                  onReview={(index, review) =>
                    void session.review(record, index, review)
                  }
                  passages={record.passages}
                  onOpen={read}
                />
                <QuestionEvidence passages={record.passages} onOpen={read} />
                {coverage(record.answer.coverage)}
              </>
            ) : (
              <p>
                Sources changed or unavailable. The old answer and excerpts are
                not displayed.
              </p>
            )}
            <details className="reading-meta">
              <summary>Answer method</summary>
              <p>
                {record.answer.method.model} ·{" "}
                {record.answer.method.promptVersion} ·{" "}
                {record.answer.method.schemaVersion}
              </p>
            </details>
            <Button
              variant="quiet"
              size="small"
              disabled={session.busy}
              onClick={() => setRemoving(record)}
            >
              Delete saved answer
            </Button>
          </article>
        ))}
      </section>
      <Dialog
        open={session.preview !== null}
        title="Send this question to OpenAI?"
        onClose={session.cancel}
      >
        {session.preview ? (
          <div className="question-dialog">
            <p>OpenAI · {session.preview.model}</p>
            <p>
              This request sends the question, selected passages and displayed
              dates and field labels below. It does not send other journal text.
              The provider's retention rules then apply.
            </p>
            <pre className="question-preview">
              {JSON.stringify(session.preview.input, null, 2)}
            </pre>
            <div className="reading-actions">
              <Button variant="primary" onClick={() => void session.send()}>
                Send once
              </Button>
              <Button onClick={session.cancel}>Cancel</Button>
            </div>
          </div>
        ) : null}
      </Dialog>
      <Dialog
        open={draft !== null}
        title="Save this answer?"
        onClose={() => {
          if (!session.busy) setDraft(null);
        }}
      >
        {draft ? (
          <form
            className="question-dialog"
            onSubmit={(event) => {
              event.preventDefault();
              if (
                !validTitle ||
                !draft.keep.length ||
                session.busy ||
                session.changed
              )
                return;
              void session
                .save(
                  draft.id,
                  draft.title,
                  draft.keep.map((index) => ({
                    index,
                    review: items[index].review,
                  })),
                )
                .then((ok) => {
                  if (ok) setDraft(null);
                });
            }}
          >
            <p>
              Only your title, selected interpretations, their review choices
              and source links are saved. Your question, search words and copied
              passages are not kept.
            </p>
            <label>
              Answer title
              <input
                value={draft.title}
                tabIndex={TAB_STOP}
                disabled={session.busy}
                onChange={(event) =>
                  setDraft({ ...draft, title: event.target.value })
                }
              />
            </label>
            {items.map((item, index) => (
              <label key={index}>
                <input
                  type="checkbox"
                  tabIndex={TAB_STOP}
                  disabled={session.busy}
                  checked={draft.keep.includes(index)}
                  onChange={(event) =>
                    setDraft({
                      ...draft,
                      keep: event.target.checked
                        ? [...draft.keep, index]
                        : draft.keep.filter((n) => n !== index),
                    })
                  }
                />
                {QUESTION_FRAMINGS[item.interpretation.kind]} ({item.review})
              </label>
            ))}
            {session.changed ? (
              <Notice>
                Sources changed. Keep or copy your title, then close this draft
                and review a fresh answer before saving.
              </Notice>
            ) : null}
            {session.error ? (
              <Notice tone="error">{session.error}</Notice>
            ) : null}
            <div className="reading-actions">
              <Button
                type="submit"
                variant="primary"
                busy={session.busy}
                disabled={!validTitle || !draft.keep.length || session.changed}
              >
                Save answer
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
        title="Delete this saved answer?"
        onClose={() => {
          if (!session.busy) setRemoving(null);
        }}
      >
        <p>
          The saved title, interpretations and source links will be removed.
          Your original journal stays unchanged.
        </p>
        {session.error ? <Notice tone="error">{session.error}</Notice> : null}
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
            Delete answer
          </Button>
          <Button disabled={session.busy} onClick={() => setRemoving(null)}>
            Cancel
          </Button>
        </div>
      </Dialog>
      {raw?.output.mode !== "urgentHumanSupport" ? <HumanSupport /> : null}
    </div>
  );
}
